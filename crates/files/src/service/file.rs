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
// @package   kampus-files
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Files and their owners: a file is readable exactly when its owner is, which the module that declares
//! its area answers; until a module attaches it, only its uploader reads it. Modules detach files inside the
//! transaction that unlinks them from their records, and the count of the uses of the content moves in that same
//! transaction.

use kampus_access::Actor;
use kampus_common::{Error, ErrorKind, Result};
use kampus_module::{FileRead, ServiceContext};
use serde_json::json;
use sqlx::{PgConnection, Row};

use super::{COLUMNS, file, principal};
use crate::{File, FileId, Files, sql};

impl Files {
    /// A file as stored, whoever asks.
    pub(crate) async fn stored(&self, id: FileId) -> Result<File> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.stored_in(&mut conn, id).await
    }

    /// Some files as stored, by identifier, whoever asks; one that does not exist is left out. For a module that already
    /// decided who may have them.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn files_among(&self, ids: &[FileId]) -> Result<Vec<File>> {
        let ids: Vec<uuid::Uuid> = ids.iter().map(FileId::as_uuid).collect();
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.stored_among_in(&mut conn, &ids).await
    }

    /// A file as stored, whoever asks, read on a connection the caller holds.
    async fn stored_in(&self, conn: &mut PgConnection, id: FileId) -> Result<File> {
        let row = sqlx::query(sql(format!(
            "select {COLUMNS} from {} f where f.id = $1",
            self.table("file")
        )))
        .bind(id.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("files.file_not_found"))?;
        Ok(file(&row))
    }

    /// Whether an actor may read a file: its uploader until it is attached, and then whoever the
    /// module of its area says may read its owner.
    ///
    /// # Errors
    ///
    /// Those of the module that answers.
    pub async fn readable(&self, actor: &Actor, file: &File, services: &ServiceContext) -> Result<bool> {
        let area = self.area_declaration(&file.area);
        if !file.attached {
            let uploaded = principal(actor).is_some_and(|p| Some(p) == file.uploader);
            let Some(area) = area.filter(|_| uploaded) else {
                return Ok(false);
            };
            let held = self
                .access
                .check(actor, area.upload_permission, file.scope)
                .await?;
            return Ok(held.allowed);
        }
        match area {
            Some(area) => {
                (area.readable)(FileRead {
                    file: file.id.as_uuid(),
                    principal: principal(actor),
                    viewing: match actor {
                        Actor::ViewAs(_, view) => Some(view.as_uuid()),
                        Actor::Principal(_) | Actor::Visitor(_) => None,
                    },
                    services,
                })
                .await
            }
            None => Ok(false),
        }
    }

    /// A file the actor may read.
    ///
    /// # Errors
    ///
    /// `not_found` (`files.file_not_found`) for an unknown file or one the actor may not read, which
    /// answer the same.
    pub async fn file(&self, actor: &Actor, id: FileId, services: &ServiceContext) -> Result<File> {
        let found = self.stored(id).await?;
        if self.readable(actor, &found, services).await? {
            Ok(found)
        } else {
            Err(Error::not_found("files.file_not_found"))
        }
    }

    /// Detaches a file from its owner, which deletes it, in the transaction that unlinks them; content no
    /// file uses any more goes to the trash.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file.
    pub async fn detach_in(&self, conn: &mut PgConnection, id: FileId) -> Result<()> {
        let row = sqlx::query(sql(format!(
            "delete from {} f where f.id = $1 returning {COLUMNS}, f.blob_id",
            self.table("file")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("files.file_not_found"))?;
        let removed = file(&row);
        if removed.attached {
            self.count_in(conn, removed.scope, removed.uploader, -removed.size)
                .await?;
        }
        let blob: uuid::Uuid = row.get("blob_id");
        self.release_blob_in(conn, blob).await?;
        let payload = json!({ "file": removed.id, "area": removed.area });
        self.publish_in(conn, crate::events::DETACHED, &removed, payload)
            .await
    }

    /// As [`Files::detach_in`], for several files whose rows go in the same transaction; one that is gone already is
    /// left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails, and then the rows that name them must stay too.
    pub async fn detach_among_in(
        &self,
        conn: &mut PgConnection,
        ids: impl IntoIterator<Item = FileId>,
    ) -> Result<()> {
        for id in ids {
            match self.detach_in(&mut *conn, id).await {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }
}

impl Files {
    /// The files with some identifiers, whoever asks, for a module that takes out what it keeps with them; one that is
    /// gone is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn stored_among_in(&self, conn: &mut PgConnection, ids: &[uuid::Uuid]) -> Result<Vec<File>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} f where f.id = any($1) order by f.id",
            self.table("file")
        )))
        .bind(ids)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(file).collect())
    }

    /// Gives a file another name, for the module that keeps it: it is saved with the new one from then on.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file.
    pub async fn rename_in(&self, conn: &mut PgConnection, id: FileId, name: &str) -> Result<()> {
        let renamed = sqlx::query(sql(format!(
            "update {} set name = $2 where id = $1",
            self.table("file")
        )))
        .bind(id.as_uuid())
        .bind(name)
        .execute(conn)
        .await
        .map_err(kampus_db::classify)?;
        if renamed.rows_affected() == 0 {
            return Err(Error::not_found("files.file_not_found"));
        }
        Ok(())
    }
}
