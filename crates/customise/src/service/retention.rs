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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! Retention: what each evaluation of a rule recorded, as long as the events they were for, and the imports of
//! packages, whose changes are recorded apart, for the time it takes to review them.

use kampus_common::Result;

use crate::{Customise, sql};

/// How long the runs of rules are kept, in days: as long as the events they were for.
const RUN_RETENTION_DAYS: i32 = 90;

/// How long an import is kept with its package and its differences, in days, applied or not.
const IMPORT_RETENTION_DAYS: i32 = 30;

/// How many rows one statement removes.
const BATCH: i64 = 5000;

/// What a purge removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Purged {
    /// Runs of rules.
    pub runs: u64,
    /// Imports of packages.
    pub imports: u64,
}

impl Customise {
    /// Removes the runs of rules and the imports of packages past their retention.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; what was removed before stays removed.
    pub async fn purge(&self) -> Result<Purged> {
        Ok(Purged {
            runs: self.remove_older("rule_run", "at", RUN_RETENTION_DAYS).await?,
            imports: self
                .remove_older("package_import", "created_at", IMPORT_RETENTION_DAYS)
                .await?,
        })
    }

    /// Removes the rows of a table older than some days, a batch at a time; returns how many.
    async fn remove_older(&self, table: &str, column: &str, days: i32) -> Result<u64> {
        let mut removed = 0;
        loop {
            let batch = sqlx::query(sql(format!(
                "delete from {t} where id in (select id from {t}
                     where {column} < now() - make_interval(days => $1) limit $2)",
                t = self.table(table)
            )))
            .bind(days)
            .bind(BATCH)
            .execute(self.db.pool())
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            removed += batch;
            if batch < u64::try_from(BATCH).unwrap_or(0) {
                return Ok(removed);
            }
        }
    }
}
