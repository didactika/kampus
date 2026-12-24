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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Choosing: a person for themselves while it is open, and whoever runs the course for others at any time. Everybody
//! passes by the same place, where the places of each option are counted under the lock of its row.

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened, Window};
use kampus_common::{Clock, Error, FieldError, Result, SystemClock};
use kampus_events::Publish;
use kampus_module::ServiceContext;
use serde_json::json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::rules::Rules;
use super::{MAX_TOGETHER, person, sql};
use crate::events::{ANSWERED, WITHDRAWN};
use crate::module::NAME;
use crate::permissions::{ANSWER, ANSWERS_MANAGE};
use crate::{Choice, Choices};

impl Choices {
    /// Chooses for oneself: what is given takes the place of what was chosen before, and nothing takes it back. Needs
    /// `activity_choice.answer`.
    ///
    /// # Errors
    ///
    /// Those of opening it; `conflict` (`activity_choice.not_open`, `activity_choice.closed`) out of its dates,
    /// (`activity_choice.answered`) when it may not change, (`activity_choice.option_full`) without places left; and
    /// `validation` (`activity_choice.option_unknown`, `activity_choice.only_one`).
    pub async fn answer(
        &self,
        actor: &Actor,
        id: ModuleId,
        options: &[Uuid],
        services: &ServiceContext,
    ) -> Result<Choice> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access.require(actor, ANSWER, opened.module.scope).await?;
        let me = person(actor).ok_or_else(|| Error::permission_denied("access.denied"))?;
        match opened.values.window(SystemClock.now()) {
            Window::Early => return Err(Error::conflict("activity_choice.not_open")),
            Window::Closed => return Err(Error::conflict("activity_choice.closed")),
            Window::Open | Window::Late => {}
        }
        let rules = Rules::of(&opened.module);
        let options = rules.checked(options)?;
        let mut tx = self.db.begin().await?;
        self.wait_for_in(&mut tx, id, &[me]).await?;
        let had = self.chosen_in(&mut tx, id, me).await?;
        if had != options {
            if !had.is_empty() && !rules.change {
                return Err(Error::conflict("activity_choice.answered"));
            }
            self.take_in(&mut tx, id, &[me], &options).await?;
            self.keep_in(&mut tx, (id, None), &[me], &options).await?;
            if options.is_empty() {
                self.progress.withdraw_submission_in(&mut tx, id, me).await?;
            } else if had.is_empty() {
                self.progress.notify_submission_in(&mut tx, id, me).await?;
            }
            self.tell_in(&mut tx, (&opened, me), &[me], &options).await?;
            tx.commit().await.map_err(kampus_db::classify)?;
        }
        self.found(actor, &opened).await
    }

    /// Chooses for others, at any time and whatever they had; nothing takes away what they chose. Needs
    /// `activity_choice.answers.manage`, and it reaches only the people whose answers the actor may look at.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`; `validation` (`activity_choice.people_invalid`) for nobody or too many,
    /// and (`activity_choice.person_cannot_answer`) for somebody whose answer is not theirs to change or who does not
    /// take part; and those of [`Choices::answer`] for the options.
    pub async fn answer_for(
        &self,
        actor: &Actor,
        id: ModuleId,
        (accounts, options): (&[PrincipalId], &[Uuid]),
        services: &ServiceContext,
    ) -> Result<()> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let scope = opened.module.scope;
        self.access.require(actor, ANSWERS_MANAGE, scope).await?;
        let by = person(actor).ok_or_else(|| Error::permission_denied("access.denied"))?;
        let mut accounts = accounts.to_vec();
        accounts.sort_unstable();
        accounts.dedup();
        if accounts.is_empty() || accounts.len() > MAX_TOGETHER {
            return Err(Error::validation(
                "activity_choice.people_invalid",
                vec![FieldError::new("accounts", "max")],
            )
            .with_param("max", MAX_TOGETHER.to_string()));
        }
        let seen = self
            .activities
            .reviewed(actor, ANSWERS_MANAGE, (opened.course, &opened.module), None)
            .await?;
        let within = |p: &PrincipalId| seen.as_ref().is_none_or(|seen| seen.contains(&p.as_uuid()));
        let mut may = accounts.iter().all(within);
        if may && !options.is_empty() {
            let there = self.courses.taking_part_among(opened.course, &accounts).await?;
            let hold = self.access.holding_among(&accounts, ANSWER, scope).await?;
            may = accounts.iter().all(|p| there.contains_key(p) && hold.contains(p));
        }
        if !may {
            return Err(Error::validation(
                "activity_choice.person_cannot_answer",
                vec![FieldError::new("accounts", "one_of")],
            ));
        }
        let options = Rules::of(&opened.module).checked(options)?;
        let mut tx = self.db.begin().await?;
        self.wait_for_in(&mut tx, id, &accounts).await?;
        self.take_in(&mut tx, id, &accounts, &options).await?;
        self.keep_in(&mut tx, (id, Some(by)), &accounts, &options).await?;
        self.progress
            .set_submitted_in(&mut tx, id, &accounts, !options.is_empty())
            .await?;
        self.tell_in(&mut tx, (&opened, by), &accounts, &options).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Waits for the other changes of what some people chose to end, always in the same order.
    async fn wait_for_in(&self, conn: &mut PgConnection, id: ModuleId, people: &[PrincipalId]) -> Result<()> {
        let keys: Vec<String> = people.iter().map(|p| format!("{NAME}.{id}.{p}")).collect();
        sqlx::query("select pg_advisory_xact_lock(hashtextextended(k, 0)) from unnest($1::text[]) as k")
            .bind(&keys)
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// What a person chose, in the order [`Rules::checked`] gives.
    async fn chosen_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        account: PrincipalId,
    ) -> Result<Vec<Uuid>> {
        sqlx::query_scalar(sql(format!(
            "select option_id from {} where course_module_id = $1 and account_id = $2 order by option_id",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Takes a place in some options for some people: those without a limit are held so that nobody deletes them, and
    /// those with one so that nobody else counts their places meanwhile.
    async fn take_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        people: &[PrincipalId],
        options: &[Uuid],
    ) -> Result<()> {
        if options.is_empty() {
            return Ok(());
        }
        let free: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where course_module_id = $1 and id = any($2) and places is null
             order by id for key share",
            self.table("option")
        )))
        .bind(id.as_uuid())
        .bind(options)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let limited: Vec<(Uuid, i32)> = sqlx::query_as(sql(format!(
            "select id, places from {} where course_module_id = $1 and id = any($2) and places is not null
             order by id for update",
            self.table("option")
        )))
        .bind(id.as_uuid())
        .bind(options)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if free.len() + limited.len() < options.len() {
            return Err(Error::conflict("activity_choice.options_changed"));
        }
        if limited.is_empty() {
            return Ok(());
        }
        let (of, places): (Vec<Uuid>, Vec<i32>) = limited.into_iter().unzip();
        let people: Vec<Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        let asked = i64::try_from(people.len()).unwrap_or(i64::MAX);
        let rows = sqlx::query(sql(format!(
            "select o.id, o.places, count(a.id) as taken, count(a.id) filter (where a.account_id = any($4)) as theirs
             from unnest($2::uuid[], $3::integer[]) as o (id, places)
             left join {} a on a.course_module_id = $1 and a.option_id = o.id
             group by o.id, o.places order by o.id",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(&of)
        .bind(&places)
        .bind(&people)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        for row in &rows {
            let new = asked - row.get::<i64, _>("theirs");
            let places = i64::from(row.get::<i32, _>("places"));
            if new > 0 && row.get::<i64, _>("taken") + new > places {
                return Err(Error::conflict("activity_choice.option_full")
                    .with_param("option", row.get::<Uuid, _>("id").to_string()));
            }
        }
        Ok(())
    }

    /// Leaves some people with some options and no other. One they already had stays as it was.
    async fn keep_in(
        &self,
        conn: &mut PgConnection,
        (id, by): (ModuleId, Option<PrincipalId>),
        people: &[PrincipalId],
        options: &[Uuid],
    ) -> Result<()> {
        let people: Vec<Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        sqlx::query(sql(format!(
            "delete from {} where course_module_id = $1 and account_id = any($2) and option_id <> all($3)",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(&people)
        .bind(options)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if options.is_empty() {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "insert into {} (id, course_module_id, option_id, account_id, by_id)
             select gen_random_uuid(), $1, o.id, p.id, $4 from unnest($2::uuid[]) as p (id), unnest($3::uuid[]) as o (id)
             on conflict (course_module_id, option_id, account_id) do nothing",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(&people)
        .bind(options)
        .bind(by.map(|by| by.as_uuid()))
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Publishes what each of some people has now.
    async fn tell_in(
        &self,
        conn: &mut PgConnection,
        (opened, by): (&Opened, PrincipalId),
        people: &[PrincipalId],
        options: &[Uuid],
    ) -> Result<()> {
        let id = opened.module.id;
        let code = if options.is_empty() { WITHDRAWN } else { ANSWERED };
        let events = people
            .iter()
            .map(|account| {
                let payload =
                    json!({ "module": id, "course": opened.course, "account": account, "options": options });
                let mut event = Publish::new(code, Some(id.as_uuid()), payload);
                event.scope = Some(opened.module.scope.as_uuid());
                event.actor = Some(by.as_uuid());
                event
            })
            .collect();
        self.events.publish_many_in(conn, events).await.map(drop)
    }
}
