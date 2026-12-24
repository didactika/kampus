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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Checking and compiling the component of a plugin before anything of it runs: it asks only for interfaces of the
//! contract, only for those it was granted, and answers everything its type answers.

use std::collections::BTreeSet;
use std::sync::Arc;

use kampus_common::{Error, FieldError, Result};
use semver::{Version, VersionReq};
use tokio::sync::Semaphore;
use wasmtime::component::{Component, types::ComponentItem};

use super::bindings::{self, local, widget};
use super::limits::MAX_COMPONENT;
use super::{Host, Plugin, Ready};
use crate::SDK_VERSION;
use crate::manifest::capability::Capability;
use crate::manifest::{Manifest, PluginType};

/// The interfaces every plugin has without asking.
const FREE: [&str; 6] = ["types", "context", "permissions", "settings", "strings", "log"];

/// The first bytes of a component: what tells it from a plain module and from any other file.
const MAGIC: [u8; 8] = [0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00];

/// The error of a component that cannot run.
fn invalid(detail: impl Into<String>) -> Error {
    Error::validation(
        "plugins.component_invalid",
        vec![FieldError::new("component.wasm", "component")],
    )
    .with_param("detail", detail.into().chars().take(500).collect::<String>())
}

/// The interface of the contract an import is, without its package and its version; none for anything else.
fn interface(import: &str) -> Option<&str> {
    let (package, version) = import.rsplit_once('@').unwrap_or((import, SDK_VERSION));
    let known = Version::parse(version).is_ok_and(|v| v.major == 1);
    package.strip_prefix("kampus:plugin/").filter(|_| known)
}

impl Host {
    /// Checks and compiles a plugin with what the campus granted it.
    ///
    /// # Errors
    ///
    /// `validation`: `plugins.sdk_unsupported` when it needs another version of the contract,
    /// `plugins.type_unsupported` for a type this host does not run, `plugins.component_invalid` for a component that is
    /// damaged, is too large, asks for something outside the contract or lacks what its type answers, and
    /// `plugins.capability_missing` for one that uses what it was not granted.
    pub async fn load(
        &self,
        manifest: Manifest,
        component: Vec<u8>,
        granted: BTreeSet<Capability>,
    ) -> Result<Plugin> {
        let version = Version::parse(SDK_VERSION).map_err(super::unready)?;
        if !VersionReq::parse(&manifest.plugin.sdk).is_ok_and(|range| range.matches(&version)) {
            return Err(Error::validation(
                "plugins.sdk_unsupported",
                vec![FieldError::new("plugin.sdk", "version_range")],
            )
            .with_param("sdk", SDK_VERSION));
        }
        if !manifest.plugin.kind.is_supported() {
            return Err(Error::validation(
                "plugins.type_unsupported",
                vec![FieldError::new("plugin.type", "supported")],
            )
            .with_param("type", manifest.plugin.kind.as_str()));
        }
        if component.len() > MAX_COMPONENT {
            return Err(invalid(format!(
                "{} bytes, and {MAX_COMPONENT} at most",
                component.len()
            )));
        }
        if !component.starts_with(&MAGIC) {
            return Err(invalid("not a component"));
        }
        let engine = self.engine.clone();
        let compiled = tokio::task::spawn_blocking(move || Component::from_binary(&engine, &component))
            .await
            .map_err(super::unready)?
            .map_err(|error| invalid(format!("{error:#}")))?;
        self.checked(&compiled, &granted)?;
        self.prepared(manifest, &compiled, granted)
    }

    /// Checks that a component asks only for what the contract has and the campus granted.
    fn checked(&self, component: &Component, granted: &BTreeSet<Capability>) -> Result<()> {
        let mut missing = BTreeSet::new();
        for (name, item) in component.component_type().imports(&self.engine) {
            let known = matches!(item.ty, ComponentItem::ComponentInstance(_));
            let Some(interface) = interface(name).filter(|_| known) else {
                return Err(invalid(format!(
                    "it asks for {name}, which is not of the contract"
                )));
            };
            if !FREE.contains(&interface) && !granted.iter().any(|c| c.interface() == interface) {
                missing.insert(interface.to_owned());
            }
        }
        if missing.is_empty() {
            return Ok(());
        }
        let fields = missing
            .iter()
            .map(|i| FieldError::new(format!("capabilities.{i}"), "required"));
        Err(Error::validation("plugins.capability_missing", fields.collect()))
    }

    /// The plugin, once its component has everything its type answers.
    fn prepared(
        &self,
        manifest: Manifest,
        component: &Component,
        granted: BTreeSet<Capability>,
    ) -> Result<Plugin> {
        let wrong = |error: wasmtime::Error| invalid(format!("{error:#}"));
        let pre = self.linker.instantiate_pre(component).map_err(wrong)?;
        let ready = match manifest.plugin.kind {
            PluginType::Local => Ready::Local(local::LocalPluginPre::new(pre.clone()).map_err(wrong)?),
            _ => Ready::Widget(widget::WidgetPluginPre::new(pre.clone()).map_err(wrong)?),
        };
        let hosts = granted.iter().filter_map(|c| match c {
            Capability::Http(host) => Some(host.clone()),
            _ => None,
        });
        Ok(Plugin {
            common: bindings::PluginPre::new(pre).map_err(wrong)?,
            ready,
            component: Arc::from(manifest.component()),
            schema: Arc::new(manifest.schema()),
            hosts: Arc::new(hosts.collect()),
            granted: Arc::new(granted),
            manifest: Arc::new(manifest),
            own_turns: Semaphore::new(usize::from(self.options.of_one.max(1))),
            turns: Arc::clone(&self.turns),
            beat: Arc::clone(&self.beat),
            platform: Arc::clone(&self.platform),
            options: self.options,
        })
    }
}
