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
//! its area answers; until a module attaches it, only its uploader reads it. Modules attach and detach
//! files inside the transaction that links them to their records, and the count of the uses of the content
//! moves in that same transaction.

use kampus_access::Actor;
use kampus_common::{Error, FieldError, Result};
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

    /// Attaches a file of an area to the record of the calling module that owns it, in the transaction that
    /// links them; only the uploader's own files, when one is given.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file or one of someone else, `validation` (`files.area_mismatch`) for a
    /// file of another area, `conflict` (`files.already_attached`), or `too_large` (`files.quota_exceeded`) when it no
    /// longer fits a quota.
    pub async fn attach_in(
        &self,
        conn: &mut PgConnection,
        id: FileId,
        area: &str,
        uploader: Option<uuid::Uuid>,
    ) -> Result<File> {
        let row = sqlx::query(sql(format!(
            "select {COLUMNS} from {} f where f.id = $1 for update",
            self.table("file")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("files.file_not_found"))?;
        let found = file(&row);
        if uploader.is_some() && uploader != found.uploader {
            return Err(Error::not_found("files.file_not_found"));
        }
        if found.area != area {
            return Err(
                Error::validation("files.area_mismatch", vec![FieldError::new("file", "area")])
                    .with_param("area", area.to_owned()),
            );
        }
        if found.attached {
            return Err(Error::conflict("files.already_attached"));
        }
        sqlx::query(sql(format!(
            "update {} set attached = true where id = $1",
            self.table("file")
        )))
        .bind(id.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.count_in(conn, found.scope, found.uploader, found.size)
            .await?;
        let attached = File {
            attached: true,
            ..found
        };
        let payload = json!({ "file": attached.id, "area": attached.area });
        self.publish_in(conn, crate::events::ATTACHED, &attached, payload)
            .await?;
        Ok(attached)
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
}

impl Files {
    /// Copies an attached file as a file of its own, attached at once and counted in the quotas of a scope,
    /// sharing the content: for a module that copies what owns the file.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file, `conflict` (`files.not_attached`) for one nobody attached,
    /// `too_large` (`files.quota_exceeded`) when the copy no longer fits.
    pub async fn copy_attached_in(
        &self,
        conn: &mut PgConnection,
        id: FileId,
        scope: kampus_access::ScopeId,
    ) -> Result<File> {
        let source = self.stored_in(&mut *conn, id).await?;
        if !source.attached {
            return Err(Error::conflict("files.not_attached"));
        }
        let (copy, blob) = self.duplicate_as_in(&mut *conn, id, scope, true).await?;
        self.use_blob_in(conn, blob).await?;
        self.count_in(conn, copy.scope, copy.uploader, copy.size).await?;
        let payload = json!({ "file": copy.id, "area": copy.area });
        self.publish_in(conn, crate::events::ATTACHED, &copy, payload)
            .await?;
        Ok(copy)
    }

    /// Makes a file of its own out of another, sharing the content and attached to nothing yet: what is brought into a
    /// course attaches it as if it had been uploaded there, and it goes away if nothing does.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file.
    pub async fn duplicate_in(
        &self,
        conn: &mut PgConnection,
        id: FileId,
        scope: kampus_access::ScopeId,
    ) -> Result<File> {
        self.stored_in(&mut *conn, id).await?;
        let (copy, blob) = self.duplicate_as_in(&mut *conn, id, scope, false).await?;
        self.use_blob_in(conn, blob).await?;
        Ok(copy)
    }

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

    /// Writes the row of a file with the content of another, and tells which content it is.
    async fn duplicate_as_in(
        &self,
        conn: &mut PgConnection,
        id: FileId,
        scope: kampus_access::ScopeId,
        attached: bool,
    ) -> Result<(File, uuid::Uuid)> {
        let row = sqlx::query(sql(format!(
            "insert into {t} as f (id, blob_id, area_code, scope_id, name, media_type, size, uploader, attached)
             select $2, blob_id, area_code, $3, name, media_type, size, uploader, $4 from {t} where id = $1
             returning {COLUMNS}, f.blob_id",
            t = self.table("file")
        )))
        .bind(id.as_uuid())
        .bind(FileId::generate().as_uuid())
        .bind(scope.as_uuid())
        .bind(attached)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok((file(&row), row.get("blob_id")))
    }
}
