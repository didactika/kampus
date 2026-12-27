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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A bank with its folders, and the other banks somebody may take questions from.

use kampus_access::{ScopeId, ScopeKind};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A folder of a bank.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "QuestionFolder")]
pub struct Folder {
    /// The folder.
    pub id: Uuid,
    /// The one it is in; none for one at the top.
    pub parent: Option<Uuid>,
    /// Its name.
    pub name: String,
    /// How many questions it has, without those of the folders in it.
    pub questions: i64,
}

/// A place with a bank.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "QuestionBankPlace")]
pub struct Place {
    /// Its scope.
    pub scope: ScopeId,
    /// Whether it is a course or a category.
    pub kind: ScopeKind,
    /// Its name.
    pub name: String,
    /// How many questions it has.
    pub questions: i64,
    /// Whether the caller writes in it.
    pub may_manage: bool,
}

/// A type of question as it is offered to whoever writes one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "QuestionTypeOffered")]
pub struct TypeOffered {
    /// Its code, whose name is among the texts of its plugin.
    pub code: &'static str,
    /// The name of its icon.
    pub icon: &'static str,
    /// Whether somebody answers it, and it has a mark.
    pub asks: bool,
}

/// The bank of a course or a category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "QuestionBank")]
pub struct Bank {
    /// Where it is.
    pub place: Place,
    /// Its folders, by name.
    pub folders: Vec<Folder>,
    /// How many questions are in no folder.
    pub loose: i64,
    /// The tags of its questions, by name.
    pub tags: Vec<String>,
    /// The types of question of the campus: those somebody answers, and then the others.
    pub types: Vec<TypeOffered>,
    /// The banks of the categories above it, the nearest first, whose questions may be taken too.
    pub above: Vec<Place>,
}

/// What is written of a folder.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "QuestionFolderFields")]
pub struct FolderFields {
    /// Its name.
    #[schemars(length(min = 1, max = 200))]
    pub name: String,
    /// The one it goes in; at the top without it.
    #[serde(default)]
    pub parent: Option<Uuid>,
}
