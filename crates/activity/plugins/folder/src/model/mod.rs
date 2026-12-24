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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A folder and what is inside.

use kampus_common::Timestamp;
use kampus_files::FileId;
use serde::Serialize;

kampus_common::define_id! {
    /// Identifies a file or a folder inside a folder activity.
    pub struct EntryId;
}

/// A file or a folder inside.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Entry {
    /// The entry.
    pub id: EntryId,
    /// Where it is: its name after those of the folders it is in, such as `Unit 1/Reading.pdf`.
    pub path: String,
    /// The file; none for a folder.
    pub file: Option<FileId>,
    /// The media type of the file.
    pub media_type: Option<String>,
    /// The size of the file, in bytes.
    pub size: Option<i64>,
    /// When it was added.
    pub created_at: Timestamp,
}

/// Whether a folder is sent whole in one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Archive {
    /// It is.
    Offered,
    /// Its teacher or the campus does not offer it, or it has no files.
    Off,
    /// It has more than the campus sends at once.
    TooLarge,
}

/// A folder as a person finds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Folder {
    /// Its files and folders, by path.
    pub entries: Vec<Entry>,
    /// Whether its folders come open.
    pub expanded: bool,
    /// Whether it is sent whole in one file.
    pub archive: Archive,
    /// The size of all its files, in bytes.
    pub size: i64,
    /// Whether the person keeps its files.
    pub manages: bool,
}
