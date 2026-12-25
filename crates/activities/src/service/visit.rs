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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Visits: who opened a course and its activities, and when. There is one line for each person, place and day of the
//! campus, with the first and the last time and how many, and one with the last time each person was in each course. A
//! guest leaves none, and whoever looks at the visits of others sees those of the people they may look at.

use std::collections::{BTreeMap, HashMap, HashSet};

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::{CourseId, Entrance};
use kampus_customise::settings::customise::time_zone;
use kampus_settings::Settings;
use serde::Serialize;
use sqlx::Row;

use crate::permissions::VISITS_VIEW;
use crate::settings::VISIT_RETENTION;
use crate::{Activities, Module, ModuleId, module, sql};

/// The step of the schema that brought the visits, so when it ran is since when they are counted.
const VISITS_STEP: i32 = 7;

/// How many days one statement of the purge takes at most.
const PURGE_BATCH: i64 = 5_000;

/// The last time a person was in a course.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct LastVisit {
    /// The person.
    pub account: PrincipalId,
    /// When.
    pub at: Timestamp,
}

/// The last visits of some people to a course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct LastVisits {
    /// Since when visits are counted: of whoever is not here, nothing is known before it.
    pub since: Timestamp,
    /// The last visit of each of them who has any.
    pub visits: Vec<LastVisit>,
}

impl Activities {
    /// The actor opens a course they take part in or run. A guest leaves no trace of it.
    ///
    /// # Errors
    ///
    /// `permission_denied` for a visitor and for whoever sees the campus as another role, `not_found` for a course the actor does not enter.
    pub async fn visit_course(&self, actor: &Actor, course: CourseId) -> Result<()> {
        let Actor::Principal(person) = actor else {
            return Err(Error::permission_denied("access.denied"));
        };
        let scope = self.courses.course(course).await?.scope;
        match self.courses.entrance(actor, scope).await? {
            None => Err(Error::not_found("courses.course_not_found")),
            Some(Entrance::Guest) => Ok(()),
            Some(Entrance::Member) => self.note_visit(course, None, *person).await,
        }
    }

    /// The scope of a course, for the permission checked before its visits are read.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course.
    pub async fn course_scope(&self, course: CourseId) -> Result<ScopeId> {
        Ok(self.courses.course(course).await?.scope)
    }

    /// Notes that a person opened a course or one of its course modules, for a module that already checked that they
    /// may. Opened again within a minute it is the same visit, so reading a page again writes nothing.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn note_visit(
        &self,
        course: CourseId,
        opened: Option<ModuleId>,
        person: PrincipalId,
    ) -> Result<()> {
        let scope = self.courses.course(course).await?.scope;
        let zone = time_zone(&self.settings(), scope).await?;
        sqlx::query(sql(format!(
            "with last as (
                 insert into {} as l (course_id, account_id, at) values ($2, $4, now())
                 on conflict (course_id, account_id) do update set at = excluded.at
                 where l.at < excluded.at - interval '1 minute'
             )
             insert into {} as v (id, course_id, course_module_id, account_id, day, first_at, last_at, times)
             values ($1, $2, $3, $4, (now() at time zone $5)::date, now(), now(), 1)
             on conflict (course_id, account_id, day, course_module_id)
             do update set last_at = excluded.last_at, times = v.times + 1
             where v.last_at < excluded.last_at - interval '1 minute'",
            self.table("last_visit"),
            self.table("visit")
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(course.as_uuid())
        .bind(opened.map(|m| m.as_uuid()))
        .bind(person.as_uuid())
        .bind(zone)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map(drop)
    }

    /// As [`Activities::note_visit`], for a course module the caller has read.
    ///
    /// # Errors
    ///
    /// As [`Activities::note_visit`].
    pub async fn visited(&self, opened: &Module, person: PrincipalId) -> Result<()> {
        let course = self.courses.section(opened.section).await?.course;
        self.note_visit(course, Some(opened.id), person).await
    }

    /// Since when the visits of this installation are counted.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn visits_since(&self) -> Result<Timestamp> {
        self.db
            .applied_at(module::NAME, VISITS_STEP)
            .await?
            .ok_or_else(|| Error::internal("activities.visits_not_installed"))
    }

    /// Since when the visits of a campus are kept: since they are counted, or since the days it keeps them when that is
    /// later.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn visits_kept_since(&self, campus: ScopeId) -> Result<Timestamp> {
        let counted = self.visits_since().await?;
        let days = self.visit_retention_days(campus).await?;
        if days == 0 {
            return Ok(counted);
        }
        let oldest = time::OffsetDateTime::now_utc() - time::Duration::days(days);
        Ok(counted.max(Timestamp::from_offset_date_time(oldest)))
    }

    /// Those among some people who opened a course module, with when they last did, for a module that already decided
    /// whom the caller may look at.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn openers(
        &self,
        module: ModuleId,
        among: &[uuid::Uuid],
    ) -> Result<HashMap<uuid::Uuid, Timestamp>> {
        let rows: Vec<(uuid::Uuid, time::OffsetDateTime)> = sqlx::query_as(sql(format!(
            "select p.id, v.last_at from unnest($2::uuid[]) as p (id) cross join lateral (
                 select last_at from {} where course_module_id = $1 and account_id = p.id order by day desc limit 1
             ) v",
            self.table("visit")
        )))
        .bind(module.as_uuid())
        .bind(among)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .into_iter()
            .map(|(person, at)| (person, Timestamp::from_offset_date_time(at)))
            .collect())
    }

    /// Those among some people who opened a course module, for a module that already decided whom the caller may look
    /// at. It reads the key of the visits and none of them, so it is asked of a whole course.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn opened_by(&self, module: ModuleId, among: &[uuid::Uuid]) -> Result<HashSet<uuid::Uuid>> {
        let found: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select p.id from unnest($2::uuid[]) as p (id) where exists (
                 select 1 from {} v where v.course_module_id = $1 and v.account_id = p.id
             )",
            self.table("visit")
        )))
        .bind(module.as_uuid())
        .bind(among)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found.into_iter().collect())
    }

    /// The last time each of some people was in a course; needs `activities.visits.view` there, and in separate groups
    /// it tells only of the members of the groups of whoever asks.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not enter, `permission_denied` without the permission.
    pub async fn last_visits(
        &self,
        actor: &Actor,
        course: CourseId,
        people: &[PrincipalId],
    ) -> Result<LastVisits> {
        let seen = self.looked_at(actor, VISITS_VIEW, course, None).await?;
        let rows = sqlx::query(sql(format!(
            "select account_id, at from {} where course_id = $1 and account_id = any($2)
             and ($3::uuid[] is null or account_id = any($3)) order by account_id",
            self.table("last_visit")
        )))
        .bind(course.as_uuid())
        .bind(people.iter().map(PrincipalId::as_uuid).collect::<Vec<_>>())
        .bind(seen)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(LastVisits {
            since: self.visits_since().await?,
            visits: rows
                .iter()
                .map(|r| LastVisit {
                    account: PrincipalId::from_uuid(r.get("account_id")),
                    at: Timestamp::from_offset_date_time(r.get("at")),
                })
                .collect(),
        })
    }

    /// Removes the visits older than the campus of each course keeps, a few at a time; returns how many. The last time a
    /// person was in a course stays as long as they take part in it, and goes with the others once they do not.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; what was removed before stays removed.
    pub async fn purge_visits(&self) -> Result<u64> {
        let courses: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct course_id from {}",
            self.table("last_visit")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let courses: Vec<CourseId> = courses.into_iter().map(CourseId::from_uuid).collect();
        let mut kept: BTreeMap<ScopeId, i64> = BTreeMap::new();
        let mut removed = 0;
        for course in self.courses.courses_among(&courses).await? {
            let campus = course.campus;
            let days = if let Some(days) = kept.get(&campus) {
                *days
            } else {
                let days = self.visit_retention_days(campus).await?;
                kept.insert(campus, days);
                days
            };
            if days > 0 {
                removed += self.purge_visits_of(course.id, days).await?;
                self.forget_who_left(course.id, days).await?;
            }
        }
        Ok(removed)
    }

    /// Removes the visits to a course older than some days.
    async fn purge_visits_of(&self, course: CourseId, days: i64) -> Result<u64> {
        let mut removed = 0;
        loop {
            let gone = sqlx::query(sql(format!(
                "delete from {t} where id in (select id from {t} where course_id = $1
                     and last_at < now() - make_interval(days => $2::integer) order by last_at limit $3)",
                t = self.table("visit")
            )))
            .bind(course.as_uuid())
            .bind(days)
            .bind(PURGE_BATCH)
            .execute(self.db.pool())
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            removed += gone;
            if gone < PURGE_BATCH.unsigned_abs() {
                return Ok(removed);
            }
        }
    }

    /// Removes the last time in a course, older than some days, of whoever no longer takes part in it.
    async fn forget_who_left(&self, course: CourseId, days: i64) -> Result<()> {
        let old: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where course_id = $1 and at < now() - make_interval(days => $2::integer)",
            self.table("last_visit")
        )))
        .bind(course.as_uuid())
        .bind(days)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let people: Vec<PrincipalId> = old.into_iter().map(PrincipalId::from_uuid).collect();
        let staying = self.courses.taking_part_among(course, &people).await?;
        let left: Vec<uuid::Uuid> = people
            .iter()
            .filter(|person| !staying.contains_key(person))
            .map(PrincipalId::as_uuid)
            .collect();
        if left.is_empty() {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "delete from {} where course_id = $1 and account_id = any($3)
             and at < now() - make_interval(days => $2::integer)",
            self.table("last_visit")
        )))
        .bind(course.as_uuid())
        .bind(days)
        .bind(&left)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map(drop)
    }

    /// How many days a campus keeps visits; 0 keeps them.
    async fn visit_retention_days(&self, campus: ScopeId) -> Result<i64> {
        let found = self.settings().resolve(VISIT_RETENTION, campus).await?;
        Ok(found.value.as_i64().unwrap_or(0))
    }

    /// The settings of the scopes.
    fn settings(&self) -> Settings {
        Settings::new(self.db.clone(), self.access.clone())
    }
}
