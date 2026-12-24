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

//! The manifest of an installable plugin, `kampus-plugin.toml`: who it is, what it asks the campus for and why, and
//! everything it adds. What it does not declare does not exist: an undeclared contribution is an error of the
//! manifest, and an undeclared call fails.

pub mod capability;
mod check;
pub mod contribution;

pub(crate) use check::{is_name, is_path};

use std::collections::BTreeMap;

use kampus_common::{Error, FieldError, Result};
use serde::{Deserialize, Serialize};

use crate::schema::{Migration, Schema};
use capability::Capability;
use contribution::{EventSpec, JobSpec, ListenerSpec, PageSpec, PermissionSpec, SettingSpec, WidgetSpec};

/// The name of the file in a package.
pub const FILE: &str = "kampus-plugin.toml";

/// The largest manifest, in bytes.
pub const MAX_BYTES: usize = 256 * 1024;

/// The types of plugin a campus may install.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginType {
    /// Something shown on the pages arranged as a grid.
    Widget,
    /// Pages of its own, and work in the background.
    Local,
    /// What a course holds.
    Activity,
    /// How the content of a course is presented.
    Outline,
    /// A way into a course.
    Enrolment,
    /// A step of signing in.
    Authentication,
    /// A report.
    Report,
    /// A type of question.
    Question,
    /// Design tokens and assets.
    Theme,
}

impl PluginType {
    /// The name of the type, which starts the name of its plugins.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Widget => "widget",
            Self::Local => "local",
            Self::Activity => "activity",
            Self::Outline => "outline",
            Self::Enrolment => "enrolment",
            Self::Authentication => "authentication",
            Self::Report => "report",
            Self::Question => "question",
            Self::Theme => "theme",
        }
    }

    /// Whether this host runs plugins of the type; the others keep their name for when it does.
    #[must_use]
    pub const fn is_supported(self) -> bool {
        matches!(self, Self::Widget | Self::Local)
    }
}

/// Who a plugin is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    /// Its identifier, a domain of its publisher written backwards (`org.example.agenda`): the same in every version.
    pub id: String,
    /// Its type.
    #[serde(rename = "type")]
    pub kind: PluginType,
    /// Its name among the plugins of its type, in lower-case letters, digits and `_`.
    pub name: String,
    /// Its version, semantic.
    pub version: String,
    /// Who publishes it, as the campus knows the key it is signed with.
    pub publisher: String,
    /// The versions of the contract it works with, such as `^1.0`.
    pub sdk: String,
    /// Its licence, as an SPDX expression.
    pub license: String,
    /// What it does, in one sentence in English, for whoever reads the manifest; people read the texts of `strings/`.
    pub summary: String,
    /// Where to read about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
}

/// Everything a plugin says about itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Who it is.
    pub plugin: Identity,
    /// What it asks the campus for, each with the reason an administrator reads.
    #[serde(default)]
    pub capabilities: BTreeMap<String, String>,
    /// The permissions it declares.
    #[serde(default)]
    pub permissions: Vec<PermissionSpec>,
    /// The settings a campus gives it.
    #[serde(default)]
    pub settings: Vec<SettingSpec>,
    /// The events it publishes.
    #[serde(default)]
    pub events: Vec<EventSpec>,
    /// The events it works on.
    #[serde(default)]
    pub listeners: Vec<ListenerSpec>,
    /// The jobs it runs.
    #[serde(default)]
    pub jobs: Vec<JobSpec>,
    /// Its pages, for a local plugin.
    #[serde(default)]
    pub pages: Vec<PageSpec>,
    /// The widget, for a plugin of that type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<WidgetSpec>,
    /// Its tables, as the steps that make them; a step that was published never changes.
    #[serde(default)]
    pub migrations: Vec<Migration>,
}

impl Manifest {
    /// Reads and checks a manifest.
    ///
    /// # Errors
    ///
    /// `validation` (`plugins.manifest_invalid`) naming everything wrong with it.
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() > MAX_BYTES {
            return Err(invalid(vec![FieldError::new(FILE, "length")]));
        }
        let manifest: Self = toml::from_str(text).map_err(|error| {
            invalid(vec![FieldError::new(FILE, "format")]).with_param("detail", error.message().to_owned())
        })?;
        let problems = manifest.problems();
        if problems.is_empty() {
            Ok(manifest)
        } else {
            Err(invalid(problems))
        }
    }

    /// The name of the plugin in the campus, `<type>_<name>`: what starts its texts, its permissions and its settings,
    /// and the name of its tables.
    #[must_use]
    pub fn component(&self) -> String {
        format!("{}_{}", self.plugin.kind.as_str(), self.plugin.name)
    }

    /// The capabilities it asks for, in order.
    #[must_use]
    pub fn requested(&self) -> Vec<Capability> {
        let mut found: Vec<Capability> = self.capabilities.keys().filter_map(|c| c.parse().ok()).collect();
        found.sort();
        found
    }

    /// The tables its migrations leave.
    #[must_use]
    pub fn schema(&self) -> Schema {
        Schema::of(&self.migrations).unwrap_or_default()
    }

    /// Everything wrong with it.
    #[must_use]
    pub fn problems(&self) -> Vec<FieldError> {
        check::problems(self)
    }
}

/// The error of a manifest with problems.
fn invalid(problems: Vec<FieldError>) -> Error {
    Error::validation("plugins.manifest_invalid", problems)
}
