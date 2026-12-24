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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Where the files of plugins are kept: one area for all of them, each file linked to its plugin and its scope.

use kampus_module::{FileAreaDeclaration, FileOwner, FileRead, ReadFuture};

use crate::permissions::MANAGE;

/// The area.
pub const AREA: &str = "plugins.files";

/// The areas of this module.
pub const AREAS: &[FileAreaDeclaration] = &[FileAreaDeclaration {
    code: AREA,
    summary: "Files kept by plugins",
    max_size: 1024 * 1024,
    allowed_types: &[
        "image/png",
        "image/jpeg",
        "image/gif",
        "image/webp",
        "application/pdf",
        "application/json",
        "text/plain",
        "text/csv",
        "application/octet-stream",
    ],
    upload_permission: MANAGE,
    readable,
    owner: Some(FileOwner {
        table: "file",
        column: "file_id",
    }),
}];

/// Nobody reads the file of a plugin by its address: the plugin says who may, when it shows it.
fn readable(_: FileRead<'_>) -> ReadFuture<'_> {
    Box::pin(async { Ok(false) })
}
