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
// @package   kampus-module
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The kinds of value a module declares for its preferences and settings: each one with its default,
//! and what it accepts.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A kind of value as it is stored and as a client reads it to build a field: its type and bounds, without
/// its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StoredKind {
    /// On or off.
    Boolean {},
    /// One of a list of options.
    Choice {
        /// The options.
        options: Vec<String>,
    },
    /// A whole number in a range.
    Integer {
        /// The smallest value.
        min: i64,
        /// The largest value.
        max: i64,
    },
    /// Text of at most some characters.
    Text {
        /// The longest text.
        max: usize,
    },
    /// Rich text in the one format of user content: at most some characters of HTML.
    RichText {
        /// The longest HTML.
        max: usize,
    },
    /// The code of an installed plugin of a type, chosen among those the client has.
    Plugin {
        /// The type of plugin, such as `outline`.
        of: String,
    },
    /// A date with its time, or none.
    Instant {},
    /// The name of a time zone, such as `Atlantic/Canary`.
    TimeZone {},
    /// A number in a range, with two decimals at most.
    Decimal {
        /// The smallest value.
        min: i64,
        /// The largest value.
        max: i64,
    },
    /// The text of a teacher, with headings, tables, pictures and files inside: at most some characters of HTML.
    Content {
        /// The longest HTML.
        max: usize,
    },
    /// A list of rows, each with the same fields and an identifier it keeps.
    Rows {
        /// The most rows.
        max: usize,
        /// The fields of each row, in their order.
        fields: Vec<StoredField>,
    },
}

/// A field of the rows of a value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StoredField {
    /// Its key, unique in the row.
    pub key: String,
    /// The kind of value it takes.
    pub kind: StoredKind,
}

impl From<ValueKind> for StoredKind {
    fn from(kind: ValueKind) -> Self {
        match kind {
            ValueKind::Boolean { .. } => Self::Boolean {},
            ValueKind::Choice { options, .. } => Self::Choice {
                options: options.iter().map(|&o| o.to_owned()).collect(),
            },
            ValueKind::Integer { min, max, .. } => Self::Integer { min, max },
            ValueKind::Text { max, .. } => Self::Text { max },
            ValueKind::RichText { max } => Self::RichText { max },
            ValueKind::Plugin { of, .. } => Self::Plugin { of: of.to_owned() },
            ValueKind::Instant => Self::Instant {},
            ValueKind::TimeZone { .. } => Self::TimeZone {},
            ValueKind::Decimal { min, max, .. } => Self::Decimal { min, max },
            ValueKind::Content { max } => Self::Content { max },
            ValueKind::Rows { max, fields } => Self::Rows {
                max,
                fields: fields
                    .iter()
                    .map(|field| StoredField {
                        key: field.key.to_owned(),
                        kind: field.kind.into(),
                    })
                    .collect(),
            },
        }
    }
}

/// The type of a declared value, with its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    /// On or off.
    Boolean {
        /// The value when none was chosen.
        default: bool,
    },
    /// One of a list of options.
    Choice {
        /// The options.
        options: &'static [&'static str],
        /// The value when none was chosen.
        default: &'static str,
    },
    /// A whole number in a range.
    Integer {
        /// The smallest value.
        min: i64,
        /// The largest value.
        max: i64,
        /// The value when none was chosen.
        default: i64,
    },
    /// Text of at most some characters.
    Text {
        /// The longest text.
        max: usize,
        /// The value when none was chosen.
        default: &'static str,
    },
    /// Rich text in the one format of user content, kept sanitised: at most some characters of HTML, empty when none
    /// was chosen.
    RichText {
        /// The longest HTML.
        max: usize,
    },
    /// The code of an installed plugin of a type, such as the outline a course is presented with.
    Plugin {
        /// The type of plugin, such as `outline`.
        of: &'static str,
        /// The code chosen when none was.
        default: &'static str,
    },
    /// A date with its time, in RFC 3339; an empty text, the default, is none.
    Instant,
    /// The name of a time zone of the IANA database, such as `Atlantic/Canary`.
    TimeZone {
        /// The one chosen when none was.
        default: &'static str,
    },
    /// A number in a range, with two decimals at most, such as a grade.
    Decimal {
        /// The smallest value.
        min: i64,
        /// The largest value.
        max: i64,
        /// The value when none was chosen.
        default: i64,
    },
    /// The text of a teacher in the format of content, kept sanitised: rich text with headings, tables, pictures and
    /// files inside, which activities keeps with the course module. Only for the settings of a type of activity.
    Content {
        /// The longest HTML.
        max: usize,
    },
    /// A list of rows with the same fields, none by default, such as the options of a question. Each row has an `id`,
    /// given when it is first kept, so what people did with it can point to it. Only for the settings of a type of
    /// activity.
    Rows {
        /// The most rows.
        max: usize,
        /// The fields of each row, none of them a list of rows or a content.
        fields: &'static [crate::ActivitySetting],
    },
}

/// Whether a text is an instant, or empty.
fn instant(text: &str) -> bool {
    text.is_empty() || kampus_common::Timestamp::parse_rfc3339(text).is_ok()
}

/// Whether a text is the name of a time zone, the one of no known place apart.
fn time_zone(text: &str) -> bool {
    jiff::tz::TimeZone::get(text).is_ok_and(|zone| !zone.is_unknown())
}

/// Whether a number is in a range and has two decimals at most.
fn decimal(number: &serde_json::Number, min: i64, max: i64) -> bool {
    let Ok(value) = number.to_string().parse::<rust_decimal::Decimal>() else {
        return false;
    };
    value.normalize().scale() <= 2 && value >= min.into() && value <= max.into()
}

/// The identifier of a row, when it has one that is an identifier.
fn row_id(row: &serde_json::Map<String, Value>) -> Option<uuid::Uuid> {
    row.get(ROW_ID)
        .and_then(Value::as_str)
        .and_then(|id| id.parse().ok())
}

/// The key of the identifier of a row.
pub const ROW_ID: &str = "id";

/// The longest code of a plugin.
const PLUGIN_CODE: usize = 64;

/// Whether a text may be the code of a plugin.
fn plugin_code(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= PLUGIN_CODE
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

impl ValueKind {
    /// The default, as a value.
    #[must_use]
    pub fn default_value(self) -> Value {
        match self {
            Self::Boolean { default } => Value::Bool(default),
            Self::Choice { default, .. }
            | Self::Text { default, .. }
            | Self::Plugin { default, .. }
            | Self::TimeZone { default } => Value::String(default.to_owned()),
            Self::RichText { .. } | Self::Content { .. } | Self::Instant => Value::String(String::new()),
            Self::Integer { default, .. } | Self::Decimal { default, .. } => Value::from(default),
            Self::Rows { .. } => Value::Array(Vec::new()),
        }
    }

    /// Whether a value is of this kind and within its bounds.
    #[must_use]
    pub fn accepts(self, value: &Value) -> bool {
        match (self, value) {
            (Self::Boolean { .. }, Value::Bool(_)) => true,
            (Self::Choice { options, .. }, Value::String(text)) => options.contains(&text.as_str()),
            (Self::Integer { min, max, .. }, Value::Number(n)) => {
                n.as_i64().is_some_and(|n| (min..=max).contains(&n))
            }
            (Self::Plugin { .. }, Value::String(text)) => plugin_code(text),
            (
                Self::Text { max, .. } | Self::RichText { max } | Self::Content { max },
                Value::String(text),
            ) => text.chars().count() <= max,
            (Self::Instant, Value::String(text)) => instant(text),
            (Self::TimeZone { .. }, Value::String(text)) => time_zone(text),
            (Self::Decimal { min, max, .. }, Value::Number(n)) => decimal(n, min, max),
            (Self::Rows { max, fields }, Value::Array(rows)) => {
                rows.len() <= max
                    && rows.iter().all(|row| {
                        row.as_object().is_some_and(|row| {
                            row.iter().all(|(key, value)| {
                                if key == ROW_ID {
                                    row_id(row).is_some()
                                } else {
                                    fields.iter().any(|f| f.key == key && f.kind.accepts(value))
                                }
                            })
                        })
                    })
            }
            _ => false,
        }
    }

    /// A list of rows as it is kept: every row with an identifier no other has and a value for each field.
    #[must_use]
    pub fn completed_rows(fields: &[crate::ActivitySetting], rows: Vec<Value>) -> Vec<Value> {
        let mut seen = std::collections::HashSet::new();
        rows.into_iter()
            .filter_map(|row| match row {
                Value::Object(row) => Some(row),
                _ => None,
            })
            .map(|mut row| {
                let id = row_id(&row)
                    .filter(|id| seen.insert(*id))
                    .unwrap_or_else(uuid::Uuid::now_v7);
                row.insert(ROW_ID.to_owned(), Value::String(id.to_string()));
                for field in fields {
                    row.entry(field.key).or_insert_with(|| field.kind.default_value());
                }
                Value::Object(row)
            })
            .collect()
    }

    /// The kind as stored, so a value is checked against it without the declaration in hand.
    #[must_use]
    pub fn stored(self) -> Value {
        serde_json::to_value(StoredKind::from(self)).unwrap_or(Value::Null)
    }

    /// Whether a value is of a kind as [`ValueKind::stored`] wrote it, and within its bounds.
    #[must_use]
    pub fn stored_accepts(kind: &Value, value: &Value) -> bool {
        let bound = |name: &str| kind.get(name).and_then(Value::as_i64);
        match (kind.get("type").and_then(Value::as_str), value) {
            (Some("boolean"), Value::Bool(_)) => true,
            (Some("integer"), Value::Number(n)) => match (n.as_i64(), bound("min"), bound("max")) {
                (Some(n), Some(min), Some(max)) => (min..=max).contains(&n),
                _ => false,
            },
            (Some("plugin"), Value::String(text)) => plugin_code(text),
            (Some("instant"), Value::String(text)) => instant(text),
            (Some("time_zone"), Value::String(text)) => time_zone(text),
            (Some("decimal"), Value::Number(n)) => match (bound("min"), bound("max")) {
                (Some(min), Some(max)) => decimal(n, min, max),
                _ => false,
            },
            (Some("text" | "rich_text"), Value::String(text)) => bound("max")
                .and_then(|m| usize::try_from(m).ok())
                .is_some_and(|m| text.chars().count() <= m),
            (Some("choice"), Value::String(text)) => kind
                .get("options")
                .and_then(Value::as_array)
                .is_some_and(|o| o.iter().any(|x| x.as_str() == Some(text))),
            _ => false,
        }
    }
}
