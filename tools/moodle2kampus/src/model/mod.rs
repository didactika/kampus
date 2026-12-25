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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a plugin declares, in the terms of Kampus and without the form of either kind of plugin: the translators fill it
//! and the writers of native and of installable plugins read it.

pub mod name;
mod note;
mod operation;
mod piece;
mod schema;
mod view;

use std::collections::BTreeMap;

use serde::Serialize;

pub use note::{Item, Note, NoteState};
pub use operation::{Field, Operation, Shape, Verb};
pub use piece::{Caller, Logic, LogicState, Piece, Taken};
pub use schema::{Column, ColumnDefault, ColumnKind, Emptied, Origin, Reference, Step, Table};
pub use view::{Element, View};

/// Who a converted plugin is.
#[derive(Debug, Clone, Serialize)]
pub struct Identity {
    /// Its type in Kampus: `local`, `widget`, `activity` or `outline`.
    pub kind: &'static str,
    /// Its name, without the type.
    pub name: String,
    /// Its component, `<type>_<name>`, which names its schema and starts its codes and its texts.
    pub component: String,
    /// The name of the type of its service, such as `Loans`.
    pub service: String,
    /// Its version, semantic.
    pub version: String,
    /// How finished it is: `alpha`, `beta`, `rc` or `stable`.
    pub maturity: &'static str,
    /// What it is, in one sentence.
    pub summary: String,
    /// Its licence, as an SPDX expression.
    pub license: String,
    /// Who holds its rights.
    pub copyrights: Vec<String>,
    /// The component it comes from.
    pub source: String,
    /// The version it comes from, as people and as the platform write it.
    pub source_version: String,
}

impl Identity {
    /// The name of the component it comes from, without its type.
    #[must_use]
    pub fn source_name(&self) -> &str {
        self.source.split_once('_').map_or(&self.source, |(_, name)| name)
    }
}

/// A permission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Permission {
    /// Its capability in the plugin; empty for one the converter adds.
    pub source: String,
    /// Its name after that of the plugin, such as `view`.
    pub name: String,
    /// What it lets do, for the documentation.
    pub summary: String,
    /// Whether it changes something.
    pub writes: bool,
    /// What it may expose, as the variants of the risk are written.
    pub risks: Vec<&'static str>,
    /// The lowest kind of scope where it means something, in lower case.
    pub lowest: &'static str,
    /// The templates of roles that have a value for it, with the value: `Allow`, `Deny` or `Forbid`.
    pub roles: Vec<(&'static str, &'static str)>,
}

/// The kind of value of a setting, with its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SettingKind {
    /// On or off.
    Boolean {
        /// The value when none was chosen.
        default: bool,
    },
    /// One of some options.
    Choice {
        /// The options.
        options: Vec<String>,
        /// The value when none was chosen.
        default: String,
    },
    /// A whole number.
    Integer {
        /// The smallest.
        min: i64,
        /// The largest.
        max: i64,
        /// The value when none was chosen.
        default: i64,
    },
    /// A text.
    Text {
        /// The longest, in characters.
        max: usize,
        /// The value when none was chosen.
        default: String,
    },
    /// A text with format.
    RichText {
        /// The longest, in characters of HTML.
        max: usize,
    },
    /// An instant, or none.
    Instant,
    /// A number with two decimals.
    Decimal {
        /// The smallest.
        min: i64,
        /// The largest.
        max: i64,
        /// The value when none was chosen.
        default: i64,
    },
    /// A text with format, pictures and files.
    Content {
        /// The longest, in characters of HTML.
        max: usize,
    },
}

/// A setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Setting {
    /// Its name in the plugin.
    pub source: String,
    /// Its name after that of the plugin.
    pub name: String,
    /// The group it shows in.
    pub group: String,
    /// What it sets, in one sentence.
    pub summary: String,
    /// Its kind.
    pub kind: SettingKind,
}

/// An event the plugin publishes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Event {
    /// Its class in the plugin.
    pub source: String,
    /// Its name after that of the plugin, such as `item_lent`.
    pub name: String,
    /// What it means.
    pub summary: String,
    /// The fields of its payload.
    pub fields: Vec<String>,
    /// The fields that hold personal data.
    pub personal: Vec<String>,
    /// Whether it is written in the activity log: it says that something changed.
    pub audited: bool,
}

/// An event the plugin works on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listener {
    /// The event in the plugin.
    pub source: String,
    /// The event of Kampus.
    pub event: String,
    /// Its name, unique in the plugin.
    pub name: String,
    /// What it calls: a class and its method, or a function.
    pub handler: String,
}

/// Something the plugin does in the background.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Job {
    /// Its class in the plugin.
    pub source: String,
    /// Its name after that of the plugin.
    pub name: String,
    /// What it does.
    pub summary: String,
    /// When it runs by itself, as cron writes it in five parts.
    pub schedule: Option<String>,
}

/// A kind of notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notification {
    /// Its name in the plugin.
    pub source: String,
    /// Its name after that of the plugin.
    pub name: String,
    /// What it tells.
    pub summary: String,
    /// The channels it goes through unless a person chooses otherwise.
    pub channels: Vec<&'static str>,
    /// Whether it cannot be turned off.
    pub required: bool,
}

/// A column that names a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonColumn {
    /// Its name.
    pub name: String,
    /// Whether the row goes with the person, or only forgets them.
    pub deletes: bool,
}

/// Personal data the plugin keeps in a table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonalData {
    /// The table.
    pub table: String,
    /// The columns that name a person.
    pub columns: Vec<PersonColumn>,
    /// Why it is kept.
    pub purpose: String,
}

/// A cache.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cache {
    /// Its name in the plugin.
    pub source: String,
    /// Its name.
    pub name: String,
    /// How long an entry lives, in seconds.
    pub seconds: u64,
    /// Whether it is of one person or of one request, and not of everybody.
    pub personal: bool,
}

/// What a plugin shows where its type puts it: the widget, the activity or the outline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shown {
    /// The kinds of page a widget goes on.
    pub pages: Vec<&'static str>,
    /// Whether a page holds one at most.
    pub single: bool,
    /// Whether an activity is something people do, and not something they read.
    pub does: bool,
    /// What an activity supports.
    pub features: Vec<&'static str>,
    /// What whoever places it sets.
    pub fields: Vec<Setting>,
    /// The grade each course module of an activity gives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grade: Option<Grade>,
}

/// The grade each course module of an activity gives, by the settings that hold its numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Grade {
    /// The setting with the highest one.
    pub max: String,
    /// The setting with the one that passes.
    pub pass: String,
}

/// A converted plugin.
#[derive(Debug, Clone, Serialize)]
pub struct Model {
    /// Who it is.
    pub identity: Identity,
    /// Its tables, each after those it refers to.
    pub tables: Vec<Table>,
    /// The upgrade steps after the first, when the first is asked to be of an older version.
    pub steps: Vec<Step>,
    /// Its permissions.
    pub permissions: Vec<Permission>,
    /// Its settings.
    pub settings: Vec<Setting>,
    /// Its events.
    pub events: Vec<Event>,
    /// Its reactions to events.
    pub listeners: Vec<Listener>,
    /// Its jobs.
    pub jobs: Vec<Job>,
    /// Its notifications.
    pub notifications: Vec<Notification>,
    /// What its API answers.
    pub operations: Vec<Operation>,
    /// The functions of its service.
    pub pieces: Vec<Piece>,
    /// The personal data it keeps.
    pub personal: Vec<PersonalData>,
    /// Its caches.
    pub caches: Vec<Cache>,
    /// What it shows where its type puts it; none for a local plugin.
    pub shown: Option<Shown>,
    /// Its texts, by language and key, with the name of the component before each key.
    pub strings: BTreeMap<String, BTreeMap<String, String>>,
    /// The key each text of the plugin has now, by the key it had.
    pub text_keys: BTreeMap<String, String>,
    /// Its views.
    pub views: Vec<View>,
    /// What a person has to know, check or do.
    pub notes: Vec<Note>,
}

impl Model {
    /// Whether it has something to do or to keep, and so a service.
    #[must_use]
    pub fn has_service(&self) -> bool {
        !(self.tables.is_empty()
            && self.pieces.is_empty()
            && self.settings.is_empty()
            && self.notifications.is_empty()
            && self.events.is_empty()
            && self.caches.is_empty())
    }

    /// Whether it asks for courses: it keeps something of them, or somebody may do something in them.
    #[must_use]
    pub fn needs_courses(&self) -> bool {
        self.has_service()
            && (self
                .tables
                .iter()
                .flat_map(|t| &t.columns)
                .filter_map(|c| c.reference.as_ref())
                .any(|r| r.module == Some("courses"))
                || self
                    .permissions
                    .iter()
                    .any(|p| matches!(p.lowest, "course" | "activity")))
    }

    /// Its tables once every step ran.
    #[must_use]
    pub fn tables_now(&self) -> Vec<Table> {
        let mut tables = self.tables.clone();
        for step in &self.steps {
            tables.extend(step.tables.iter().cloned());
            for (name, column) in &step.columns {
                if let Some(table) = tables.iter_mut().find(|t| t.name == *name) {
                    table.columns.push(column.clone());
                }
            }
        }
        tables
    }

    /// A table by the name it had.
    #[must_use]
    pub fn table_from(&self, source: &str) -> Option<&Table> {
        self.tables.iter().find(|t| t.source == source)
    }

    /// A permission by the capability it was.
    #[must_use]
    pub fn permission_from(&self, source: &str) -> Option<&Permission> {
        self.permissions.iter().find(|p| p.source == source)
    }

    /// A setting by the name it had.
    #[must_use]
    pub fn setting_from(&self, source: &str) -> Option<&Setting> {
        self.settings.iter().find(|s| s.source == source)
    }
}
