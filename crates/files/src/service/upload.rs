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

//! Uploads: the one pipeline every file goes through. An upload is opened for an area and a scope with the
//! permission the area asks for, its content is checked against the size and the types the area accepts
//! (read from the content, not from what the sender says) and stored once by its hash, and completing it
//! makes the file, which waits for a module to attach it to its owner. The type is kept with the file, since the
//! same content may be a type for one sender and another for the next.

use bytes::Bytes;
use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, ErrorKind, FieldError, Result, Timestamp};
use kampus_storage::StorageKey;
use serde_json::{Value, json};
use sqlx::Row;
use sqlx::postgres::PgRow;

use super::{COLUMNS, file, principal};
use crate::support::sniff;
use crate::{File, FileId, Files, Upload, UploadId, sql};

/// The longest file name, in characters.
const MAX_NAME: usize = 255;

/// The columns of an upload.
const UPLOAD_COLUMNS: &str =
    "id, area_code, scope_id, uploader, name, declared_type, max_size, blob_id, file_id, expires_at,
     media_type, received_bytes, total_bytes";

/// An upload from its row.
fn upload(row: &PgRow) -> Upload {
    Upload {
        id: UploadId::from_uuid(row.get("id")),
        area: row.get("area_code"),
        scope: ScopeId::from_uuid(row.get("scope_id")),
        name: row.get("name"),
        max_size: row.get("max_size"),
        received: row.get::<Option<uuid::Uuid>, _>("blob_id").is_some(),
        received_bytes: row.get("received_bytes"),
        file: row.get::<Option<uuid::Uuid>, _>("file_id").map(FileId::from_uuid),
        expires_at: Timestamp::from_offset_date_time(row.get("expires_at")),
    }
}

/// Whether a name can be a file name: not empty, not too long, on one line and without a path.
fn file_name(name: &str) -> Option<&str> {
    let name = name.trim();
    let fits = !name.is_empty()
        && name.chars().count() <= MAX_NAME
        && !name.chars().any(|c| c.is_control() || c == '/' || c == '\\');
    fits.then_some(name)
}

/// The error of content above the size its upload takes.
pub(crate) fn too_large(max_size: i64) -> Error {
    Error::new(ErrorKind::TooLarge, "files.too_large").with_param("max_size", max_size.to_string())
}

/// The error of content of a type its area does not take.
pub(crate) fn not_taken(media_type: &str) -> Error {
    Error::new(ErrorKind::UnsupportedType, "files.type_not_allowed").with_param("media_type", media_type)
}

impl Files {
    /// Opens an upload of one file into an area, for a scope; needs the permission the area asks for there.
    ///
    /// # Errors
    ///
    /// `not_found` (`files.area_unknown`) for an area no module declares, `permission_denied` without the
    /// permission or for a visitor, `validation` (`files.upload_invalid`) for a name that is not one or no
    /// size, `too_large` for a size above what the area accepts (`files.too_large`) or what a quota has left
    /// (`files.quota_exceeded`), and `conflict` (`files.too_many_pending`) when the person has too much sent
    /// that nothing uses yet.
    pub async fn open_upload(
        &self,
        actor: &Actor,
        (area, scope): (&str, ScopeId),
        name: &str,
        size: i64,
        declared_type: Option<&str>,
    ) -> Result<Upload> {
        let row = sqlx::query(sql(format!(
            "select max_size, upload_permission from {} where code = $1 and retired_at is null",
            self.table("area")
        )))
        .bind(area)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("files.area_unknown").with_param("area", area.to_owned()))?;
        let permission: String = row.get("upload_permission");
        self.access.require(actor, &permission, scope).await?;
        let uploader = principal(actor).ok_or_else(|| Error::permission_denied("files.visitor"))?;
        let max_size: i64 = row.get("max_size");
        let mut problems = Vec::new();
        let name = file_name(name);
        if name.is_none() {
            problems.push(FieldError::new("name", "file_name"));
        }
        if size <= 0 {
            problems.push(FieldError::new("size", "min"));
        }
        let Some(name) = name.filter(|_| problems.is_empty()) else {
            return Err(Error::validation("files.upload_invalid", problems)
                .with_param("max_size", max_size.to_string()));
        };
        if size > max_size {
            return Err(too_large(max_size));
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.require_room(&mut conn, scope, Some(uploader), size).await?;
        drop(conn);
        let mut tx = self.db.begin().await?;
        self.require_pending_room(&mut tx, (uploader, scope), size, max_size)
            .await?;
        let row = sqlx::query(sql(format!(
            "insert into {} (id, area_code, scope_id, uploader, name, declared_type, max_size, expires_at)
             values ($1, $2, $3, $4, $5, $6, $7, now() + interval '1 hour') returning {UPLOAD_COLUMNS}",
            self.table("upload")
        )))
        .bind(UploadId::generate().as_uuid())
        .bind(area)
        .bind(scope.as_uuid())
        .bind(uploader)
        .bind(name)
        .bind(declared_type)
        .bind(size)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(upload(&row))
    }

    /// An upload of the actor's, with how much of its content arrived.
    ///
    /// # Errors
    ///
    /// `not_found` for an upload that is not the actor's, `permission_denied` for one who no longer holds the
    /// permission it was opened with.
    pub async fn upload(&self, actor: &Actor, id: UploadId) -> Result<Upload> {
        self.any_upload(actor, id).await.map(|row| upload(&row))
    }

    /// An upload of the actor's, whatever became of it, while the actor holds the permission it was opened with.
    async fn any_upload(&self, actor: &Actor, id: UploadId) -> Result<PgRow> {
        let row = sqlx::query(sql(format!(
            "select {UPLOAD_COLUMNS}, expires_at < now() as expired,
                 (select upload_permission from {} where code = area_code) as upload_permission
             from {} where id = $1",
            self.table("area"),
            self.table("upload")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .filter(|r| principal(actor) == Some(r.get("uploader")))
        .ok_or_else(|| Error::not_found("files.upload_not_found"))?;
        let permission: String = row.get("upload_permission");
        self.access
            .require(actor, &permission, ScopeId::from_uuid(row.get("scope_id")))
            .await?;
        Ok(row)
    }

    /// An upload of the actor's that still accepts work.
    pub(super) async fn own_upload(&self, actor: &Actor, id: UploadId) -> Result<PgRow> {
        let row = self.any_upload(actor, id).await?;
        if row.get::<Option<uuid::Uuid>, _>("file_id").is_some() {
            return Err(Error::conflict("files.upload_completed"));
        }
        if row.get("expired") {
            return Err(Error::conflict("files.upload_expired"));
        }
        Ok(row)
    }

    /// Receives the whole content of an upload: checked against its size and the types of its area, read from
    /// the content, and stored once by its hash.
    ///
    /// # Errors
    ///
    /// `not_found` for an upload that is not the actor's, `conflict` (`files.upload_expired`,
    /// `files.upload_completed`, `files.too_many_pending`), `too_large` (`files.too_large`),
    /// `unsupported_type` (`files.type_not_allowed`), and `unavailable` when storage fails.
    pub async fn send_upload(&self, actor: &Actor, id: UploadId, content: Bytes) -> Result<Upload> {
        let row = self.own_upload(actor, id).await?;
        let max_size: i64 = row.get("max_size");
        let size = i64::try_from(content.len()).unwrap_or(i64::MAX);
        if size > max_size {
            return Err(too_large(max_size));
        }
        let declared: Option<String> = row.get("declared_type");
        let media_type = sniff::media_type(&content, declared.as_deref());
        let allowed: Value = sqlx::query_scalar(sql(format!(
            "select allowed_types from {} where code = $1",
            self.table("area")
        )))
        .bind(row.get::<String, _>("area_code"))
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let allowed: Vec<String> = serde_json::from_value(allowed).unwrap_or_default();
        if !sniff::allowed(&allowed, &media_type) {
            return Err(not_taken(&media_type));
        }
        let status = self.scan(&content).await?;
        self.count_pending(id, row.get("uploader"), size).await?;
        let blob = match self.store(content, &media_type, status).await {
            Ok(blob) => blob,
            Err(error) => {
                self.uncount_pending(id, size).await?;
                return Err(error);
            }
        };
        let row = sqlx::query(sql(format!(
            "update {} set blob_id = $2, media_type = $3, received_bytes = $4, total_bytes = $4 where id = $1
             returning {UPLOAD_COLUMNS}",
            self.table("upload")
        )))
        .bind(id.as_uuid())
        .bind(blob)
        .bind(&media_type)
        .bind(size)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(upload(&row))
    }

    /// The scan status of content: scanned by the scanner when one is configured, every time, since its
    /// signatures change; `unscanned` without one.
    pub(super) async fn scan(&self, content: &Bytes) -> Result<&'static str> {
        let Some(scanner) = &self.scanner else {
            return Ok("unscanned");
        };
        match scanner.scan(content.clone()).await? {
            kampus_scan::Verdict::Clean => Ok("clean"),
            kampus_scan::Verdict::Infected(name) => Err(Error::validation(
                "files.infected",
                vec![FieldError::new("content", "infected")],
            )
            .with_param("signature", name)),
        }
    }

    /// The blob of some content: the one stored with its hash, whose scan status a fresh scan updates, or a
    /// new one in storage, which waits in the trash until a file uses it.
    pub(super) async fn store(&self, content: Bytes, media_type: &str, status: &str) -> Result<uuid::Uuid> {
        let hash = kampus_storage::sha256(&content);
        let key = StorageKey::for_hash(&hash);
        if let Some((blob, used)) = self.known(&hash, status).await? {
            // Content no file uses may have left the store in a purge that did not finish.
            if !used && self.storage()?.head(&key).await?.is_none() {
                self.storage()?.put(&key, content, hash).await?;
            }
            return Ok(blob);
        }
        let size = i64::try_from(content.len()).unwrap_or(i64::MAX);
        self.storage()?.put(&key, content, hash).await?;
        let mut tx = self.db.begin().await?;
        let blob: uuid::Uuid = sqlx::query_scalar(sql(format!(
            "insert into {t} (id, hash, size, media_type, storage_key, scan_status) values ($1, $2, $3, $4, $5, $6)
             on conflict (hash) do update set hash = excluded.hash returning id",
            t = self.table("blob")
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(hash.as_slice())
        .bind(size)
        .bind(media_type)
        .bind(key.as_str())
        .bind(status)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (blob_id) select $1 where not exists (select 1 from {} where id = $1 and ref_count > 0)
             on conflict do nothing",
            self.table("trash"),
            self.table("blob")
        )))
        .bind(blob)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(blob)
    }

    /// The blob already stored with a hash and whether any file uses it, its scan status brought up to date. One in
    /// the trash starts its time there again, so the purge leaves it to the upload that has just found it.
    async fn known(&self, hash: &[u8; 32], status: &str) -> Result<Option<(uuid::Uuid, bool)>> {
        let mut tx = self.db.begin().await?;
        let found = sqlx::query(sql(format!(
            "update {} set scan_status = case when $2 = 'clean' then $2 else scan_status end
             where hash = $1 returning id, ref_count > 0 as used",
            self.table("blob")
        )))
        .bind(hash.as_slice())
        .bind(status)
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .map(|r| (r.get::<uuid::Uuid, _>("id"), r.get::<bool, _>("used")));
        if let Some((blob, false)) = found {
            sqlx::query(sql(format!(
                "insert into {} (blob_id) values ($1) on conflict (blob_id) do update set since = now()",
                self.table("trash")
            )))
            .bind(blob)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(found)
    }

    /// Completes an upload whose content arrived: the file is made, with its content counted as used, and
    /// waits for a module to attach it to its owner. Content that arrived whole and was not put together yet, since
    /// whoever sent its end left before the answer, is put together now.
    ///
    /// # Errors
    ///
    /// `not_found` for an upload that is not the actor's, `conflict` (`files.upload_empty`,
    /// `files.upload_expired`, `files.upload_completed`), and those of [`Files::send_upload`] when the content is
    /// put together now.
    pub async fn complete_upload(&self, actor: &Actor, id: UploadId) -> Result<File> {
        let mut row = self.own_upload(actor, id).await?;
        let missing = row.get::<Option<uuid::Uuid>, _>("blob_id").is_none();
        if missing && row.get::<Option<i64>, _>("total_bytes") == Some(row.get("received_bytes")) {
            self.put_together(actor, id).await?;
            row = self.own_upload(actor, id).await?;
        }
        let blob: uuid::Uuid = row
            .get::<Option<uuid::Uuid>, _>("blob_id")
            .ok_or_else(|| Error::conflict("files.upload_empty"))?;
        let mut tx = self.db.begin().await?;
        // Of two that complete it at once, only one makes a file.
        let open: bool = sqlx::query_scalar(sql(format!(
            "select file_id is null from {} where id = $1 for update",
            self.table("upload")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("files.upload_not_found"))?;
        if !open {
            return Err(Error::conflict("files.upload_completed"));
        }
        let created = sqlx::query(sql(format!(
            "with used as (update {blobs} set ref_count = ref_count + 1 where id = $2 returning media_type, size)
             insert into {files} as f (id, blob_id, area_code, scope_id, name, media_type, size, uploader)
             select $1, $2, $3, $4, $5, coalesce($7, used.media_type), used.size, $6 from used returning {COLUMNS}",
            blobs = self.table("blob"),
            files = self.table("file")
        )))
        .bind(FileId::generate().as_uuid())
        .bind(blob)
        .bind(row.get::<String, _>("area_code"))
        .bind(row.get::<uuid::Uuid, _>("scope_id"))
        .bind(row.get::<String, _>("name"))
        .bind(row.get::<uuid::Uuid, _>("uploader"))
        .bind(row.get::<Option<String>, _>("media_type"))
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let created = file(&created);
        sqlx::query(sql(format!(
            "delete from {} where blob_id = $1",
            self.table("trash")
        )))
        .bind(blob)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "update {} set file_id = $2 where id = $1",
            self.table("upload")
        )))
        .bind(id.as_uuid())
        .bind(created.id.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let payload = json!({
            "file": created.id, "area": created.area, "size": created.size, "media_type": created.media_type,
        });
        self.publish_in(&mut tx, crate::events::UPLOADED, &created, payload)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(created)
    }
}
