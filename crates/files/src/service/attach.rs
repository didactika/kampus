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

//! What a module does with the files of its records, however many: it attaches them, and copies those of what it copies,
//! inside the transaction that links them, in a number of queries that does not grow with how many there are.

use std::collections::BTreeMap;

use kampus_access::ScopeId;
use kampus_common::{Error, FieldError, Result};
use serde_json::json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::{COLUMNS, file};
use crate::{File, FileId, Files, events, sql};

/// The one file of an answer about one.
fn only<K>(files: BTreeMap<K, File>) -> Result<File> {
    files.into_values().next().ok_or_else(unknown)
}

/// The error of a file that is not there.
fn unknown() -> Error {
    Error::not_found("files.file_not_found")
}

/// Some files, each once and in the same order for everybody, so that two transactions never wait for each other.
fn sorted(ids: &[FileId]) -> Vec<Uuid> {
    let mut ids: Vec<Uuid> = ids.iter().map(FileId::as_uuid).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

impl Files {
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
        uploader: Option<Uuid>,
    ) -> Result<File> {
        only(self.attach_among_in(conn, &[id], area, uploader).await?)
    }

    /// As [`Files::attach_in`], for several files at once: all of them, or none.
    ///
    /// # Errors
    ///
    /// As [`Files::attach_in`], for any of them.
    pub async fn attach_among_in(
        &self,
        conn: &mut PgConnection,
        ids: &[FileId],
        area: &str,
        uploader: Option<Uuid>,
    ) -> Result<BTreeMap<FileId, File>> {
        let ids = sorted(ids);
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} f where f.id = any($1) order by f.id for update",
            self.table("file")
        )))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut found: Vec<File> = rows.iter().map(file).collect();
        let theirs = |f: &File| uploader.is_none() || uploader == f.uploader;
        if found.len() < ids.len() || !found.iter().all(theirs) {
            return Err(unknown());
        }
        if found.iter().any(|f| f.area != area) {
            return Err(
                Error::validation("files.area_mismatch", vec![FieldError::new("file", "area")])
                    .with_param("area", area.to_owned()),
            );
        }
        if found.iter().any(|f| f.attached) {
            return Err(Error::conflict("files.already_attached"));
        }
        sqlx::query(sql(format!(
            "update {} set attached = true where id = any($1)",
            self.table("file")
        )))
        .bind(&ids)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        for file in &mut found {
            file.attached = true;
        }
        self.tell_attached_in(conn, &found).await?;
        Ok(found.into_iter().map(|f| (f.id, f)).collect())
    }

    /// Copies an attached file as a file of its own, attached at once and counted in the quotas of a scope,
    /// sharing the content: for a module that copies what owns the file.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file or one nobody attached, `too_large` (`files.quota_exceeded`) when the copy no
    /// longer fits.
    pub async fn copy_attached_in(
        &self,
        conn: &mut PgConnection,
        id: FileId,
        scope: ScopeId,
    ) -> Result<File> {
        only(self.copy_attached_among_in(conn, &[id], scope).await?)
    }

    /// As [`Files::copy_attached_in`], for several files at once: the copy of each, by the file it was made from.
    ///
    /// # Errors
    ///
    /// As [`Files::copy_attached_in`], for any of them.
    pub async fn copy_attached_among_in(
        &self,
        conn: &mut PgConnection,
        ids: &[FileId],
        scope: ScopeId,
    ) -> Result<BTreeMap<FileId, File>> {
        let copies = self.duplicate_among_in(&mut *conn, ids, scope, true).await?;
        let made: Vec<File> = copies.values().cloned().collect();
        self.tell_attached_in(conn, &made).await?;
        Ok(copies)
    }

    /// Makes a file of its own out of another, sharing the content and attached to nothing yet: what is brought into a
    /// course attaches it as if it had been uploaded there, and it goes away if nothing does.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file.
    pub async fn duplicate_in(&self, conn: &mut PgConnection, id: FileId, scope: ScopeId) -> Result<File> {
        only(self.duplicate_among_in(conn, &[id], scope, false).await?)
    }

    /// Writes the rows of files with the content of others, by the file each was made from, and counts the uses of that
    /// content. Those attached at once are made only out of attached ones.
    async fn duplicate_among_in(
        &self,
        conn: &mut PgConnection,
        ids: &[FileId],
        scope: ScopeId,
        attached: bool,
    ) -> Result<BTreeMap<FileId, File>> {
        let sources = sorted(ids);
        if sources.is_empty() {
            return Ok(BTreeMap::new());
        }
        let copies: Vec<Uuid> = sources.iter().map(|_| FileId::generate().as_uuid()).collect();
        let rows = sqlx::query(sql(format!(
            "insert into {t} as f (id, blob_id, area_code, scope_id, name, media_type, size, uploader, attached)
             select n.copy, s.blob_id, s.area_code, $3, s.name, s.media_type, s.size, s.uploader, $4
             from unnest($1::uuid[], $2::uuid[]) as n (source, copy) join {t} s on s.id = n.source
             where s.attached or not $4
             returning {COLUMNS}, f.blob_id",
            t = self.table("file")
        )))
        .bind(&sources)
        .bind(&copies)
        .bind(scope.as_uuid())
        .bind(attached)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if rows.len() < sources.len() {
            return Err(unknown());
        }
        let blobs: Vec<Uuid> = rows.iter().map(|row| row.get("blob_id")).collect();
        self.use_blobs_in(conn, &blobs).await?;
        let sources: BTreeMap<Uuid, Uuid> = copies.into_iter().zip(sources).collect();
        Ok(rows
            .iter()
            .map(file)
            .filter_map(|copy| Some((FileId::from_uuid(*sources.get(&copy.id.as_uuid())?), copy)))
            .collect())
    }

    /// Counts files that were just attached in the quotas they count in, and publishes it.
    async fn tell_attached_in(&self, conn: &mut PgConnection, files: &[File]) -> Result<()> {
        let mut sizes: BTreeMap<(ScopeId, Option<Uuid>), i64> = BTreeMap::new();
        for file in files {
            *sizes.entry((file.scope, file.uploader)).or_default() += file.size;
        }
        for ((scope, uploader), size) in sizes {
            self.count_in(&mut *conn, scope, uploader, size).await?;
        }
        let told = files
            .iter()
            .map(|file| (file, json!({ "file": file.id, "area": file.area })));
        self.publish_among_in(conn, events::ATTACHED, told).await
    }
}
