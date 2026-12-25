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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Where a forum keeps files: those of its messages.

use kampus_access::Actor;
use kampus_module::{FileAreaDeclaration, FileOwner, FileRead};

use crate::Forums;
use crate::permissions::ANSWER;

/// The largest file, in megabytes, whatever a forum says.
pub const MAX_MEGABYTES: i64 = 500;

/// The area of the files of the messages.
pub const FILES: &str = "activity_forum.files";

/// The file areas of this plugin.
pub const FILE_AREAS: &[FileAreaDeclaration] = &[FileAreaDeclaration {
    code: FILES,
    summary: "The files of the messages of a forum",
    max_size: MAX_MEGABYTES.unsigned_abs() * 1024 * 1024,
    allowed_types: &["*/*"],
    upload_permission: ANSWER,
    readable: |read| Box::pin(readable(read)),
    owner: Some(FileOwner {
        table: "message_file",
        column: "file_id",
    }),
}];

/// A file is read by whoever reads its message; a visitor has none.
async fn readable(read: FileRead<'_>) -> kampus_common::Result<bool> {
    let Some(reader) = Actor::reading(read.principal, read.viewing) else {
        return Ok(false);
    };
    read.services
        .service::<Forums>()?
        .file_readable(&reader, read.file, read.services)
        .await
}
