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

//! The files of the messages: which there are, their changes, and who reads each.

use std::collections::HashMap;

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, ErrorKind, FieldError, Result};
use kampus_files::{File, FileId};
use kampus_module::ServiceContext;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::here::Here;
use super::{ids_of, no_message, sql};
use crate::settings::files::FILES;
use crate::{Forums, MessageFile};

/// The bytes of a megabyte.
const MEGABYTE: i64 = 1024 * 1024;

impl Forums {
    /// The files of some messages, in their order.
    pub(super) async fn files_among_in(
        &self,
        conn: &mut PgConnection,
        messages: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<MessageFile>>> {
        let rows = sqlx::query(sql(format!(
            "select message_id, file_id from {} where message_id = any($1) order by position, id",
            self.table("message_file")
        )))
        .bind(messages)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut told: HashMap<Uuid, Vec<MessageFile>> = HashMap::new();
        if rows.is_empty() {
            return Ok(told);
        }
        let ids: Vec<Uuid> = rows.iter().map(|row| row.get("file_id")).collect();
        let mut files: HashMap<Uuid, File> = self
            .files
            .stored_among_in(conn, &ids)
            .await?
            .into_iter()
            .map(|file| (file.id.as_uuid(), file))
            .collect();
        for row in &rows {
            if let Some(file) = files.remove(&row.get("file_id")) {
                told.entry(row.get("message_id")).or_default().push(MessageFile {
                    id: file.id,
                    name: file.name,
                    media_type: file.media_type,
                    size: file.size,
                });
            }
        }
        Ok(told)
    }

    /// Leaves a message with some files and no other, in the order given: those it had stay, those somebody just sent are
    /// attached, and the others are deleted.
    pub(super) async fn keep_files_in(
        &self,
        conn: &mut PgConnection,
        (message, here): (Uuid, &Here),
        files: &[FileId],
        sender: PrincipalId,
    ) -> Result<()> {
        let table = self.table("message_file");
        let there: Vec<Uuid> =
            sqlx::query_scalar(sql(format!("select file_id from {table} where message_id = $1")))
                .bind(message)
                .fetch_all(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
        let files: Vec<Uuid> = files.iter().map(FileId::as_uuid).collect();
        for gone in there.iter().filter(|id| !files.contains(id)) {
            sqlx::query(sql(format!("delete from {table} where file_id = $1")))
                .bind(gone)
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
            self.files.detach_in(conn, FileId::from_uuid(*gone)).await?;
        }
        if files.is_empty() {
            return Ok(());
        }
        let new: Vec<FileId> = files
            .iter()
            .filter(|id| !there.contains(id))
            .map(|id| FileId::from_uuid(*id))
            .collect();
        let attached = self
            .files
            .attach_among_in(&mut *conn, &new, FILES, Some(sender.as_uuid()))
            .await?;
        let most = here.rules.max_file_mb;
        if attached.values().any(|file| file.size > most * MEGABYTE) {
            return Err(Error::validation(
                "activity_forum.file_too_large",
                vec![FieldError::new("files", "max_size")],
            )
            .with_param("max", most.to_string()));
        }
        self.place_files_in(conn, message, &files).await
    }

    /// Keeps files that are already attached as those of a message, in the order given.
    async fn place_files_in(&self, conn: &mut PgConnection, message: Uuid, files: &[Uuid]) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {} (id, message_id, file_id, position)
             select w.id, $1, w.file, w.place from unnest($2::uuid[], $3::uuid[]) with ordinality as w (file, id, place)
             on conflict (file_id) do update set position = excluded.position",
            self.table("message_file")
        )))
        .bind(message)
        .bind(files)
        .bind(ids_of(files))
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Gives a message a copy of the files of another.
    pub(super) async fn copy_files_in(
        &self,
        conn: &mut PgConnection,
        (of, to): (Uuid, Uuid),
        scope: ScopeId,
    ) -> Result<()> {
        let mut there = self.files_among_in(&mut *conn, &[of]).await?;
        let files: Vec<FileId> = there
            .remove(&of)
            .unwrap_or_default()
            .iter()
            .map(|file| file.id)
            .collect();
        if files.is_empty() {
            return Ok(());
        }
        let copies = self
            .files
            .copy_attached_among_in(&mut *conn, &files, scope)
            .await?;
        let copies: Vec<Uuid> = files
            .iter()
            .filter_map(|file| copies.get(file))
            .map(|file| file.id.as_uuid())
            .collect();
        self.place_files_in(conn, to, &copies).await
    }

    /// Whether somebody may read a file: whoever reads the message it is of.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn file_readable(&self, reader: &Actor, file: Uuid, services: &ServiceContext) -> Result<bool> {
        let message: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "select message_id from {} where file_id = $1",
            self.table("message_file")
        )))
        .bind(file)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let Some(message) = message else {
            return Ok(false);
        };
        match self.readable(reader, message, services).await {
            Ok(_) => Ok(true),
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied) => {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }

    /// The forum and the discussion of a message somebody reads.
    ///
    /// # Errors
    ///
    /// Those of opening the forum, and `not_found` (`activity_forum.message_not_found`) for one they do not read.
    pub(super) async fn readable(
        &self,
        actor: &Actor,
        message: Uuid,
        services: &ServiceContext,
    ) -> Result<(Here, super::list::Kept)> {
        let row = sqlx::query(sql(format!(
            "select m.discussion_id, m.number, m.account_id, m.private, m.to_account_id, d.course_module_id
             from {} m join {} d on d.id = m.discussion_id where m.id = $1",
            self.table("message"),
            self.table("discussion")
        )))
        .bind(message)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(no_message)?;
        let module = kampus_activities::ModuleId::from_uuid(row.get("course_module_id"));
        let here = self.here(actor, module, services).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let of = self
            .discussion_in(&mut conn, &here, row.get("discussion_id"))
            .await?;
        let me = here.my_id();
        let whose = |column: &str| me.is_some() && row.get::<Option<Uuid>, _>(column) == me;
        let starts = row.get::<i32, _>("number") == 1 && !of.placed.main;
        let private: bool = row.get("private");
        let reads = whose("account_id")
            || if private {
                here.reads_private || whose("to_account_id")
            } else {
                starts || !of.waits
            };
        if reads { Ok((here, of)) } else { Err(no_message()) }
    }
}
