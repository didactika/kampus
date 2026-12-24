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

//! Receiving the content of an upload as it arrives: what does not fit in one part is kept part by part in the store,
//! so a connection that fails costs no more than its last part and the sender goes on from where the upload says it
//! is. Once the whole content is there it goes through the same checks as content that arrived at once.

use std::time::Duration;

use bytes::{Bytes, BytesMut};
use futures_util::{Stream, StreamExt};
use kampus_access::Actor;
use kampus_common::{Error, ErrorKind, FieldError, Result};
use kampus_storage::StorageKey;
use sqlx::Row;

use super::upload::too_large;
use crate::{Files, Upload, UploadId, sql};

/// The size of a part, in bytes: what is kept in memory of content on its way, and the most a failure loses.
const PART: usize = 4 * 1024 * 1024;

/// How long the sender may stay silent before what it was sending is taken as interrupted.
const SILENCE: Duration = Duration::from_mins(1);

/// Which bytes of the content a sender sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sent {
    /// The content from its start, in place of whatever arrived before; of a size, when the sender says it.
    Whole(Option<i64>),
    /// A range of the content, which goes on where the upload is.
    Range {
        /// Where it starts.
        start: i64,
        /// Where it ends, the byte after its last one.
        end: i64,
        /// The size of the whole content.
        total: i64,
    },
}

/// The error of a range that does not start where the upload is.
fn elsewhere(received: i64) -> Error {
    Error::conflict("files.upload_offset").with_param("received_bytes", received.to_string())
}

impl Files {
    /// Receives content of an upload from its sender. The answer says whether the whole content arrived and was
    /// accepted, or how much of it there is so far.
    ///
    /// # Errors
    ///
    /// `not_found` for an upload that is not the actor's; `conflict` when it expired or was completed, when a range
    /// does not start where the upload is (`files.upload_offset`, with `received_bytes`) and when the sender stops
    /// before the end (`files.upload_interrupted`), whose content stays; `too_large` (`files.too_large`) for more
    /// content than it was opened for; and those of [`Files::send_upload`] once the content is whole.
    pub async fn receive_upload<S>(
        &self,
        actor: &Actor,
        id: UploadId,
        sent: Sent,
        mut content: S,
    ) -> Result<Upload>
    where
        S: Stream<Item = Result<Bytes>> + Send + Unpin,
    {
        let row = self.own_upload(actor, id).await?;
        let (max_size, received): (i64, i64) = (row.get("max_size"), row.get("received_bytes"));
        let (mut at, end, total) = match sent {
            Sent::Whole(size) => (0, size, size),
            Sent::Range { start, end, total } => (start, Some(end), Some(total)),
        };
        if total.is_some_and(|t| t > max_size) {
            return Err(too_large(max_size));
        }
        match sent {
            Sent::Range { start, .. } if start != received => return Err(elsewhere(received)),
            Sent::Range { .. } => {}
            Sent::Whole(_) => self.forget_parts(id).await?,
        }
        let mut part = BytesMut::new();
        let mut interrupted = false;
        loop {
            match tokio::time::timeout(SILENCE, content.next()).await {
                Ok(Some(Ok(bytes))) => part.extend_from_slice(&bytes),
                Ok(None) => break,
                Ok(Some(Err(_))) | Err(_) => {
                    interrupted = true;
                    break;
                }
            }
            if at + length(&part) > end.unwrap_or(max_size) {
                return Err(too_large(max_size));
            }
            if part.len() >= PART {
                at = self.keep_part(id, at, part.split().freeze(), total).await?;
            }
        }
        interrupted |= end.is_some_and(|e| at + length(&part) < e);
        if at == 0 && !interrupted && total.is_none_or(|t| t == length(&part)) {
            return self.send_upload(actor, id, part.freeze()).await;
        }
        if !part.is_empty() {
            let total = total.or_else(|| (!interrupted).then(|| at + length(&part)));
            at = self.keep_part(id, at, part.freeze(), total).await?;
        }
        if interrupted {
            return Err(
                Error::conflict("files.upload_interrupted").with_param("received_bytes", at.to_string())
            );
        }
        if total.is_none_or(|t| t == at) {
            return self.put_together(actor, id).await;
        }
        self.upload(actor, id).await
    }

    /// Keeps a part of the content that starts where the upload is, which makes the upload last; answers where the
    /// upload is now. Of two senders at the same place only the first goes on.
    async fn keep_part(&self, id: UploadId, start: i64, part: Bytes, total: Option<i64>) -> Result<i64> {
        let end = start + length(&part);
        let key = StorageKey::new(format!(
            "{}/{}/{}",
            super::sweep::INCOMING,
            id.as_uuid().simple(),
            uuid::Uuid::now_v7().simple()
        ))?;
        let hash = kampus_storage::sha256(&part);
        self.storage()?.put(&key, part, hash).await?;
        let mut tx = self.db.begin().await?;
        let moved = sqlx::query(sql(format!(
            "update {} set received_bytes = $3, total_bytes = $4, expires_at =
                 least(greatest(expires_at, now() + interval '1 hour'), created_at + interval '1 day')
             where id = $1 and received_bytes = $2 and file_id is null",
            self.table("upload")
        )))
        .bind(id.as_uuid())
        .bind(start)
        .bind(end)
        .bind(total)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if moved == 0 {
            let now: Option<i64> = sqlx::query_scalar(sql(format!(
                "select received_bytes from {} where id = $1",
                self.table("upload")
            )))
            .bind(id.as_uuid())
            .fetch_optional(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            drop(tx);
            self.storage()?.delete(&key).await?;
            return Err(elsewhere(now.unwrap_or(0)));
        }
        sqlx::query(sql(format!(
            "insert into {} (upload_id, start, size, storage_key) values ($1, $2, $3, $4)",
            self.table("upload_part")
        )))
        .bind(id.as_uuid())
        .bind(start)
        .bind(end - start)
        .bind(key.as_str())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(end)
    }

    /// Puts together the content of an upload whose parts are all there and sends it through the checks. The parts
    /// go when it is accepted or refused, and stay when a service it needs fails, so it can be tried again.
    pub(super) async fn put_together(&self, actor: &Actor, id: UploadId) -> Result<Upload> {
        let parts = sqlx::query(sql(format!(
            "select start, size, storage_key from {} where upload_id = $1 order by start",
            self.table("upload_part")
        )))
        .bind(id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let size: i64 = parts.iter().map(|p| p.get::<i64, _>("size")).sum();
        let mut content = BytesMut::with_capacity(usize::try_from(size).unwrap_or(0));
        for part in &parts {
            if part.get::<i64, _>("start") != length(&content) {
                return Err(elsewhere(length(&content)));
            }
            let key = StorageKey::new(part.get::<String, _>("storage_key"))?;
            content.extend_from_slice(&self.storage()?.get(&key).await?);
        }
        let taken = Box::pin(self.send_upload(actor, id, content.freeze())).await;
        match &taken {
            Ok(_) => self.remove_parts(id).await?,
            Err(error) if matches!(error.kind(), ErrorKind::TooLarge | ErrorKind::UnsupportedType) => {
                self.forget_parts(id).await?;
            }
            Err(_) => {}
        }
        taken
    }

    /// Starts an upload over: nothing of its content arrived.
    async fn forget_parts(&self, id: UploadId) -> Result<()> {
        sqlx::query(sql(format!(
            "update {} set received_bytes = 0, total_bytes = null where id = $1 and received_bytes > 0",
            self.table("upload")
        )))
        .bind(id.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        self.remove_parts(id).await
    }

    /// Deletes the parts of an upload; those the store does not delete now go with the sweep.
    pub(super) async fn remove_parts(&self, id: UploadId) -> Result<()> {
        let keys: Vec<String> = sqlx::query_scalar(sql(format!(
            "delete from {} where upload_id = $1 returning storage_key",
            self.table("upload_part")
        )))
        .bind(id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for key in keys {
            self.storage()?.delete(&StorageKey::new(key)?).await?;
        }
        Ok(())
    }
}

/// The size of some content, as the database counts it.
fn length(content: &[u8]) -> i64 {
    i64::try_from(content.len()).unwrap_or(i64::MAX)
}

/// The range a `Content-Range` header of a request says it sends, such as `bytes 0-1023/4096`.
///
/// # Errors
///
/// `validation` (`files.content_range_invalid`) for one that is not a range of bytes of a content of a known size.
pub fn content_range(header: &str) -> Result<Sent> {
    let parsed = || {
        let (range, total) = header.trim().strip_prefix("bytes ")?.split_once('/')?;
        let (first, last) = range.split_once('-')?;
        let number = |text: &str| {
            text.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| text.parse::<i64>().ok())
                .flatten()
        };
        let (start, last, total) = (number(first)?, number(last)?, number(total)?);
        (start <= last && last < total).then_some(Sent::Range {
            start,
            end: last + 1,
            total,
        })
    };
    parsed().ok_or_else(|| {
        Error::validation(
            "files.content_range_invalid",
            vec![FieldError::new("content-range", "format")],
        )
    })
}
