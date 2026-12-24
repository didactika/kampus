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
// @package   kampus-view
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a person fills in. What they write goes to the action of the form as an object with a value for each field, by
//! its name. Nothing here asks for a password: the campus is the only one that does.

use serde::{Deserialize, Serialize};

use crate::element::Press;

/// One of the options of a field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewChoice"))]
#[serde(deny_unknown_fields)]
pub struct Choice {
    /// What the action receives.
    pub value: String,
    /// What the person reads.
    pub text: String,
}

impl Choice {
    /// An option.
    #[must_use]
    pub fn new(value: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
        }
    }
}

/// What a field takes, with the value it starts with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewInput"))]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Input {
    /// A text on one line; the action receives a text.
    Line {
        /// The value it starts with.
        #[serde(default)]
        value: String,
        /// The longest it may be, in characters.
        max: u32,
    },
    /// A text of several lines; the action receives a text.
    Lines {
        /// The value it starts with.
        #[serde(default)]
        value: String,
        /// The longest it may be, in characters.
        max: u32,
    },
    /// A number; the action receives a number, or nothing.
    Number {
        /// The value it starts with.
        #[serde(default)]
        value: Option<f64>,
        /// The smallest.
        #[serde(default)]
        min: Option<f64>,
        /// The largest.
        #[serde(default)]
        max: Option<f64>,
        /// Whether it only takes whole ones.
        #[serde(default)]
        whole: bool,
    },
    /// A day; the action receives it as `2027-01-31`, or nothing.
    Day {
        /// The value it starts with.
        #[serde(default)]
        value: Option<String>,
    },
    /// A day with a time, in the time zone of the person; the action receives an instant in RFC 3339, or nothing.
    Moment {
        /// The value it starts with.
        #[serde(default)]
        value: Option<String>,
    },
    /// Yes or no; the action receives a boolean.
    Switch {
        /// The value it starts with.
        #[serde(default)]
        value: bool,
    },
    /// One of some options; the action receives its value, empty when none is chosen.
    One {
        /// The options.
        options: Vec<Choice>,
        /// The value it starts with.
        #[serde(default)]
        value: String,
    },
    /// Some of some options; the action receives a list of values.
    Several {
        /// The options.
        options: Vec<Choice>,
        /// The values it starts with.
        #[serde(default)]
        values: Vec<String>,
    },
}

/// A field of a form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewField"))]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// Its name, by which the action receives it and the plugin says what is wrong with it.
    pub name: String,
    /// Its label.
    pub label: String,
    /// What helps to fill it in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Whether it cannot be left empty.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// What it takes.
    pub input: Input,
}

impl Field {
    /// A field that takes something.
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl Into<String>, input: Input) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            hint: None,
            required: false,
            input,
        }
    }

    /// A field of one line.
    #[must_use]
    pub fn line(
        name: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<String>,
        max: u32,
    ) -> Self {
        let value = value.into();
        Self::new(name, label, Input::Line { value, max })
    }

    /// The same with what helps to fill it in.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// The same, which cannot be left empty.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }
}

/// What a person fills in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewForm"))]
#[serde(deny_unknown_fields)]
pub struct Form {
    /// Its fields.
    pub fields: Vec<Field>,
    /// The text of the button that sends it, a verb.
    pub submit: String,
    /// The action it is sent to. It receives `{ "values": …, "input": … }`: what the person filled in, and the input
    /// said here.
    pub press: Press,
}

impl Form {
    /// A form that is sent to an action.
    #[must_use]
    pub fn new(submit: impl Into<String>, press: Press) -> Self {
        Self {
            fields: Vec::new(),
            submit: submit.into(),
            press,
        }
    }

    /// The same with a field more.
    #[must_use]
    pub fn field(mut self, field: Field) -> Self {
        self.fields.push(field);
        self
    }
}
