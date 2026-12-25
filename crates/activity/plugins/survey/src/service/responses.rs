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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What was answered at once: read by whoever runs the course, a page at a time, and taken away.

use std::collections::HashMap;

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened};
use kampus_common::{Cursor, Error, PageRequest, Result, Timestamp};
use kampus_courses::GroupId;
use kampus_events::Publish;
use kampus_module::ServiceContext;
use serde_json::json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::{FEWEST, Held, person, sql};
use crate::events::RESPONSE_DELETED;
use crate::module::NAME;
use crate::permissions::{RESPONSES_MANAGE, RESPONSES_VIEW};
use crate::{Answer, Response, Responses, Surveys};

/// Which responses are read.
#[derive(Debug, Clone, Default)]
pub struct Picked {
    /// Those of a group, in a survey with names.
    pub group: Option<GroupId>,
    /// Those of a person, in a survey with names.
    pub account: Option<PrincipalId>,
}

/// A survey whose responses somebody reads.
pub(super) struct Reading {
    /// The survey.
    pub(super) opened: Opened,
    /// Whether nobody can tell whose they are.
    pub(super) anonymous: bool,
    /// The people whose responses they read, or none for everybody's.
    pub(super) people: Option<Vec<Uuid>>,
}

/// Some responses, where the next ones start and how many there are in all.
type Page = (Vec<Response>, Option<Cursor>, i64);

impl Surveys {
    /// A page of the responses, in the order they were given, or in none in an anonymous survey, where those that wait are
    /// only counted. Needs
    /// `activity_survey.responses.view`.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`; and `conflict` in an anonymous survey, for the responses of a group or a
    /// person (`activity_survey.anonymous`) or while there are too few (`activity_survey.too_few`).
    pub async fn responses(
        &self,
        actor: &Actor,
        id: ModuleId,
        (picked, page): (&Picked, &PageRequest),
        services: &ServiceContext,
    ) -> Result<Responses> {
        let reading = self.reading(actor, id, picked, services).await?;
        let limit = i64::from(page.limit());
        let (items, next, total) = self.page_of(&reading, (page.after(), limit)).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        Ok(Responses {
            items,
            next,
            total,
            waiting: self.waiting_in(&mut conn, id).await?,
        })
    }

    /// Takes a response away for good. In a survey with names its person may answer again; in an anonymous one nobody
    /// knows whose it was, so whoever gave it has still answered. Needs `activity_survey.responses.manage`.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`, and `not_found` (`activity_survey.response_not_found`).
    pub async fn delete_response(
        &self,
        actor: &Actor,
        (id, response): (ModuleId, Uuid),
        services: &ServiceContext,
    ) -> Result<()> {
        let gone = || Error::not_found("activity_survey.response_not_found");
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access
            .require(actor, RESPONSES_MANAGE, opened.module.scope)
            .await?;
        let anonymous = self.anonymous(id).await?;
        let theirs = self
            .reviewed(actor, RESPONSES_MANAGE, &opened, (anonymous, None))
            .await?;
        let mut tx = self.db.begin().await?;
        let of: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "delete from {} where id = $1 and course_module_id = $2 and not waiting returning account_id",
            self.table("response")
        )))
        .bind(response)
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(gone)?;
        if let (Some(theirs), Some(of)) = (theirs, of)
            && !theirs.contains(&of)
        {
            return Err(gone());
        }
        if let Some(of) = of {
            self.took_back_in(&mut tx, id, PrincipalId::from_uuid(of)).await?;
        }
        let payload = json!({ "module": id, "course": opened.course, "response": response });
        let mut event = Publish::new(RESPONSE_DELETED, Some(id.as_uuid()), payload);
        event.scope = Some(opened.module.scope.as_uuid());
        event.actor = person(actor).map(|by| by.as_uuid());
        self.events.publish_in(&mut tx, event).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// A survey for somebody who reads its responses.
    pub(super) async fn reading(
        &self,
        actor: &Actor,
        id: ModuleId,
        picked: &Picked,
        services: &ServiceContext,
    ) -> Result<Reading> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let anonymous = self.settled(&opened).await?;
        if anonymous && (picked.group.is_some() || picked.account.is_some()) {
            self.access
                .require(actor, RESPONSES_VIEW, opened.module.scope)
                .await?;
            return Err(Error::conflict("activity_survey.anonymous"));
        }
        let mut people = self
            .reviewed(actor, RESPONSES_VIEW, &opened, (anonymous, picked.group))
            .await?;
        if let Some(account) = picked.account.map(|account| account.as_uuid()) {
            let theirs = people.is_none_or(|people| people.contains(&account));
            people = Some(if theirs { vec![account] } else { Vec::new() });
        }
        if anonymous && !self.enough(id, true, None).await? {
            return Err(Error::conflict("activity_survey.too_few").with_param("fewest", FEWEST.to_string()));
        }
        Ok(Reading {
            opened,
            anonymous,
            people,
        })
    }

    /// Whether a survey is anonymous.
    pub(super) async fn anonymous(&self, id: ModuleId) -> Result<bool> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        Ok(self.kept_in(&mut conn, id, Held::Not).await?.anonymous)
    }

    /// Whether so many people answered, all or some, that what they add up to does not tell what each one did. Those of
    /// nobody that came in were enough when they did, and stay so if one is deleted.
    pub(super) async fn enough(
        &self,
        id: ModuleId,
        anonymous: bool,
        people: Option<&[Uuid]>,
    ) -> Result<bool> {
        sqlx::query_scalar(sql(format!(
            "select count(*) >= $2 from (select distinct account_id from {} where course_module_id = $1 and not waiting
                and ($3::uuid[] is null or account_id = any($3)) limit $2) as enough",
            self.table("response")
        )))
        .bind(id.as_uuid())
        .bind(if anonymous { 1 } else { FEWEST })
        .bind(people)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Some responses from a place on, with their answers and the names of their people.
    pub(super) async fn page_of(&self, reading: &Reading, from: (Option<&Cursor>, i64)) -> Result<Page> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let (mut items, next, total) = self.rows_in(&mut conn, reading, from).await?;
        let ids: Vec<Uuid> = items.iter().map(|r| r.id).collect();
        let mut answers = self.answers_in(&mut conn, &ids).await?;
        drop(conn);
        let accounts: Vec<PrincipalId> = items.iter().filter_map(|r| r.account).collect();
        let names = if accounts.is_empty() {
            HashMap::new()
        } else {
            self.users.names(&accounts).await?
        };
        for response in &mut items {
            response.answers = answers.remove(&response.id).unwrap_or_default();
            response.name = response.account.and_then(|account| names.get(&account).cloned());
        }
        Ok((items, next, total))
    }

    /// Some responses from a place on, without their answers.
    async fn rows_in(
        &self,
        conn: &mut PgConnection,
        reading: &Reading,
        (after, limit): (Option<&Cursor>, i64),
    ) -> Result<Page> {
        let from = after.map(Cursor::instant).transpose()?;
        let rows = sqlx::query(sql(format!(
            "with theirs as (
                select id, account_id, submitted_at, coalesce(submitted_at, to_timestamp(0)) as at,
                       row_number() over (order by coalesce(submitted_at, to_timestamp(0)), id) as number,
                       count(*) over () as total
                from {} where course_module_id = $1 and not waiting and ($2::uuid[] is null or account_id = any($2))
             )
             select id, account_id, submitted_at, at, number, total from theirs
             where $3::timestamptz is null or (at, id) > ($3, $4) order by at, id limit $5",
            self.table("response")
        )))
        .bind(reading.opened.module.id.as_uuid())
        .bind(&reading.people)
        .bind(from.map(|(at, _)| at.as_offset_date_time()))
        .bind(from.map(|(_, id)| id))
        .bind(limit + 1)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let here = usize::try_from(limit).unwrap_or(usize::MAX);
        let next = (rows.len() > here)
            .then(|| rows.get(here.saturating_sub(1)))
            .flatten();
        let next = next.map(|row| {
            let at = Timestamp::from_offset_date_time(row.get("at"));
            Cursor::at_instant(at, row.get("id"))
        });
        let total = rows.first().map_or(0, |row| row.get("total"));
        let items = rows.iter().take(here).map(|row| Response {
            id: row.get("id"),
            number: row.get("number"),
            account: row
                .get::<Option<Uuid>, _>("account_id")
                .map(PrincipalId::from_uuid),
            name: None,
            submitted_at: row
                .get::<Option<time::OffsetDateTime>, _>("submitted_at")
                .map(Timestamp::from_offset_date_time),
            answers: Vec::new(),
        });
        Ok((items.collect(), next, total))
    }

    /// What a person answered the last time, in a survey with names.
    pub(super) async fn last_answers_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        account: PrincipalId,
    ) -> Result<Vec<Answer>> {
        let last: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where course_module_id = $1 and account_id = $2 order by submitted_at desc, id desc limit 1",
            self.table("response")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let Some(last) = last else { return Ok(Vec::new()) };
        Ok(self
            .answers_in(conn, &[last])
            .await?
            .remove(&last)
            .unwrap_or_default())
    }

    /// The answers of some responses, in the order of the questions.
    async fn answers_in(
        &self,
        conn: &mut PgConnection,
        responses: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<Answer>>> {
        let rows = sqlx::query(sql(format!(
            "select a.response_id, a.question_id, max(a.number) as number, max(a.text) as text,
                    coalesce(array_agg(a.option_key) filter (where a.option_key is not null), '{{}}') as options
             from {} a join {} q on q.id = a.question_id where a.response_id = any($1)
             group by a.response_id, a.question_id, q.position order by q.position",
            self.table("answer"),
            self.table("question")
        )))
        .bind(responses)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut answers: HashMap<Uuid, Vec<Answer>> = HashMap::new();
        for row in &rows {
            answers.entry(row.get("response_id")).or_default().push(Answer {
                question: row.get("question_id"),
                options: row.get("options"),
                number: row
                    .get::<Option<rust_decimal::Decimal>, _>("number")
                    .map(|n| n.normalize()),
                text: row.get("text"),
            });
        }
        Ok(answers)
    }

    /// Notes that a response of somebody is gone: with none left, they have not answered.
    async fn took_back_in(&self, conn: &mut PgConnection, id: ModuleId, account: PrincipalId) -> Result<()> {
        let table = self.table("participation");
        let left: Option<i32> = sqlx::query_scalar(sql(format!(
            "update {table} set times = times - 1 where course_module_id = $1 and account_id = $2 returning times"
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if left.is_some_and(|times| times > 0) {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "delete from {table} where course_module_id = $1 and account_id = $2"
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.progress.set_submitted_in(conn, id, &[account], false).await
    }
}
