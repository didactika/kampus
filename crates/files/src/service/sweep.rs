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

//! Sweeping the store: content is stored before the database knows it, so a process that stops in between leaves it
//! there with nobody to delete it. The sweep looks at what the store holds, a part at a time, and gives what no row
//! knows to the trash, from which the purge deletes it as any other content; the parts of uploads that are gone are
//! deleted at once.

use std::time::{Duration, SystemTime};

use kampus_common::Result;
use kampus_storage::{Listed, StorageKey};

use crate::{Files, sql};

/// Where the parts of uploads are kept until their content is whole.
pub(super) const INCOMING: &str = "incoming";

/// How old content nobody knows has to be: an upload that stored it just now is about to tell the database.
const SETTLED: Duration = Duration::from_hours(24);

/// How old a part has to be: twice what an upload may last.
const PART_LIFETIME: Duration = Duration::from_hours(48);

/// How many contents are looked up at a time.
const CHUNK: usize = 1000;

/// What a sweep found.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Swept {
    /// Contents no row knew, now in the trash.
    pub contents: u64,
    /// Parts of uploads that are gone, deleted.
    pub parts: u64,
}

impl Files {
    /// Puts in the trash the content of the store that no row knows and deletes the parts of uploads that are gone.
    /// What the store keeps under names that are not of files is left alone.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database or storage fails; what was found before stays found.
    pub async fn sweep(&self) -> Result<Swept> {
        let mut swept = Swept::default();
        for shard in 0..=u8::MAX {
            let listed = self
                .storage()?
                .list(&StorageKey::new(format!("{shard:02x}"))?)
                .await?;
            let old: Vec<_> = listed
                .into_iter()
                .filter(|l| older(l, SETTLED))
                .filter_map(|l| l.key.hash().map(|hash| (hash, l)))
                .collect();
            for chunk in old.chunks(CHUNK) {
                swept.contents += self.adopt(chunk).await?;
            }
        }
        for part in self.storage()?.list(&StorageKey::new(INCOMING)?).await? {
            if older(&part, PART_LIFETIME) {
                self.storage()?.delete(&part.key).await?;
                swept.parts += 1;
            }
        }
        Ok(swept)
    }

    /// Gives a row, in the trash, to the contents that have none. An upload that stores one of them meanwhile finds
    /// the row, or makes its own first and this leaves it.
    async fn adopt(&self, contents: &[([u8; 32], Listed)]) -> Result<u64> {
        let hashes: Vec<&[u8]> = contents.iter().map(|(hash, _)| hash.as_slice()).collect();
        let ids: Vec<uuid::Uuid> = contents.iter().map(|_| uuid::Uuid::now_v7()).collect();
        let sizes: Vec<i64> = contents
            .iter()
            .map(|(_, l)| i64::try_from(l.size).unwrap_or(i64::MAX))
            .collect();
        let keys: Vec<&str> = contents.iter().map(|(_, l)| l.key.as_str()).collect();
        sqlx::query(sql(format!(
            "with adopted as (
                 insert into {} (id, hash, size, media_type, storage_key, scan_status)
                 select id, hash, size, 'application/octet-stream', key, 'unscanned'
                 from unnest($1::uuid[], $2::bytea[], $3::bigint[], $4::text[]) as found (id, hash, size, key)
                 on conflict (hash) do nothing returning id)
             insert into {} (blob_id) select id from adopted",
            self.table("blob"),
            self.table("trash")
        )))
        .bind(ids)
        .bind(hashes)
        .bind(sizes)
        .bind(keys)
        .execute(self.db.pool())
        .await
        .map(|done| done.rows_affected())
        .map_err(kampus_db::classify)
    }
}

/// Whether a blob was last written longer ago than a time; one the store does not date is never old.
fn older(blob: &Listed, than: Duration) -> bool {
    blob.modified
        .and_then(|at| SystemTime::now().duration_since(at).ok())
        .is_some_and(|age| age > than)
}
