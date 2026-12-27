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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the reports of a campus tell of its accounts, for a module that already decided who reads them: who has not
//! been in for some days, and how many accounts were made each month.

use kampus_access::ScopeId;
use kampus_common::{Cursor, Day, PageRequest, Result, Timestamp};
use sqlx::Row;
use uuid::Uuid;

use crate::{AccountId, Identity, sql};

/// Somebody who has not been in for some days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unseen {
    /// Their account.
    pub account: AccountId,
    /// When they were last in; none when they were not since the account was made.
    pub last_seen_at: Option<Timestamp>,
    /// When the account was made.
    pub created_at: Timestamp,
}

/// A page of those who have not been in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnseenPage {
    /// Those of the page, the longest away first.
    pub people: Vec<Unseen>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many there are in all.
    pub total: i64,
}

/// How many accounts were made in a month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MadeInMonth {
    /// The first day of the month.
    pub month: Day,
    /// Those made in it.
    pub made: i64,
    /// Those made until its end.
    pub total: i64,
}

impl Identity {
    /// The people of a campus who may sign in and have not been in for some days, the longest away first; of whoever was
    /// never in, the days count since the account was made. With some people, only those of them.
    ///
    /// # Errors
    ///
    /// `validation` for a cursor of another list, `unavailable` when the database fails.
    pub async fn unseen(
        &self,
        campus: ScopeId,
        days: u16,
        among: Option<&[AccountId]>,
        page: &PageRequest,
    ) -> Result<UnseenPage> {
        let after = page.after().map(Cursor::instant).transpose()?;
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let among: Option<Vec<Uuid>> = among.map(|ids| ids.iter().map(AccountId::as_uuid).collect());
        let unseen = "campus_id = $1 and kind = 'person' and status = 'active'
             and coalesce(last_seen_at, created_at) < now() - make_interval(days => $2)
             and ($3::uuid[] is null or id = any($3))";
        let total: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where {unseen}",
            self.table("account")
        )))
        .bind(campus.as_uuid())
        .bind(i32::from(days))
        .bind(&among)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let rows = sqlx::query(sql(format!(
            "select id, last_seen_at, created_at from {} where {unseen}
               and (coalesce(last_seen_at, created_at), id) > (coalesce($4::timestamptz, '-infinity'), coalesce($5::uuid, $1))
             order by coalesce(last_seen_at, created_at), id limit $6",
            self.table("account")
        )))
        .bind(campus.as_uuid())
        .bind(i32::from(days))
        .bind(&among)
        .bind(after.map(|(at, _)| at.as_offset_date_time()))
        .bind(after.map(|(_, id)| id))
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut people: Vec<Unseen> = rows
            .iter()
            .map(|row| Unseen {
                account: AccountId::from_uuid(row.get("id")),
                last_seen_at: row
                    .get::<Option<time::OffsetDateTime>, _>("last_seen_at")
                    .map(Timestamp::from_offset_date_time),
                created_at: Timestamp::from_offset_date_time(row.get("created_at")),
            })
            .collect();
        let more = people.len() > limit;
        people.truncate(limit);
        let next = people
            .last()
            .filter(|_| more)
            .map(|p| Cursor::at_instant(p.last_seen_at.unwrap_or(p.created_at), p.account.as_uuid()));
        Ok(UnseenPage { people, next, total })
    }

    /// How many accounts of people were made in each month of a campus, the latest first, with those deleted since and
    /// from the first one to now: a month of its time zone without any is told too.
    ///
    /// # Errors
    ///
    /// `validation` for a cursor of another list, `unavailable` when the database fails.
    pub async fn accounts_by_month(
        &self,
        campus: ScopeId,
        zone: &str,
        (from, to): (Option<Day>, Option<Day>),
        page: &PageRequest,
    ) -> Result<(Vec<MadeInMonth>, Option<Cursor>)> {
        let after = page.after().map(Cursor::day).transpose()?;
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let rows: Vec<(time::Date, i64, i64)> = sqlx::query_as(sql(format!(
            "with made as (
                 select date_trunc('month', created_at at time zone $2) as month, count(*) as made
                 from {} where campus_id = $1 and kind = 'person' group by 1
             ), months as (
                 select m.month, coalesce(made.made, 0) as made,
                        (sum(coalesce(made.made, 0)) over (order by m.month))::bigint as total
                 from generate_series((select min(month) from made), date_trunc('month', now() at time zone $2),
                     interval '1 month') as m (month)
                 left join made on made.month = m.month
             )
             select month::date, made, total from months
             where ($3::date is null or month >= date_trunc('month', $3::date))
               and ($4::date is null or month <= $4) and ($5::date is null or month < $5)
             order by month desc limit $6",
            self.table("account")
        )))
        .bind(campus.as_uuid())
        .bind(zone)
        .bind(from.map(Day::as_date))
        .bind(to.map(Day::as_date))
        .bind(after.map(Day::as_date))
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut months: Vec<MadeInMonth> = rows
            .into_iter()
            .map(|(month, made, total)| MadeInMonth {
                month: Day::from_date(month),
                made,
                total,
            })
            .collect();
        let more = months.len() > limit;
        months.truncate(limit);
        let next = months.last().filter(|_| more).map(|m| Cursor::at_day(m.month));
        Ok((months, next))
    }
}
