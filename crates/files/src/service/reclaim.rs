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
//! What deletions leave behind. A scope that is deleted takes the rows of its files by cascade, which counts nothing,
//! so whoever deletes one releases them first, and the purge finds the content of those nobody released. A record
//! deleted by a cascade takes its link to a file and leaves the file, which the purge finds by the table its module
//! declares. A plugin that is uninstalled takes its tables, and leaves the files of its areas, which go with it.

use std::collections::BTreeMap;

use kampus_access::{ScopeId, ScopeKind};
use kampus_common::Result;
use sqlx::{PgConnection, Row};

use crate::{FileId, Files, sql};

/// How many scopes or contents are read at a time.
const CHUNK: u32 = 500;

/// The kinds of scope that may lie below one that is deleted.
const BELOW: &[ScopeKind] = &[
    ScopeKind::Category,
    ScopeKind::Course,
    ScopeKind::Section,
    ScopeKind::Activity,
];

impl Files {
    /// Deletes every file of a scope and of the scopes below it, in the transaction that deletes the scope and before
    /// it does: their content is used once less, and they stop counting in the quotas of the scopes above and of
    /// whoever uploaded them. Returns how many files it deleted.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope, `unavailable` when the database fails.
    pub async fn detach_within_in(&self, conn: &mut PgConnection, scope: ScopeId) -> Result<u64> {
        let path = self.access.path(&mut *conn, scope).await?;
        let mut scopes = vec![scope.as_uuid()];
        for kind in BELOW {
            let mut after = None;
            loop {
                let found = self
                    .access
                    .descendants_in(&mut *conn, scope, *kind, after, CHUNK)
                    .await?;
                scopes.extend(found.iter().map(ScopeId::as_uuid));
                after = found.last().copied();
                if u32::try_from(found.len()).unwrap_or(u32::MAX) < CHUNK {
                    break;
                }
            }
        }
        let removed = sqlx::query(sql(format!(
            "delete from {} where scope_id = any($1) returning blob_id, uploader, size, attached",
            self.table("file")
        )))
        .bind(&scopes)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let (mut blobs, mut people): (BTreeMap<uuid::Uuid, i32>, BTreeMap<uuid::Uuid, i64>) =
            (BTreeMap::new(), BTreeMap::new());
        let mut total = 0_i64;
        for row in &removed {
            *blobs.entry(row.get("blob_id")).or_default() += 1;
            if row.get::<bool, _>("attached") {
                let size: i64 = row.get("size");
                total += size;
                if let Some(uploader) = row.get::<Option<uuid::Uuid>, _>("uploader") {
                    *people.entry(uploader).or_default() += size;
                }
            }
        }
        self.release_blobs_in(conn, &blobs).await?;
        sqlx::query(sql(format!(
            "update {} q set used_bytes = greatest(q.used_bytes - u.size, 0)
             from unnest($1::uuid[], $2::bigint[]) as u(id, size) where q.principal_id = u.id",
            self.table("principal_quota")
        )))
        .bind(people.keys().copied().collect::<Vec<_>>())
        .bind(people.values().copied().collect::<Vec<_>>())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "update {} set used_bytes = greatest(used_bytes - $2, 0) where scope_id = any($1)",
            self.table("quota")
        )))
        .bind(path.iter().map(|s| s.id.as_uuid()).collect::<Vec<_>>())
        .bind(total)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(u64::try_from(removed.len()).unwrap_or(u64::MAX))
    }

    /// Deletes the attached files that no record of the module of their area owns any more, a day after they were made
    /// so none is taken while it is linked; returns how many.
    pub(super) async fn remove_ownerless(&self) -> Result<u64> {
        let mut removed = 0;
        for module in self.modules.iter() {
            for area in module.file_areas {
                let Some(owner) = area.owner else { continue };
                let left = format!(
                    "from {} f where f.area_code = $1 and f.attached and f.created_at < now() - interval '1 day'
                     and not exists (select 1 from {}.\"{}\" o where o.\"{}\" = f.id)",
                    self.table("file"),
                    self.db.prefix().schema(module.name),
                    owner.table,
                    owner.column
                );
                removed += self.detach_every(&left, area.code).await?;
            }
        }
        Ok(removed)
    }

    /// Deletes what a component that is no longer installed kept: the files of the areas no module declares any more
    /// whose module has no schema left, with their quotas and content, and then the areas. An area whose tables are
    /// still there keeps its files, for the component may come back. Returns how many files it deleted.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; what was removed before stays removed, and the next purge goes on.
    pub async fn forget_uninstalled(&self) -> Result<u64> {
        let retired: Vec<(String, String)> = sqlx::query_as(sql(format!(
            "select code, module from {} where retired_at is not null order by code",
            self.table("area")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut removed = 0;
        for (area, module) in retired {
            let installed: bool = sqlx::query_scalar("select to_regnamespace($1) is not null")
                .bind(self.db.prefix().schema(&module))
                .fetch_one(self.db.pool())
                .await
                .map_err(kampus_db::classify)?;
            if installed {
                continue;
            }
            let left = format!("from {} f where f.area_code = $1", self.table("file"));
            removed += self.detach_every(&left, &area).await?;
            sqlx::query(sql(format!(
                "delete from {} a where a.code = $1 and not exists (select 1 from {} f where f.area_code = a.code)",
                self.table("area"),
                self.table("file")
            )))
            .bind(&area)
            .execute(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(removed)
    }

    /// Detaches, some at a time, every file `f` a query of one area finds; returns how many.
    async fn detach_every(&self, found: &str, area: &str) -> Result<u64> {
        let mut removed = 0;
        loop {
            let mut tx = self.db.begin().await?;
            let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
                "select f.id {found} limit $2 for update of f skip locked"
            )))
            .bind(area)
            .bind(i64::from(CHUNK))
            .fetch_all(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            if ids.is_empty() {
                return Ok(removed);
            }
            for id in &ids {
                self.detach_in(&mut tx, FileId::from_uuid(*id)).await?;
            }
            tx.commit().await.map_err(kampus_db::classify)?;
            removed += u64::try_from(ids.len()).unwrap_or(0);
        }
    }

    /// Counts some uses less of each of several blobs; those no file uses any more go to the trash.
    async fn release_blobs_in(
        &self,
        conn: &mut PgConnection,
        uses: &BTreeMap<uuid::Uuid, i32>,
    ) -> Result<()> {
        let ids: Vec<uuid::Uuid> = uses.keys().copied().collect();
        sqlx::query(sql(format!(
            "update {} b set ref_count = greatest(b.ref_count - u.uses, 0)
             from unnest($1::uuid[], $2::integer[]) as u(id, uses) where b.id = u.id",
            self.table("blob")
        )))
        .bind(&ids)
        .bind(uses.values().copied().collect::<Vec<_>>())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (blob_id) select id from {} where id = any($1) and ref_count = 0 on conflict do nothing",
            self.table("trash"),
            self.table("blob")
        )))
        .bind(&ids)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    }

    /// Puts in the trash the content that still counts uses although no file nor conversion uses it, which is what a
    /// scope deleted without releasing its files leaves; returns how much it found.
    pub(crate) async fn reclaim(&self) -> Result<u64> {
        let unused = format!(
            "not exists (select 1 from {} f where f.blob_id = b.id)
             and not exists (select 1 from {} c where c.result_blob_id = b.id)",
            self.table("file"),
            self.table("conversion")
        );
        let mut found = 0;
        loop {
            let mut tx = self.db.begin().await?;
            // The rows are locked first and looked at again in the next statement, which sees what a change that held
            // them has done since.
            let held: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
                "select b.id from {} b where b.ref_count > 0 and {unused} limit $1 for update skip locked",
                self.table("blob")
            )))
            .bind(i64::from(CHUNK))
            .fetch_all(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            if held.is_empty() {
                return Ok(found);
            }
            let released: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
                "update {} b set ref_count = 0 where b.id = any($1) and {unused} returning b.id",
                self.table("blob")
            )))
            .bind(&held)
            .fetch_all(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            sqlx::query(sql(format!(
                "insert into {} (blob_id) select unnest($1::uuid[]) on conflict do nothing",
                self.table("trash")
            )))
            .bind(&released)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            tx.commit().await.map_err(kampus_db::classify)?;
            found += u64::try_from(released.len()).unwrap_or(0);
            if released.is_empty() {
                return Ok(found);
            }
        }
    }
}
