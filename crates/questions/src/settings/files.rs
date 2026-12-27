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

//! The files inside the texts of a question.

use kampus_access::Actor;
use kampus_module::{FileAreaDeclaration, FileOwner, FileRead, ReadFuture};

use crate::Questions;
use crate::permissions::MANAGE;

/// The area of the files inside what teachers write in a question.
pub const CONTENT_AREA: &str = "questions.content";

/// The file areas of this module.
pub const AREAS: &[FileAreaDeclaration] = &[FileAreaDeclaration {
    code: CONTENT_AREA,
    summary: "The pictures and files inside the text of a question",
    max_size: 100 * 1024 * 1024,
    allowed_types: &["*/*"],
    upload_permission: MANAGE,
    readable,
    owner: Some(FileOwner {
        table: "version_file",
        column: "file_id",
    }),
}];

/// A file is read by whoever reads the bank its question is in.
fn readable(read: FileRead<'_>) -> ReadFuture<'_> {
    Box::pin(async move {
        let Some(reader) = Actor::reading(read.principal, read.viewing) else {
            return Ok(false);
        };
        let questions = read.services.service::<Questions>()?;
        questions.file_readable(&reader, read.file).await
    })
}
