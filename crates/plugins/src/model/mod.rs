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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What plugins answers: the plugins of a campus, those it was built with and those installed on it, what each asks
//! for, how it fails, and the publishers that are trusted.

use std::collections::BTreeMap;

use kampus_common::Timestamp;
use kampus_plugin_host::manifest::capability::CapabilityRisk;
use kampus_plugin_host::package::icon::Icon;
use kampus_view::View;
use serde::{Deserialize, Serialize};

kampus_common::define_id! {
    /// The identifier of a publisher.
    pub struct PublisherId;
}

/// How a plugin came to the campus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "PluginKind")]
pub enum Kind {
    /// It is built with the campus, and comes and goes with its releases.
    Native,
    /// It was installed from a package.
    Installed,
}

/// Where a plugin is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "PluginState")]
pub enum State {
    /// It waits for an administrator to grant what it asks for, and has never run.
    Waiting,
    /// It does not run, and its data stays.
    Disabled,
    /// It runs.
    Enabled,
}

impl State {
    /// Reads a state as stored; none for a plugin that was removed.
    pub(crate) fn read(text: &str) -> Option<Self> {
        match text {
            "waiting" => Some(Self::Waiting),
            "disabled" => Some(Self::Disabled),
            "enabled" => Some(Self::Enabled),
            _ => None,
        }
    }
}

/// Why a plugin does not run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "PluginReason")]
pub enum Reason {
    /// Somebody disabled it.
    Administrator,
    /// It failed several times in a row.
    Failures,
}

impl Reason {
    /// The reason as stored.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Administrator => "administrator",
            Self::Failures => "failures",
        }
    }

    /// Reads a reason as stored.
    pub(crate) fn read(text: &str) -> Option<Self> {
        [Self::Administrator, Self::Failures]
            .into_iter()
            .find(|reason| reason.as_str() == text)
    }
}

/// A plugin of the campus, as it is listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct PluginInfo {
    /// Its name in the campus, `<type>_<name>`.
    pub component: String,
    /// How it came.
    pub kind: Kind,
    /// Its type, such as `widget`.
    #[serde(rename = "type")]
    pub plugin_type: String,
    /// Its version; that of the one that waits when none ran yet.
    pub version: String,
    /// Where it is in its life; one built with the campus is always enabled.
    pub state: State,
    /// Why it does not run.
    pub reason: Option<Reason>,
    /// What this process found wrong when it loaded it, when it could not. One built with the campus says
    /// `plugins.name_taken` when another that was installed had its name: that one runs no more, and removing it deletes what
    /// it keeps.
    pub problem: Option<String>,
    /// The version that waits to take its place.
    pub waiting: Option<String>,
    /// Who publishes it; none for one built with the campus.
    pub publisher: Option<String>,
    /// Whether its publisher signed it; one built with the campus needs no signature.
    pub signed: bool,
    /// Its name by language; empty for one built with the campus, whose texts the client has.
    pub name: BTreeMap<String, String>,
    /// What it does by language, as its name.
    pub about: BTreeMap<String, String>,
    /// The drawing of its icon, when it was installed and brings one.
    pub icon: Option<Icon>,
    /// The name of its icon in the set of the client, or among those its code brings; none for one that was installed.
    pub symbol: Option<String>,
}

/// Something a plugin asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Asked {
    /// The capability, such as `read:courses` or `http:api.example.org`.
    pub capability: String,
    /// How much to think before granting it.
    #[schemars(with = "String")]
    pub risk: CapabilityRisk,
    /// Why it says it needs it, in its own words.
    pub because: String,
    /// Whether the version that runs has it already.
    pub granted: bool,
}

/// A version that waits for an administrator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct NewVersion {
    /// Its version.
    pub version: String,
    /// The digest of its package, which whoever grants it repeats: it is that one they looked at.
    pub digest: String,
    /// Whether its publisher signed it.
    pub signed: bool,
    /// Everything it asks for, the riskiest first.
    pub asks: Vec<Asked>,
    /// The tables it adds or changes.
    pub tables: Vec<String>,
    /// When it was uploaded.
    pub uploaded_at: Timestamp,
}

/// A plugin of the campus with everything there is to know of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct PluginDetail {
    /// The plugin.
    #[serde(flatten)]
    pub plugin: PluginInfo,
    /// Its identifier, the same in every version; none for one built with the campus.
    pub id: Option<String>,
    /// Its licence.
    pub license: String,
    /// Where to read about it.
    pub homepage: Option<String>,
    /// What the version that runs was granted, the riskiest first.
    pub granted: Vec<Asked>,
    /// The version that waits.
    pub next: Option<NewVersion>,
    /// Its tables.
    pub tables: Vec<String>,
    /// How much its tables take, in bytes.
    pub bytes: i64,
    /// How many files it keeps.
    pub files: i64,
    /// How many times it failed in the days its failures are kept.
    pub failures: i64,
    /// Whether it has settings of the campus.
    pub settings: bool,
    /// Its pages, by their names in their address.
    pub pages: Vec<String>,
    /// When it was installed; nothing while it waits to be.
    pub installed_at: Option<Timestamp>,
}

/// A time a plugin failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Recorded {
    /// The failure.
    pub id: uuid::Uuid,
    /// Its version then.
    pub version: String,
    /// What it was doing, such as `widget.render`.
    pub during: String,
    /// Why: `broken`, `computation`, `memory`, `time`, `calls` or `answer`.
    pub kind: String,
    /// What is known of it, for whoever makes the plugin.
    pub detail: String,
    /// When.
    pub at: Timestamp,
}

/// A publisher the campus trusts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Publisher {
    /// The publisher.
    pub id: PublisherId,
    /// The name its plugins give.
    pub name: String,
    /// Its public key, in base 64.
    pub key: String,
    /// When it was added.
    pub added_at: Timestamp,
}

/// A publisher to trust.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
pub struct NewPublisher {
    /// The name its plugins give, such as `org.example`.
    pub name: String,
    /// Its public key, in base 64.
    pub key: String,
}

/// What the pages of the campus write and draw of the installed plugins.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, schemars::JsonSchema)]
#[schemars(rename = "PluginNames")]
pub struct Names {
    /// Their texts in a language, by key: the names of plugins, and of their settings, permissions, events, jobs and
    /// pages.
    pub texts: BTreeMap<String, String>,
    /// The icon of each plugin that brings one.
    pub icons: BTreeMap<String, Icon>,
}

/// Something a plugin shows.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "PluginShown")]
pub struct Shown {
    /// The name of the plugin that shows it, which the page tells beside it.
    pub plugin: String,
    /// What it shows.
    pub view: View,
    /// The links to the images of the view, by file, good for a few minutes; one that is missing cannot be shown.
    pub images: BTreeMap<String, String>,
}

/// How a message is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "PluginMessageTone")]
pub enum MessageTone {
    /// Something to know.
    Neutral,
    /// It went well.
    Success,
    /// Something to look at.
    Warning,
    /// It went wrong.
    Danger,
}

/// A short message over the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "PluginMessage")]
pub struct Message {
    /// How it is shown.
    pub tone: MessageTone,
    /// Its text.
    pub text: String,
}

/// What an action of a view ended in.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "PluginActed")]
pub struct Acted {
    /// What takes the place of what was shown; none leaves it as it is.
    pub shown: Option<Shown>,
    /// A message to show.
    pub message: Option<Message>,
    /// The page of the campus to go to, as a path.
    pub go_to: Option<String>,
}
