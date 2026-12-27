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

//! A folder in one file.

use std::collections::HashMap;

use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::{Error, Result};
use kampus_files::archive::{self, Download, Inside};
use kampus_module::ServiceContext;

use super::path::{name_of, within};
use super::{Folders, NAME};
use crate::Archive;

impl Folders {
    /// A folder whole in one file, for whoever may open it.
    ///
    /// # Errors
    ///
    /// Those of opening the folder, and `conflict` when it is not offered: `activity_folder.archive_off`, or
    /// `activity_folder.archive_too_large`.
    pub async fn archive(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Download> {
        let module = self.activities.opened(actor, id, NAME, services).await?.module;
        let folder = self.found(actor, &module).await?;
        match folder.archive {
            Archive::Offered => {}
            Archive::Off => return Err(Error::conflict("activity_folder.archive_off")),
            Archive::TooLarge => return Err(Error::conflict("activity_folder.archive_too_large")),
        }
        let name = name_of(&module.title);
        let ids: Vec<_> = folder.entries.iter().filter_map(|e| e.file).collect();
        let mut contents: HashMap<_, _> = self
            .files
            .contents_among(&ids)
            .await?
            .into_iter()
            .map(|c| (c.file.id, c))
            .collect();
        let entries = folder
            .entries
            .into_iter()
            .filter_map(|entry| {
                let inside = match entry.file {
                    Some(file) => Inside::File(Box::new(contents.remove(&file)?)),
                    None => Inside::Folder,
                };
                Some(archive::Entry {
                    path: within(&name, &entry.path),
                    at: entry.created_at,
                    inside,
                })
            })
            .collect();
        Ok(self.files.archive(&name, entries))
    }
}
