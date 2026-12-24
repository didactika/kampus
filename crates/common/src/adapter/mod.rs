// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   kampus-common
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What every infrastructure port shares about its adapters: the settings an adapter is opened
//! with, and how the scheme of its URL chooses it.

use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::component::Manifest;
use crate::{Error, FieldError, Result};

/// The settings an adapter is opened with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdapterSettings {
    /// The URL that chose the adapter (`redis://cache:6379`, `s3://bucket/prefix`, `file:///var/lib/kampus`).
    pub url: String,
    /// The installation prefix, for adapters that share a backend between installations.
    pub prefix: String,
    /// The options its registration declares, from `<port>.<option>` of the configuration or the variable
    /// `KAMPUS_<PORT>_<OPTION>` (`s3_endpoint` …).
    pub options: BTreeMap<String, String>,
}

impl AdapterSettings {
    /// An option of the adapter, if set.
    #[must_use]
    pub fn option(&self, name: &str) -> Option<&str> {
        self.options.get(name).map(String::as_str)
    }

    /// The scheme of the URL, in lower case: `redis` for `redis://cache:6379`.
    ///
    /// # Errors
    ///
    /// A `validation` error when the URL has no scheme.
    pub fn scheme(&self) -> Result<String> {
        self.url
            .split_once("://")
            .map(|(scheme, _)| scheme.to_ascii_lowercase())
            .filter(|scheme| !scheme.is_empty())
            .ok_or_else(|| {
                Error::validation("common.adapter_url", vec![FieldError::new("url", "scheme")])
                    .with_param("url", self.url.as_str())
            })
    }

    /// What follows the scheme: `cache:6379` for `redis://cache:6379`.
    #[must_use]
    pub fn location(&self) -> &str {
        self.url.split_once("://").map_or("", |(_, rest)| rest)
    }
}

/// What an option of an adapter holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionKind {
    /// Any text.
    Text,
    /// A web address, `http://` or `https://`.
    Url,
    /// A secret, never printed.
    Secret,
}

/// An option of an adapter: `<port>.<name>` in the configuration file, `KAMPUS_<PORT>_<NAME>` in the environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdapterOption {
    /// Its name, in snake case (`s3_endpoint`).
    pub name: &'static str,
    /// What it sets, for the installer and the documentation.
    pub summary: &'static str,
    /// What it holds.
    pub kind: OptionKind,
    /// Whether the adapter cannot open without it.
    pub required: bool,
}

impl AdapterOption {
    /// An option that may be left out.
    #[must_use]
    pub const fn new(name: &'static str, kind: OptionKind, summary: &'static str) -> Self {
        Self {
            name,
            summary,
            kind,
            required: false,
        }
    }

    /// The same, without which the adapter cannot open.
    #[must_use]
    pub const fn required(mut self) -> Self {
        self.required = true;
        self
    }
}

/// What an adapter returns while it opens.
pub type Opening<P> = Pin<Box<dyn Future<Output = Result<Arc<P>>> + Send>>;

/// An adapter of the port `P` as it registers itself in a build: `Adapter<dyn Mailer>`.
pub struct Adapter<P: ?Sized + 'static> {
    /// What it says about itself; its name is `<port>_<name>`.
    pub manifest: Manifest,
    /// The URL schemes it serves (`redis`, `valkey`).
    pub schemes: &'static [&'static str],
    /// The options it takes besides its URL.
    pub options: &'static [AdapterOption],
    /// Opens it with the settings of the configuration.
    pub open: fn(AdapterSettings) -> Opening<P>,
}

impl<P: ?Sized + 'static> Clone for Adapter<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P: ?Sized + 'static> Copy for Adapter<P> {}

impl<P: ?Sized + 'static> fmt::Debug for Adapter<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Adapter")
            .field("package", &self.manifest.package)
            .field("schemes", &self.schemes)
            .finish_non_exhaustive()
    }
}

impl<P: ?Sized + 'static> Adapter<P> {
    /// An adapter that takes no options.
    #[must_use]
    pub const fn new(
        manifest: Manifest,
        schemes: &'static [&'static str],
        open: fn(AdapterSettings) -> Opening<P>,
    ) -> Self {
        Self {
            manifest,
            schemes,
            options: &[],
            open,
        }
    }

    /// The same with the options it takes.
    #[must_use]
    pub const fn with_options(mut self, options: &'static [AdapterOption]) -> Self {
        self.options = options;
        self
    }

    /// What it registers, whatever its port.
    #[must_use]
    pub const fn registration(&'static self, port: &'static str) -> Registration {
        Registration {
            port,
            manifest: &self.manifest,
            schemes: self.schemes,
            options: self.options,
        }
    }
}

/// What an adapter of any port registers.
#[derive(Debug, Clone, Copy)]
pub struct Registration {
    /// Its port (`mail`).
    pub port: &'static str,
    /// What it says about itself.
    pub manifest: &'static Manifest,
    /// The URL schemes it serves.
    pub schemes: &'static [&'static str],
    /// The options it takes besides its URL.
    pub options: &'static [AdapterOption],
}

/// Opens the adapter of a port, among those of the build, that serves the scheme of the settings' URL.
///
/// # Errors
///
/// `validation` (`<port>.adapter_unknown`), naming the schemes of the build, when none serves it, or the adapter's
/// own error when it cannot open.
pub async fn open<P: ?Sized + 'static>(
    adapters: &[Adapter<P>],
    settings: AdapterSettings,
    port: &str,
) -> Result<Arc<P>> {
    let scheme = settings.scheme()?;
    let Some(adapter) = adapters.iter().find(|a| a.schemes.contains(&scheme.as_str())) else {
        let known: Vec<&str> = adapters.iter().flat_map(|a| a.schemes.iter().copied()).collect();
        return Err(Error::validation(
            format!("{port}.adapter_unknown"),
            vec![FieldError::new("url", "scheme")],
        )
        .with_param("scheme", scheme)
        .with_param("known", known.join(", ")));
    };
    (adapter.open)(settings).await
}
