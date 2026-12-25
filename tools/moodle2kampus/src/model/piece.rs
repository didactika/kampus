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

//! The pieces of logic of a converted plugin: each function of its service, written or waiting for somebody.

use serde::Serialize;

/// What calls a piece.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "called_by", rename_all = "snake_case")]
pub enum Caller {
    /// An operation of the API, by the name of its function.
    Operation {
        /// The name.
        name: String,
    },
    /// A job, by its name.
    Job {
        /// The name.
        name: String,
    },
    /// A listener or several.
    Listener,
    /// Other code of the plugin.
    Plugin,
}

/// How far a piece is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LogicState {
    /// It is whole.
    Written,
    /// It starts, without changing anything, and stops where somebody has to go on.
    Partly,
    /// It only answers that nobody wrote it yet.
    #[default]
    Waiting,
}

/// Something a function takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Taken {
    /// Its name.
    pub name: String,
    /// Its type in Rust.
    pub ty: String,
}

/// The function of a piece in Rust, as far as the converter is certain of it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each one is something else its writer has to know"
)]
pub struct Logic {
    /// How far it is.
    pub state: LogicState,
    /// Whether it belongs to the service and not only to its type.
    pub receiver: bool,
    /// Whether it asks who asks.
    pub actor: bool,
    /// What it takes.
    pub takes: Vec<Taken>,
    /// The type in Rust of what it answers.
    pub answers: String,
    /// Whether it waits for something.
    pub awaits: bool,
    /// Whether it may fail.
    pub fails: bool,
    /// What it fails with, a sentence for each.
    pub errors: Vec<String>,
    /// Its code.
    #[serde(skip)]
    pub code: String,
    /// The line of the plugin it stops at.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    /// Why it stops there, as a sentence without its full stop.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// What the plugin did from there on, told in words; what one written whole leaves out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<String>,
}

/// A piece of logic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Piece {
    /// What it was in the plugin: a function, or a class and its method.
    pub source: String,
    /// The file that has it.
    pub file: String,
    /// Its line.
    pub line: usize,
    /// The file of the service that holds it now, without its ending.
    pub module: String,
    /// The name of its function.
    pub name: String,
    /// What it does.
    pub summary: String,
    /// What calls it.
    pub caller: Caller,
    /// Its function in Rust.
    pub logic: Logic,
}
