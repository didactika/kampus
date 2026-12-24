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

//! The files of a piece of work and those given back with a grade: which there are, their changes, and who reads each.

use std::collections::HashMap;

use kampus_access::{Actor, PrincipalId};
use kampus_activities::ModuleId;
use kampus_common::{ErrorKind, Result};
use kampus_files::{File, FileId};
use kampus_module::ServiceContext;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::review::is_over;
use super::{person, sql};
use crate::module::NAME;
use crate::permissions::SUBMISSIONS_VIEW;
use crate::settings::files::{FEEDBACK, WORK};
use crate::{Assignments, HandedInFile, State};

/// Where files are kept.
#[derive(Debug, Clone, Copy)]
pub(super) struct Drawer {
    /// The table, with a row for each file.
    table: &'static str,
    /// The column with what they are of.
    of: &'static str,
    /// The area they are sent to.
    area: &'static str,
}

/// The files of a piece of work.
pub(super) const OF_WORK: Drawer = Drawer {
    table: "submission_file",
    of: "submission_id",
    area: WORK,
};

/// The files given back with a grade.
pub(super) const OF_GRADE: Drawer = Drawer {
    table: "feedback_file",
    of: "grade_id",
    area: FEEDBACK,
};

impl Assignments {
    /// The files of something, in their order.
    pub(super) async fn files_in(
        &self,
        conn: &mut PgConnection,
        drawer: Drawer,
        of: Uuid,
    ) -> Result<Vec<HandedInFile>> {
        let ids: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select file_id from {} where {} = $1 order by position, id",
            self.table(drawer.table),
            drawer.of
        )))
        .bind(of)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut files: HashMap<Uuid, File> = self
            .files
            .stored_among_in(conn, &ids)
            .await?
            .into_iter()
            .map(|file| (file.id.as_uuid(), file))
            .collect();
        Ok(ids
            .iter()
            .filter_map(|id| files.remove(id))
            .map(|file| HandedInFile {
                id: file.id,
                name: file.name,
                media_type: file.media_type,
                size: file.size,
            })
            .collect())
    }

    /// Leaves something with some files and no other, in the order given: those it had stay, those somebody just sent are
    /// attached, and the others are deleted. Answers those attached.
    pub(super) async fn keep_files_in(
        &self,
        conn: &mut PgConnection,
        (drawer, of): (Drawer, Uuid),
        files: &[FileId],
        sender: PrincipalId,
    ) -> Result<Vec<File>> {
        let table = self.table(drawer.table);
        let there: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select file_id from {table} where {} = $1",
            drawer.of
        )))
        .bind(of)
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
        let new: Vec<FileId> = files
            .iter()
            .filter(|id| !there.contains(id))
            .map(|id| FileId::from_uuid(*id))
            .collect();
        let attached = self
            .files
            .attach_among_in(&mut *conn, &new, drawer.area, Some(sender.as_uuid()))
            .await?;
        let ids: Vec<Uuid> = files.iter().map(|_| Uuid::now_v7()).collect();
        sqlx::query(sql(format!(
            "insert into {table} (id, {of}, file_id, position)
             select w.id, $1, w.file, w.place from unnest($2::uuid[], $3::uuid[]) with ordinality as w (id, file, place)
             on conflict (file_id) do update set position = excluded.position",
            of = drawer.of
        )))
        .bind(of)
        .bind(&ids)
        .bind(&files)
        .execute(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(attached.into_values().collect())
    }

    /// Whether somebody may read a file of a piece of work or, with `feedback`, one given back with its grade: its
    /// author, who reads the second with their grade, and whoever looks at the work of others, except a draft its author
    /// may still change. Nobody else does, whatever they know of it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn file_readable(
        &self,
        reader: &Actor,
        (file, feedback): (Uuid, bool),
        services: &ServiceContext,
    ) -> Result<bool> {
        let of = if feedback {
            format!(
                "{} f join {} g on g.id = f.grade_id join {} s on s.id = g.submission_id",
                self.table("feedback_file"),
                self.table("grade"),
                self.table("submission")
            )
        } else {
            format!(
                "{} f join {} s on s.id = f.submission_id",
                self.table("submission_file"),
                self.table("submission")
            )
        };
        let row = sqlx::query(sql(format!(
            "select s.course_module_id, s.account_id from {of} where f.file_id = $1 and s.account_id is not null"
        )))
        .bind(file)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let Some(row) = row else {
            return Ok(false);
        };
        let module = ModuleId::from_uuid(row.get("course_module_id"));
        let account = PrincipalId::from_uuid(row.get("account_id"));
        let opened = match self.activities.opened(reader, module, NAME, services).await {
            Ok(opened) => opened,
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied) => {
                return Ok(false);
            }
            Err(error) => return Err(error),
        };
        if person(reader) == Some(account) {
            return Ok(!feedback || self.sees_grade(reader, &opened, account).await?);
        }
        if !self.looks_at(reader, SUBMISSIONS_VIEW, &opened, account).await? {
            return Ok(false);
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let Some(kept) = self.kept_in(&mut conn, module, account).await? else {
            return Ok(false);
        };
        drop(conn);
        if feedback || kept.state != State::Draft {
            return Ok(true);
        }
        let values = self.activities.effective_values(module, account).await?;
        Ok(is_over(&opened, &values, &kept))
    }
}
