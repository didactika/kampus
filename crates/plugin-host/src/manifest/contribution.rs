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

//! What a plugin adds to the campus, as its manifest writes it: the same contributions a module of the build declares,
//! named without the name of the plugin, which the campus puts before them.

use kampus_module::{Cells, PermissionKind, Resize, Risk, ScopeKind, WidgetSize};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A permission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PermissionSpec {
    /// Its name, such as `notes.manage`.
    pub name: String,
    /// Whether it only reads.
    pub kind: PermissionKind,
    /// What it may expose.
    #[serde(default)]
    pub risks: Vec<Risk>,
    /// The lowest kind of scope where it means something.
    pub lowest: ScopeKind,
    /// The roles of a new campus that hold it, by the code of their template, such as `teacher`.
    #[serde(default)]
    pub roles: Vec<String>,
}

/// The kind of value of a setting, with its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum KindSpec {
    /// On or off.
    Boolean {
        /// The value when none was chosen.
        #[serde(default)]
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
        #[serde(default)]
        default: String,
    },
    /// A text with format.
    RichText {
        /// The longest, in characters of HTML.
        max: usize,
    },
}

/// A setting a campus gives the plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingSpec {
    /// Its name.
    pub name: String,
    /// Its kind, with its default.
    #[serde(flatten)]
    pub kind: KindSpec,
    /// The kinds of scope where it may be set; the campus when none is said.
    #[serde(default = "campus")]
    pub levels: Vec<ScopeKind>,
    /// The permission of the plugin that sets it; without one, whoever manages the plugins of the campus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
}

/// The level of a setting that says none.
fn campus() -> Vec<ScopeKind> {
    vec![ScopeKind::Campus]
}

/// An event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventSpec {
    /// Its name, such as `note_written`.
    pub name: String,
    /// What it means, in English, for developers and operators.
    pub summary: String,
    /// The fields of its payload.
    #[serde(default)]
    pub fields: Vec<String>,
    /// The fields that hold personal data.
    #[serde(default)]
    pub personal: Vec<String>,
    /// Whether each one is written in the log of the activity of the campus.
    #[serde(default)]
    pub audited: bool,
}

/// An event the plugin works on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListenerSpec {
    /// The event, whole, such as `courses.course_created`.
    pub event: String,
}

/// A job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobSpec {
    /// Its name.
    pub name: String,
    /// What it does, in English, for operators.
    pub summary: String,
    /// How many times it is tried.
    #[serde(default = "attempts")]
    pub attempts: u16,
    /// The wait before it is tried again, in seconds; it doubles each time.
    #[serde(default = "backoff")]
    pub backoff_seconds: u32,
    /// When it runs by itself: minute, hour, day of the month, month and day of the week, in UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
}

/// The attempts of a job that says none.
const fn attempts() -> u16 {
    5
}

/// The wait of a job that says none.
const fn backoff() -> u32 {
    30
}

/// A page of a local plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageSpec {
    /// Its name in its address; `index` is the one the plugin opens at.
    pub name: String,
    /// The permission of the plugin that opens it; anyone signed in without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
}

/// The cells a widget takes: columns and rows.
pub type CellsSpec = [u8; 2];

/// How a widget may be resized.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResizeSpec {
    /// It keeps its size.
    #[default]
    None,
    /// Its width.
    Horizontal,
    /// Its height.
    Vertical,
    /// Both.
    Both,
}

/// The sizes of a widget on a kind of page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SizeSpec {
    /// The kind of page.
    pub page: String,
    /// The smallest.
    pub min: CellsSpec,
    /// The one it starts with.
    pub default: CellsSpec,
    /// The largest.
    pub max: CellsSpec,
    /// How it is resized.
    #[serde(default)]
    pub resize: ResizeSpec,
    /// Whether it is as tall as its content: only its width is chosen then.
    #[serde(default)]
    pub grows: bool,
}

impl SizeSpec {
    /// The sizes as a page takes them, on the kind of page it calls `page`.
    #[must_use]
    pub fn on(&self, page: &'static str) -> WidgetSize {
        let cells = |[w, h]: CellsSpec| Cells::new(w, h);
        WidgetSize {
            page_kind: page,
            min: cells(self.min),
            default: cells(self.default),
            max: cells(self.max),
            resize: match self.resize {
                ResizeSpec::None => Resize::None,
                ResizeSpec::Horizontal => Resize::Horizontal,
                ResizeSpec::Vertical => Resize::Vertical,
                ResizeSpec::Both => Resize::Both,
            },
            bands: &[],
            grows: self.grows,
        }
    }
}

/// A setting of each widget placed on a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetSettingSpec {
    /// Its name.
    pub name: String,
    /// Its kind, with its default.
    #[serde(flatten)]
    pub kind: KindSpec,
    /// Whether it may not be left empty.
    #[serde(default)]
    pub required: bool,
    /// Whether it is written in every language.
    #[serde(default)]
    pub translatable: bool,
}

/// The widget of a plugin of that type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WidgetSpec {
    /// Whether a page holds it once at most.
    #[serde(default)]
    pub single: bool,
    /// Its sizes, one for each kind of page it goes on.
    pub sizes: Vec<SizeSpec>,
    /// Its settings.
    #[serde(default)]
    pub settings: Vec<WidgetSettingSpec>,
}

impl KindSpec {
    /// The default, as a value.
    #[must_use]
    pub fn default_value(&self) -> Value {
        match self {
            Self::Boolean { default } => Value::from(*default),
            Self::Choice { default, .. } | Self::Text { default, .. } => Value::from(default.as_str()),
            Self::Integer { default, .. } => Value::from(*default),
            Self::RichText { .. } => Value::from(""),
        }
    }

    /// Whether the kind makes sense and takes its own default.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        match self {
            Self::Boolean { .. } => true,
            Self::Choice { options, default } => {
                (1..=100).contains(&options.len())
                    && options.contains(default)
                    && options.iter().all(|o| super::check::is_name(o))
            }
            Self::Integer { min, max, default } => (min..=max).contains(&default),
            Self::Text { max, default } => (1..=10_000).contains(max) && default.chars().count() <= *max,
            Self::RichText { max } => (1..=100_000).contains(max),
        }
    }
}
