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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Where an assignment keeps files: those people hand in and those given back with a grade.

use kampus_access::Actor;
use kampus_module::{FileAreaDeclaration, FileOwner, FileRead};

use crate::Assignments;
use crate::permissions::{GRADE, SUBMIT};

/// The largest file, in megabytes, whatever an assignment says.
pub const MAX_MEGABYTES: i64 = 500;

/// The area of the files people hand in.
pub const WORK: &str = "activity_assignment.work";

/// The area of the files given back with a grade.
pub const FEEDBACK: &str = "activity_assignment.feedback";

/// The file areas of this plugin.
pub const FILE_AREAS: &[FileAreaDeclaration] = &[
    FileAreaDeclaration {
        code: WORK,
        summary: "The files people hand in",
        max_size: MAX_MEGABYTES.unsigned_abs() * 1024 * 1024,
        allowed_types: &["*/*"],
        upload_permission: SUBMIT,
        readable: |read| Box::pin(work_readable(read)),
        owner: Some(FileOwner {
            table: "submission_file",
            column: "file_id",
        }),
    },
    FileAreaDeclaration {
        code: FEEDBACK,
        summary: "The files given back with a grade",
        max_size: MAX_MEGABYTES.unsigned_abs() * 1024 * 1024,
        allowed_types: &["*/*"],
        upload_permission: GRADE,
        readable: |read| Box::pin(feedback_readable(read)),
        owner: Some(FileOwner {
            table: "feedback_file",
            column: "file_id",
        }),
    },
];

/// A file handed in is read by whoever handed it in and by whoever looks at their work.
async fn work_readable(read: FileRead<'_>) -> kampus_common::Result<bool> {
    readable(read, false).await
}

/// A file given back is read by whoever it was given to, with their grade, and by whoever looks at their work.
async fn feedback_readable(read: FileRead<'_>) -> kampus_common::Result<bool> {
    readable(read, true).await
}

/// Whether somebody may read a file of a piece of work or of its grade; a visitor never may.
async fn readable(read: FileRead<'_>, feedback: bool) -> kampus_common::Result<bool> {
    let Some(reader) = Actor::reading(read.principal, read.viewing) else {
        return Ok(false);
    };
    read.services
        .service::<Assignments>()?
        .file_readable(&reader, (read.file, feedback), read.services)
        .await
}
