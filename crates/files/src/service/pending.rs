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

//! What a person sent and nothing uses yet: content waits a day for a module to attach it, and it takes room
//! meanwhile, so a person has only so many files and so much content waiting at a time, as the platform or the
//! campus sets it. An upload counts what it was opened for while it is open and everything it stored since, until
//! its file is attached or a day passed.

use kampus_access::ScopeId;
use kampus_common::{Error, Result};
use sqlx::{PgConnection, Row};

use crate::settings::PendingLimits;
use crate::{Files, UploadId, sql};

/// The error of a person with too much waiting.
fn too_many(limits: PendingLimits) -> Error {
    Error::conflict("files.too_many_pending").with_param("files", limits.files.to_string())
}

impl PendingLimits {
    /// Whether some content is more than a person has waiting, for an area that takes files of a largest size: two
    /// of them always fit.
    fn exceeded(self, bytes: i64, largest: i64) -> bool {
        bytes > self.bytes.max(largest.saturating_mul(2))
    }
}

impl Files {
    /// Fails unless a person may have one more upload of a size waiting, sent to a scope for an area that takes
    /// files of a largest size. Until the transaction ends nobody else counts for that person.
    pub(super) async fn require_pending_room(
        &self,
        conn: &mut PgConnection,
        (uploader, scope): (uuid::Uuid, ScopeId),
        size: i64,
        largest: i64,
    ) -> Result<()> {
        let limits = self.pending_limits(conn, scope).await?;
        let (files, bytes) = self.pending(conn, uploader).await?;
        if files >= limits.files || limits.exceeded(bytes.saturating_add(size), largest) {
            return Err(too_many(limits));
        }
        Ok(())
    }

    /// Counts content an upload is about to store. The first is what the upload was opened for; content sent in its
    /// place is counted besides, since what it replaces stays for a while.
    pub(super) async fn count_pending(&self, id: UploadId, uploader: uuid::Uuid, size: i64) -> Result<()> {
        let mut tx = self.db.begin().await?;
        self.lock_pending(&mut tx, uploader).await?;
        let row = sqlx::query(sql(format!(
            "update {} u set stored_bytes = stored_bytes + $2 where id = $1
             returning scope_id, stored_bytes > max_size as again,
                 (select max_size from {} where code = u.area_code) as largest",
            self.table("upload"),
            self.table("area")
        )))
        .bind(id.as_uuid())
        .bind(size)
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("files.upload_not_found"))?;
        if row.get("again") {
            let limits = self
                .pending_limits(&mut tx, ScopeId::from_uuid(row.get("scope_id")))
                .await?;
            let (_, bytes) = self.pending(&mut tx, uploader).await?;
            if limits.exceeded(bytes, row.get("largest")) {
                return Err(too_many(limits));
            }
        }
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Counts out content an upload could not store.
    pub(super) async fn uncount_pending(&self, id: UploadId, size: i64) -> Result<()> {
        sqlx::query(sql(format!(
            "update {} set stored_bytes = greatest(stored_bytes - $2, 0) where id = $1",
            self.table("upload")
        )))
        .bind(id.as_uuid())
        .bind(size)
        .execute(self.db.pool())
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// How many files and how much content a person has waiting.
    async fn pending(&self, conn: &mut PgConnection, uploader: uuid::Uuid) -> Result<(i64, i64)> {
        self.lock_pending(conn, uploader).await?;
        let row = sqlx::query(sql(format!(
            "select count(*) as files, coalesce(sum(greatest(u.stored_bytes,
                 case when u.blob_id is null and u.expires_at > now() then u.max_size else 0 end)), 0)::bigint as bytes
             from {} u left join {} f on f.id = u.file_id
             where u.uploader = $1 and u.created_at > now() - interval '1 day'
                 and (u.stored_bytes > 0 or u.expires_at > now()) and not coalesce(f.attached, false)",
            self.table("upload"),
            self.table("file")
        )))
        .bind(uploader)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok((row.get("files"), row.get("bytes")))
    }

    /// Waits for whoever counts for a person, until the transaction ends.
    async fn lock_pending(&self, conn: &mut PgConnection, uploader: uuid::Uuid) -> Result<()> {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("{}:{uploader}", self.table("upload")))
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }
}
