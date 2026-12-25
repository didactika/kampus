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

//! Answering: what a person writes is kept while they do, and becomes a response when they send it.
//!
//! In an anonymous survey the response is written without its person and without its moment, under an identifier that says
//! nothing, and what they had written is deleted in the same transaction. That they took part is kept apart. It waits
//! there until it comes in with those of others.

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened, Window};
use kampus_common::{Clock, Error, FieldError, Result, SystemClock};
use kampus_events::Publish;
use kampus_module::ServiceContext;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::read::Rules;
use super::rules::{self, MAX_QUESTIONS};
use super::{Held, denied, person, sql};
use crate::events::ANSWERED;
use crate::module::NAME;
use crate::permissions::ANSWER;
use crate::{Answer, Survey, Surveys};

impl Surveys {
    /// Keeps what somebody has written, without sending it. Needs `activity_survey.answer`. Nothing is checked but that it
    /// is of a survey they may answer: it is checked when it is sent.
    ///
    /// # Errors
    ///
    /// Those of opening it; those of [`Surveys::respond`] out of its dates or when they may not answer again; and
    /// `validation` (`activity_survey.answers_invalid`) for more answers than questions there may be.
    pub async fn keep_draft(
        &self,
        actor: &Actor,
        id: ModuleId,
        answers: &[Answer],
        services: &ServiceContext,
    ) -> Result<()> {
        let (opened, me) = self.answering(actor, id, services).await?;
        if answers.len() > MAX_QUESTIONS {
            let fields = vec![FieldError::new("answers", "max")];
            return Err(Error::validation("activity_survey.answers_invalid", fields));
        }
        let mut tx = self.db.begin().await?;
        self.wait_for_in(&mut tx, id, me).await?;
        let kept = self.kept_in(&mut tx, id, Held::Shared).await?;
        self.may_answer_in(&mut tx, (&opened, me), kept.anonymous).await?;
        let known: Vec<Uuid> = self
            .questions_in(&mut tx, id)
            .await?
            .iter()
            .map(|q| q.id)
            .collect();
        let answers: Vec<&Answer> = answers
            .iter()
            .filter(|answer| known.contains(&answer.question) && !answer.is_empty())
            .collect();
        let written = serde_json::to_string(&answers)
            .map_err(|_| Error::internal("activity_survey.draft_invalid"))?
            .replace("\\u0000", "");
        sqlx::query(sql(format!(
            "insert into {} (course_module_id, account_id, answers, saved_at) values ($1, $2, $3::text::jsonb, now())
             on conflict (course_module_id, account_id) do update set answers = excluded.answers, saved_at = now()",
            self.table("draft")
        )))
        .bind(id.as_uuid())
        .bind(me.as_uuid())
        .bind(written)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Sends what somebody answers. Where they may change it, it takes the place of what they had answered. Needs
    /// `activity_survey.answer`.
    ///
    /// # Errors
    ///
    /// Those of opening it; `conflict` (`activity_survey.not_open`, `activity_survey.closed`) out of its dates and
    /// (`activity_survey.answered`) when they may not answer again; and `validation` (`activity_survey.answers_invalid`)
    /// with a field for each question whose answer is missing or is not one.
    pub async fn respond(
        &self,
        actor: &Actor,
        id: ModuleId,
        answers: &[Answer],
        services: &ServiceContext,
    ) -> Result<Survey> {
        let (opened, me) = self.answering(actor, id, services).await?;
        let mut tx = self.db.begin().await?;
        self.wait_for_in(&mut tx, id, me).await?;
        let kept = self.kept_in(&mut tx, id, Held::Shared).await?;
        let times = self.may_answer_in(&mut tx, (&opened, me), kept.anonymous).await?;
        let questions = self.questions_in(&mut tx, id).await?;
        if questions.is_empty() {
            return Err(Error::conflict("activity_survey.not_open"));
        }
        let answers = rules::answered(&questions, answers)?;
        let again = times > 0 && !Rules::of(&opened.module).several;
        if again {
            sqlx::query(sql(format!(
                "delete from {} where course_module_id = $1 and account_id = $2",
                self.table("response")
            )))
            .bind(id.as_uuid())
            .bind(me.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        self.write_response(&mut tx, id, (!kept.anonymous).then_some(me), &answers)
            .await?;
        if times == 0 {
            self.progress.notify_submission_in(&mut tx, id, me).await?;
        }
        let payload = json!({ "module": id, "course": opened.course, "account": me });
        let mut event = Publish::new(ANSWERED, Some(id.as_uuid()), payload);
        event.scope = Some(opened.module.scope.as_uuid());
        event.actor = Some(me.as_uuid());
        self.events.publish_in(&mut tx, event).await?;
        if kept.anonymous {
            self.one_by_one_in(&mut tx, id).await?;
        }
        self.took_part_in(&mut tx, (id, me), (again, kept.anonymous))
            .await?;
        if kept.anonymous {
            self.let_in(&mut tx, id, false).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        self.found(actor, &opened).await
    }

    /// The survey for somebody who answers it now.
    async fn answering(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<(Opened, PrincipalId)> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access.require(actor, ANSWER, opened.module.scope).await?;
        let me = person(actor).ok_or_else(denied)?;
        match opened.values.window(SystemClock.now()) {
            Window::Early => Err(Error::conflict("activity_survey.not_open")),
            Window::Closed => Err(Error::conflict("activity_survey.closed")),
            Window::Open | Window::Late => Ok((opened, me)),
        }
    }

    /// How many times somebody answered, once it is known that they may do it now.
    async fn may_answer_in(
        &self,
        conn: &mut PgConnection,
        (opened, me): (&Opened, PrincipalId),
        anonymous: bool,
    ) -> Result<i32> {
        let times = self.done_in(conn, opened.module.id, me).await?.times;
        let rules = Rules::of(&opened.module);
        if times == 0 || rules.several || (rules.change && !anonymous) {
            Ok(times)
        } else {
            Err(Error::conflict("activity_survey.answered"))
        }
    }

    /// Waits for what else a person sends to the same survey to end.
    async fn wait_for_in(&self, conn: &mut PgConnection, id: ModuleId, person: PrincipalId) -> Result<()> {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("{NAME}.{id}.{person}"))
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// Writes a response with its answers, of somebody, or of nobody and waiting for others.
    async fn write_response(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        account: Option<PrincipalId>,
        answers: &[Answer],
    ) -> Result<()> {
        let rows: Vec<Value> = answers
            .iter()
            .flat_map(|answer| {
                let row = |option: Option<&Uuid>| {
                    json!({ "question": answer.question, "option": option, "number": answer.number, "text": answer.text })
                };
                if answer.options.is_empty() {
                    vec![row(None)]
                } else {
                    answer.options.iter().map(|option| row(Some(option))).collect()
                }
            })
            .collect();
        sqlx::query(sql(format!(
            "with response as (
                insert into {} (id, course_module_id, account_id, submitted_at, waiting)
                values (gen_random_uuid(), $1, $2, case when $2::uuid is null then null else now() end, $2::uuid is null)
                returning id
             )
             insert into {} (id, response_id, question_id, option_key, number, text)
             select gen_random_uuid(), r.id, w.question, w.option, w.number, w.text
             from response r, jsonb_to_recordset($3)
                as w (question uuid, option uuid, number numeric, text text)",
            self.table("response"),
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(account.map(|a| a.as_uuid()))
        .bind(Value::Array(rows))
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Notes that somebody took part, once more unless they only changed what they had answered, and lets go what they
    /// had written.
    async fn took_part_in(
        &self,
        conn: &mut PgConnection,
        (id, account): (ModuleId, PrincipalId),
        (again, waits): (bool, bool),
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {} as p (id, course_module_id, account_id, times, last_at, waiting)
             values (gen_random_uuid(), $1, $2, 1, now(), $4)
             on conflict (course_module_id, account_id) do update
                set times = p.times + $3, last_at = now(), waiting = p.waiting or excluded.waiting",
            self.table("participation")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .bind(i32::from(!again))
        .bind(waits)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "delete from {} where course_module_id = $1 and account_id = $2",
            self.table("draft")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
