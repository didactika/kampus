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

//! The work a conversion leaves: a package for each function that waits for somebody, with all that whoever writes it
//! needs, and the loop that gives the packages to an assistant and keeps only the answers that pass.

pub(crate) mod command;
mod finish;
mod packages;
mod patch;
mod place;
mod tidy;

use serde::{Deserialize, Serialize};

pub use finish::{Finished, Outcome, Task, finish};
pub(crate) use packages::packages;
pub use patch::apply;

/// The folder of the packages, inside the one of the conversion.
pub const WORK: &str = "work";

/// The form of the packages, which grows when a program that reads them has to change.
pub const FORMAT: u32 = 1;

/// All that is needed to write one function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    /// The form of the package.
    pub format: u32,
    /// The component of the plugin.
    pub plugin: String,
    /// What is asked for, in a sentence.
    pub task: String,
    /// The function.
    pub function: Wanted,
    /// What it was.
    pub source: Original,
    /// The tests of the plugin that called it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Original>,
    /// The tables it reads or writes, as they are now.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<Touched>,
    /// What it used of its platform, with what each thing is in Kampus.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equivalences: Vec<Equivalent>,
    /// The functions of the plugin that are there to be called.
    pub helpers: Vec<Helper>,
    /// The tests that are expected with it.
    pub tests: Vec<String>,
    /// The rules of the answer.
    pub answer: Vec<String>,
}

impl Package {
    /// What names it: its file of the service and its function.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}::{}", self.function.module, self.function.name)
    }
}

/// The function that is wanted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wanted {
    /// Its name.
    pub name: String,
    /// The part of the service that has it.
    pub module: String,
    /// Its file, from the folder of the plugin.
    pub file: String,
    /// Its signature, which what calls it relies on.
    pub signature: String,
    /// What it does.
    pub summary: String,
    /// What calls it.
    pub called_by: String,
    /// Whether its beginning is written already.
    pub begun: bool,
    /// Why the converter stopped.
    pub stops: String,
    /// What is left, step by step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<String>,
}

/// Some code of the plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Original {
    /// What it was: a function, or a class and its method.
    pub name: String,
    /// The file.
    pub file: String,
    /// Its first line.
    pub line: usize,
    /// Its text.
    pub text: String,
}

/// A table a function touches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Touched {
    /// Its name in the plugin.
    pub source: String,
    /// Its name.
    pub name: String,
    /// What its rows are.
    pub about: String,
    /// Its columns.
    pub columns: Vec<Field>,
}

/// A column of a table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    /// Its name in the plugin.
    pub source: String,
    /// Its name.
    pub name: String,
    /// Its type in the database.
    #[serde(rename = "type")]
    pub kind: String,
    /// Whether a row may be without it.
    pub nullable: bool,
    /// The table it refers to, with its module when it is not of the plugin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refers_to: Option<String>,
    /// What it holds.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
}

/// Something of the platform a function used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Equivalent {
    /// What it was.
    pub was: String,
    /// What it is.
    pub is: String,
    /// What to know when changing it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// A function that is there to be called.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Helper {
    /// Its signature.
    pub signature: String,
    /// What it does.
    pub about: String,
}

/// What an assistant reads: a package, with how the file is now and what happened to its last answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Asked<'p> {
    /// The package.
    #[serde(flatten)]
    pub package: &'p Package,
    /// The whole file of the function, as it is now.
    pub present: &'p str,
    /// Which attempt this is, from one.
    pub attempt: usize,
    /// What the last answer was and why it was not kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<&'p Refused>,
}

/// An answer that was not kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refused {
    /// What it was.
    pub answer: String,
    /// Why it was not kept.
    pub why: String,
}
