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

//! What a folder does when its course module is copied, taken out or brought in: its files and folders go with it, the
//! files as files of their own.

use kampus_activities::ModuleId;
use kampus_activity::{ActivityFuture, Identities, ModuleCopy, ModuleExport, ModuleImport};
use kampus_common::Result;
use kampus_files::FileId;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::path::checked;
use super::{Folders, MAX_ENTRIES, sql};
use crate::EntryId;
use crate::settings::files::AREA;

/// An entry taken out of a folder.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Exported {
    /// Where it was.
    path: String,
    /// Its file; none for a folder.
    file: Option<Uuid>,
}

impl Folders {
    /// What is inside a folder, on the connection of a change.
    async fn inside_in(&self, conn: &mut PgConnection, id: Uuid) -> Result<Vec<Exported>> {
        let rows = sqlx::query(sql(format!(
            "select path, file_id from {} where course_module_id = $1 order by path collate \"C\"",
            self.table()
        )))
        .bind(id)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| Exported {
                path: r.get("path"),
                file: r.get("file_id"),
            })
            .collect())
    }

    /// Writes what is inside a folder that had nothing.
    async fn fill_in(&self, conn: &mut PgConnection, id: Uuid, inside: &[Exported]) -> Result<()> {
        let ids: Vec<Uuid> = inside.iter().map(|_| EntryId::generate().as_uuid()).collect();
        let paths: Vec<&str> = inside.iter().map(|e| e.path.as_str()).collect();
        let files: Vec<Option<Uuid>> = inside.iter().map(|e| e.file).collect();
        sqlx::query(sql(format!(
            "insert into {} (id, course_module_id, path, file_id)
             select n.id, $1, n.path, n.file from unnest($2::uuid[], $3::text[], $4::uuid[]) n(id, path, file)",
            self.table()
        )))
        .bind(id)
        .bind(&ids)
        .bind(&paths)
        .bind(&files)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}

/// A copy has the same files and folders, each file of its own.
pub(crate) fn copied(ModuleCopy { source, copy, .. }: ModuleCopy<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let folders = copy.services.service::<Folders>()?;
        let scope = folders
            .activities
            .scope_of_in(&mut *copy.conn, ModuleId::from_uuid(copy.module))
            .await?;
        let mut inside = folders.inside_in(&mut *copy.conn, source).await?;
        for entry in &mut inside {
            if let Some(file) = &mut entry.file {
                let copied = folders
                    .files
                    .copy_attached_in(&mut *copy.conn, FileId::from_uuid(*file), scope)
                    .await?;
                *file = copied.id.as_uuid();
            }
        }
        folders.fill_in(copy.conn, copy.module, &inside).await
    })
}

/// What is inside is taken out by path, and its files go with it.
pub(crate) fn export(ask: ModuleExport<'_>) -> ActivityFuture<'_, Value> {
    Box::pin(async move {
        let folders = ask.services.service::<Folders>()?;
        let inside = folders.inside_in(ask.conn, ask.module).await?;
        ask.files.extend(inside.iter().filter_map(|e| e.file));
        serde_json::to_value(inside)
            .map_err(|e| kampus_common::Error::internal("activity_folder.export").with_source(e))
    })
}

/// What was inside is brought in: a file that did not come is left out, as is what no folder may have.
pub(crate) fn import(
    ModuleImport {
        into,
        data,
        identities,
        ..
    }: ModuleImport<'_>,
) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let folders = into.services.service::<Folders>()?;
        let brought = Vec::<Exported>::deserialize(data).unwrap_or_default();
        let most = usize::try_from(MAX_ENTRIES).unwrap_or(usize::MAX);
        let mut inside = Vec::with_capacity(brought.len());
        for entry in brought
            .into_iter()
            .filter(|e| checked(&e.path).is_ok())
            .take(most)
        {
            let file = match entry.file {
                Some(exported) => {
                    let Some(file) = identities.get(Identities::FILE, exported) else {
                        continue;
                    };
                    folders
                        .files
                        .attach_in(&mut *into.conn, FileId::from_uuid(file), AREA, None)
                        .await?;
                    Some(file)
                }
                None => None,
            };
            inside.push(Exported {
                path: entry.path,
                file,
            });
        }
        folders.fill_in(into.conn, into.module, &inside).await
    })
}
