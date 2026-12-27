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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Reports sent by email each week or each month: whoever may read one and take it to a file decides how often and to
//! whom, among those who may too. Only they see what they arranged, and change it or take it away.

use std::collections::BTreeSet;

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, FieldError, PageRequest, Result, Timestamp};
use kampus_customise::settings::customise::time_zone;
use kampus_module::{ReportChoices, ReportDeclaration};
use kampus_tasks::support::cron::Rule;
use serde_json::json;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::export::person;
use super::place::Place;
use super::read::checked;
use crate::permissions::EXPORT;
use crate::{Every, Reader, Reports, Schedule, ScheduleId, sql};

/// How many people receive a report at most.
pub const MOST_READERS: usize = 50;

/// How many reports a person has sent at most, in all the places.
const MOST_SCHEDULES: i64 = 20;

/// How many of those who may read a report a search gives at most.
const FOUND: u32 = 20;

/// The columns of a schedule.
pub(crate) const COLUMNS: &str = "id, scope_id, report, owner_id, choices, every, next_at";

/// What somebody arranges about a report that is sent.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "ReportScheduleBody")]
pub struct Arrangement {
    /// What the report is narrowed by; its period is that of each sending.
    #[serde(default)]
    pub choices: ReportChoices,
    /// How often it is sent.
    pub every: Every,
    /// Who receives it.
    pub people: Vec<PrincipalId>,
}

/// When a report is sent after a moment: at six in the morning of the campus, on Monday or on the first of the month.
pub(crate) fn next_after(every: Every, zone: &str, now: Timestamp) -> Result<Timestamp> {
    let rule = match every {
        Every::Week => "0 6 * * 1",
        Every::Month => "0 6 1 * *",
    };
    let now: jiff::Timestamp = now
        .to_string()
        .parse()
        .map_err(|_| Error::internal("reports.instant_invalid"))?;
    let next = Rule::parse(rule, zone)?.next_after(now)?;
    Timestamp::parse_rfc3339(&next.to_string())
}

/// A schedule, from its row and the people who receive it.
pub(crate) fn schedule(row: &PgRow, people: Vec<Reader>) -> Schedule {
    Schedule {
        id: ScheduleId::from_uuid(row.get("id")),
        report: row.get("report"),
        choices: serde_json::from_value(row.get("choices")).unwrap_or_default(),
        every: Every::from_stored(row.get("every")),
        next_at: Timestamp::from_offset_date_time(row.get("next_at")),
        people,
    }
}

impl Reports {
    /// Those who may read a report in a place and take it to a file, by name: whom it may be sent to.
    ///
    /// # Errors
    ///
    /// Those of [`Reports::arrange`].
    pub async fn readers(
        &self,
        actor: &Actor,
        (scope, code): (ScopeId, &str),
        search: Option<&str>,
    ) -> Result<Vec<Reader>> {
        let (place, declared) = self.arranging(actor, (scope, code), None).await?;
        let readers = self.reading(&place, declared, None).await?;
        let lines: Vec<_> = readers.into_iter().map(|one| (one.as_uuid(), one)).collect();
        let page = PageRequest::new(Some(FOUND), None)?;
        let found = self.users.page_by_name(&lines, search, &page).await?;
        Ok(found
            .lines
            .into_iter()
            .map(|line| Reader {
                account: PrincipalId::from_uuid(line.key),
                name: line.name,
            })
            .collect())
    }

    /// The reports the actor has sent in a place.
    ///
    /// # Errors
    ///
    /// Those of [`Reports::exports`].
    pub async fn schedules(&self, actor: &Actor, scope: ScopeId) -> Result<Vec<Schedule>> {
        if !self.offered(actor, scope).await?.exports {
            return Err(Error::permission_denied("access.denied").with_param("permission", EXPORT));
        }
        self.arranged(person(actor)?, scope, None).await
    }

    /// Arranges that a report is sent; needs the permission of the report and `reports.export` in the place, as
    /// whoever receives it.
    ///
    /// # Errors
    ///
    /// Those of [`Reports::read`], `validation` (`reports.schedule_invalid`) without people, with too many or with
    /// somebody who may not read it, and `conflict` (`reports.too_many_schedules`) with too many arranged.
    pub async fn arrange(
        &self,
        actor: &Actor,
        (scope, code): (ScopeId, &str),
        made: &Arrangement,
    ) -> Result<Schedule> {
        let owner = person(actor)?;
        let (place, declared) = self.arranging(actor, (scope, code), made.choices.group).await?;
        let (choices, people) = self.wanted(&place, declared, made).await?;
        let next = self.next_of(&place, made.every).await?;
        let mut tx = self.db.begin().await?;
        let many: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where owner_id = $1",
            self.table("schedule")
        )))
        .bind(owner.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if many >= MOST_SCHEDULES {
            return Err(
                Error::conflict("reports.too_many_schedules").with_param("most", MOST_SCHEDULES.to_string())
            );
        }
        let id = ScheduleId::generate();
        sqlx::query(sql(format!(
            "insert into {} (id, scope_id, report, owner_id, choices, every, next_at) values ($1, $2, $3, $4, $5, $6, $7)",
            self.table("schedule")
        )))
        .bind(id.as_uuid())
        .bind(scope.as_uuid())
        .bind(declared.code)
        .bind(owner.as_uuid())
        .bind(json!(choices))
        .bind(made.every.as_str())
        .bind(next.as_offset_date_time())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.set_people(&mut tx, id, &people).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.one(owner, scope, id).await
    }

    /// Changes what the actor arranged about a report that is sent.
    ///
    /// # Errors
    ///
    /// Those of [`Reports::arrange`], and `not_found` (`reports.schedule_unknown`) for one that is not theirs.
    pub async fn rearrange(
        &self,
        actor: &Actor,
        (scope, id): (ScopeId, ScheduleId),
        made: &Arrangement,
    ) -> Result<Schedule> {
        let owner = person(actor)?;
        let there = self.one(owner, scope, id).await?;
        let (place, declared) = self
            .arranging(actor, (scope, &there.report), made.choices.group)
            .await?;
        let (choices, people) = self.wanted(&place, declared, made).await?;
        let next = if there.every == made.every {
            there.next_at
        } else {
            self.next_of(&place, made.every).await?
        };
        let mut tx = self.db.begin().await?;
        sqlx::query(sql(format!(
            "update {} set choices = $2, every = $3, next_at = $4 where id = $1",
            self.table("schedule")
        )))
        .bind(id.as_uuid())
        .bind(json!(choices))
        .bind(made.every.as_str())
        .bind(next.as_offset_date_time())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.set_people(&mut tx, id, &people).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.one(owner, scope, id).await
    }

    /// Stops sending a report the actor arranged. The files that were sent stay until their week ends.
    ///
    /// # Errors
    ///
    /// `not_found` (`reports.schedule_unknown`) for one that is not theirs.
    pub async fn stop_sending(&self, actor: &Actor, (scope, id): (ScopeId, ScheduleId)) -> Result<()> {
        let owner = person(actor)?;
        let gone = sqlx::query(sql(format!(
            "delete from {} where id = $1 and scope_id = $2 and owner_id = $3",
            self.table("schedule")
        )))
        .bind(id.as_uuid())
        .bind(scope.as_uuid())
        .bind(owner.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if gone == 0 {
            return Err(Error::not_found("reports.schedule_unknown"));
        }
        Ok(())
    }

    /// The place and the report somebody arranges about, once it is known that they may.
    async fn arranging(
        &self,
        actor: &Actor,
        (scope, code): (ScopeId, &str),
        group: Option<Uuid>,
    ) -> Result<(Place, &'static ReportDeclaration)> {
        person(actor)?;
        let place = self.place(scope).await?;
        let declared = self.declared(code, place.kind())?;
        self.told_of(actor, declared.permission, &place, group).await?;
        self.access.require(actor, EXPORT, scope).await?;
        Ok((place, declared))
    }

    /// Those who may read a report and take it to a file, among some people or among everybody with a role there.
    pub(super) async fn reading(
        &self,
        place: &Place,
        declared: &ReportDeclaration,
        among: Option<&[PrincipalId]>,
    ) -> Result<BTreeSet<PrincipalId>> {
        let people = if let Some(among) = among {
            among.to_vec()
        } else {
            let path = self.access.path_of(place.scope).await?;
            let scopes: Vec<ScopeId> = path.iter().map(|above| above.id).collect();
            self.access.granted_at(&scopes).await?
        };
        let taking = self.access.holding_among(&people, EXPORT, place.scope).await?;
        let taking: Vec<PrincipalId> = taking.into_iter().collect();
        self.access
            .holding_among(&taking, declared.permission, place.scope)
            .await
    }

    /// The choices and the people of an arrangement, checked.
    async fn wanted(
        &self,
        place: &Place,
        declared: &ReportDeclaration,
        made: &Arrangement,
    ) -> Result<(ReportChoices, Vec<PrincipalId>)> {
        let wrong = |reason: &'static str| {
            Error::validation(
                "reports.schedule_invalid",
                vec![FieldError::new("people", reason)],
            )
        };
        let mut choices = checked(declared, &made.choices)?;
        (choices.from, choices.to) = (None, None);
        let people: BTreeSet<PrincipalId> = made.people.iter().copied().collect();
        if people.is_empty() {
            return Err(wrong("required"));
        }
        if people.len() > MOST_READERS {
            return Err(wrong("max_items"));
        }
        let people: Vec<PrincipalId> = people.into_iter().collect();
        let reading = self.reading(place, declared, Some(&people)).await?;
        if reading.len() < people.len() {
            return Err(wrong("may_read"));
        }
        Ok((choices, people))
    }

    /// When a report is sent for the first time.
    pub(crate) async fn next_of(&self, place: &Place, every: Every) -> Result<Timestamp> {
        let zone = time_zone(&self.settings, place.campus).await?;
        next_after(every, &zone, self.clock.now())
    }

    /// Puts the people who receive a report in the place of those who did.
    async fn set_people(
        &self,
        conn: &mut PgConnection,
        id: ScheduleId,
        people: &[PrincipalId],
    ) -> Result<()> {
        let people: Vec<Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        sqlx::query(sql(format!(
            "with gone as (delete from {t} where schedule_id = $1 and account_id <> all($2))
             insert into {t} (schedule_id, account_id) select $1, unnest($2::uuid[]) on conflict do nothing",
            t = self.table("schedule_reader")
        )))
        .bind(id.as_uuid())
        .bind(&people)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)
        .map(drop)
    }

    /// One schedule of somebody in a place.
    async fn one(&self, owner: PrincipalId, scope: ScopeId, id: ScheduleId) -> Result<Schedule> {
        self.arranged(owner, scope, Some(id))
            .await?
            .pop()
            .ok_or_else(|| Error::not_found("reports.schedule_unknown"))
    }

    /// The schedules of somebody in a place, all or one, the next to be sent first.
    async fn arranged(
        &self,
        owner: PrincipalId,
        scope: ScopeId,
        id: Option<ScheduleId>,
    ) -> Result<Vec<Schedule>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS}, array(select r.account_id from {} r where r.schedule_id = s.id) as people
             from {} s where s.owner_id = $1 and s.scope_id = $2 and ($3::uuid is null or s.id = $3)
             order by s.next_at, s.id",
            self.table("schedule_reader"),
            self.table("schedule")
        )))
        .bind(owner.as_uuid())
        .bind(scope.as_uuid())
        .bind(id.map(|id| id.as_uuid()))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let people: BTreeSet<PrincipalId> = rows
            .iter()
            .flat_map(|row| row.get::<Vec<Uuid>, _>("people"))
            .map(PrincipalId::from_uuid)
            .collect();
        let names = self.users.names(&people.into_iter().collect::<Vec<_>>()).await?;
        Ok(rows
            .iter()
            .map(|row| {
                let mut people: Vec<Reader> = row
                    .get::<Vec<Uuid>, _>("people")
                    .into_iter()
                    .map(PrincipalId::from_uuid)
                    .map(|account| Reader {
                        account,
                        name: names.get(&account).cloned().unwrap_or_default(),
                    })
                    .collect();
                people.sort_by(|a, b| (&a.name, a.account).cmp(&(&b.name, b.account)));
                schedule(row, people)
            })
            .collect())
    }
}
