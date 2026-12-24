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
//! Purging: uploads that expired with the parts that arrived, files nobody attached within a day, and content that stayed in the trash
//! past its retention, which is deleted from storage with its conversions, whose results are used once less.
//! Each file and each content is locked and looked at again before it goes, so one that is attached or used
//! again meanwhile stays.

use kampus_common::Result;
use kampus_storage::StorageKey;

use crate::{FileId, Files, UploadId, sql};

/// How many files or contents are listed at a time.
const CHUNK: i64 = 500;

/// What a purge removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Purged {
    /// Uploads that expired: those that stored nothing at once, the others once they stop counting for their sender.
    pub uploads: u64,
    /// Files nobody attached.
    pub files: u64,
    /// Files whose owner is gone, or whose component was uninstalled.
    pub ownerless: u64,
    /// Contents deleted from storage.
    pub blobs: u64,
}

impl Files {
    /// Removes expired uploads, files nobody attached within a day, files whose owner is gone or whose component was
    /// uninstalled, and content kept in the trash past its retention, after putting there the content no file uses any more.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database or storage fails; what was removed before stays removed.
    pub async fn purge(&self) -> Result<Purged> {
        self.purge_parts().await?;
        let uploads = sqlx::query(sql(format!(
            "delete from {} where expires_at < now()
                 and (stored_bytes = 0 and file_id is null or expires_at < now() - interval '1 day')",
            self.table("upload")
        )))
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        let mut purged = Purged {
            uploads,
            ..Purged::default()
        };
        let left = format!(
            "select id from {} where not attached and created_at < now() - interval '1 day' and id > $1
             order by id limit $2",
            self.table("file")
        );
        let mut after = uuid::Uuid::nil();
        loop {
            let ids = self.listed(&left, after).await?;
            let Some(last) = ids.last() else { break };
            after = *last;
            for id in ids {
                purged.files += u64::from(self.remove_unattached(id).await?);
            }
        }
        purged.ownerless = self.remove_ownerless().await? + self.forget_uninstalled().await?;
        self.reclaim().await?;
        let past = format!(
            "select blob_id from {} where since < now() - interval '7 days' and blob_id > $1
             order by blob_id limit $2",
            self.table("trash")
        );
        after = uuid::Uuid::nil();
        loop {
            let ids = self.listed(&past, after).await?;
            let Some(last) = ids.last() else { break };
            after = *last;
            for id in ids {
                purged.blobs += u64::from(self.remove_blob(id).await?);
            }
        }
        Ok(purged)
    }

    /// Deletes the parts of the uploads that expired before their content was whole.
    async fn purge_parts(&self) -> Result<()> {
        let expired = format!(
            "select distinct p.upload_id from {} p join {} u on u.id = p.upload_id
             where u.expires_at < now() and p.upload_id > $1 order by p.upload_id limit $2",
            self.table("upload_part"),
            self.table("upload")
        );
        let mut after = uuid::Uuid::nil();
        loop {
            let ids = self.listed(&expired, after).await?;
            let Some(last) = ids.last() else { return Ok(()) };
            after = *last;
            for id in ids {
                self.remove_parts(UploadId::from_uuid(id)).await?;
            }
        }
    }

    /// The next chunk of ids a query lists after one.
    async fn listed(&self, query: &str, after: uuid::Uuid) -> Result<Vec<uuid::Uuid>> {
        sqlx::query_scalar(sql(query.to_owned()))
            .bind(after)
            .bind(CHUNK)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)
    }

    /// Deletes a file unless it was attached, or taken away, since it was listed.
    pub(crate) async fn remove_unattached(&self, id: uuid::Uuid) -> Result<bool> {
        let mut tx = self.db.begin().await?;
        let held = sqlx::query(sql(format!(
            "select 1 from {} where id = $1 and not attached for update skip locked",
            self.table("file")
        )))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if held.is_none() {
            return Ok(false);
        }
        self.detach_in(&mut tx, FileId::from_uuid(id)).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(true)
    }

    /// Deletes some content from the database and from storage unless it is used again or came back to the trash
    /// since it was listed. The content goes from storage before the change commits: whoever stores the same content
    /// waits for the change and stores it anew, and a store that fails leaves it in the trash for the next purge.
    async fn remove_blob(&self, id: uuid::Uuid) -> Result<bool> {
        let mut tx = self.db.begin().await?;
        let key: Option<String> = sqlx::query_scalar(sql(format!(
            "select storage_key from {} where id = $1 and ref_count = 0 for update skip locked",
            self.table("blob")
        )))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let Some(key) = key else { return Ok(false) };
        let results: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select result_blob_id from {} where source_blob_id = $1 and result_blob_id is not null",
            self.table("conversion")
        )))
        .bind(id)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let deleted = sqlx::query(sql(format!(
            "delete from {} b where b.id = $1 and exists (select 1 from {} t where t.blob_id = b.id
                 and t.since < now() - interval '7 days')",
            self.table("blob"),
            self.table("trash")
        )))
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if deleted == 0 {
            return Ok(false);
        }
        for result in results {
            self.release_blob_in(&mut tx, result).await?;
        }
        self.storage()?.delete(&StorageKey::new(key)?).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(true)
    }
}
