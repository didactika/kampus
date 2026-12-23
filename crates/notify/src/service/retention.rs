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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! Retention: the notifications each campus keeps no longer go with their deliveries, the oldest first and a few at a
//! time, so nobody who reads their inbox meanwhile waits for it.

use std::collections::HashMap;

use kampus_access::{PrincipalId, ScopeId};
use kampus_common::Result;
use sqlx::Row;

use crate::{Notify, sql};

/// How many notifications one statement looks at.
const BATCH: i64 = 1000;

/// The room given between the time an id tells and the time of its row, in days.
const SLACK: i64 = 1;

/// The first id made at a moment or after it, as ids that keep the order of time are made.
fn first_id_at(moment: time::OffsetDateTime) -> uuid::Uuid {
    let millis = u128::try_from(moment.unix_timestamp_nanos() / 1_000_000).unwrap_or(0);
    uuid::Uuid::from_u128(millis << 80)
}

impl Notify {
    /// Removes the notifications older than the campus of each person keeps, read or not; returns how many.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; what was removed before stays removed.
    pub async fn purge_notifications(&self) -> Result<u64> {
        let mut kept: HashMap<ScopeId, i64> = HashMap::new();
        for campus in self.access().campuses().await? {
            kept.insert(campus, self.notification_retention_days(campus).await?);
        }
        let Some(shortest) = kept.values().copied().filter(|days| *days > 0).min() else {
            return Ok(0);
        };
        let now: time::OffsetDateTime = sqlx::query_scalar("select now()")
            .fetch_one(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
        let cutoff = now - time::Duration::days(shortest);
        let (mut after, until) = (
            uuid::Uuid::nil(),
            first_id_at(cutoff + time::Duration::days(SLACK)),
        );
        let mut removed = 0;
        loop {
            let old: Vec<(uuid::Uuid, PrincipalId, time::OffsetDateTime)> = sqlx::query(sql(format!(
                "select id, recipient_id, created_at from {} where id > $1 and id < $2 and created_at < $3
                 order by id limit $4",
                self.table("notification")
            )))
            .bind(after)
            .bind(until)
            .bind(cutoff)
            .bind(BATCH)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?
            .iter()
            .map(|r| {
                (
                    r.get("id"),
                    PrincipalId::from_uuid(r.get("recipient_id")),
                    r.get("created_at"),
                )
            })
            .collect();
            let Some((last, ..)) = old.last() else {
                return Ok(removed);
            };
            after = *last;
            let mut people: Vec<PrincipalId> = old.iter().map(|(_, person, _)| *person).collect();
            people.sort_unstable();
            people.dedup();
            let campuses = self.access().campuses_of(&people).await?;
            let due: Vec<uuid::Uuid> = old
                .iter()
                .filter(|(_, person, at)| {
                    let days = campuses
                        .get(person)
                        .and_then(|campus| kept.get(campus))
                        .copied()
                        .unwrap_or(0);
                    days > 0 && *at < now - time::Duration::days(days)
                })
                .map(|(id, ..)| *id)
                .collect();
            removed += sqlx::query(sql(format!(
                "delete from {} where id = any($1)",
                self.table("notification")
            )))
            .bind(&due)
            .execute(self.db.pool())
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
        }
    }
}
