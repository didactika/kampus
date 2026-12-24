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

//! What the API of a converted plugin answers.

use serde::Serialize;

/// The method of an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verb {
    /// It reads.
    Get,
    /// It changes something.
    Post,
}

/// What a value is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Shape {
    /// Nothing.
    Nothing,
    /// An identifier.
    Uuid,
    /// A text.
    Text,
    /// A whole number.
    Integer,
    /// An exact number.
    Decimal,
    /// Yes or no.
    Boolean,
    /// An instant.
    Timestamp,
    /// A list.
    List {
        /// What it holds.
        of: Box<Shape>,
    },
    /// An object.
    Object {
        /// The name of its type.
        name: String,
        /// Its fields.
        fields: Vec<Field>,
    },
    /// What the converter could not read: any JSON.
    Any,
}

/// A field of an object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Field {
    /// Its name in the plugin.
    pub source: String,
    /// Its name.
    pub name: String,
    /// What it is, for people.
    pub summary: String,
    /// Whether it may be left out.
    pub optional: bool,
    /// Its value when it is left out, as JSON.
    pub default: Option<serde_json::Value>,
    /// What it holds.
    pub shape: Shape,
}

/// An operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Operation {
    /// The function of the plugin.
    pub source: String,
    /// The class that holds it and its method.
    pub handler: (String, String),
    /// The name of its function.
    pub name: String,
    /// Its method.
    pub verb: Verb,
    /// Whether it only reads, which some do with a `POST`.
    pub reads: bool,
    /// Its path.
    pub path: String,
    /// What it does, in one line.
    pub summary: String,
    /// What it takes.
    pub takes: Shape,
    /// What it answers.
    pub answers: Shape,
    /// The permissions it says it asks for, by their names in the plugin.
    pub permissions: Vec<String>,
}
