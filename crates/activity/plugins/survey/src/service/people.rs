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

//! Who answered and who did not, for whoever reads the results: with their names in a survey that has them, and only how
//! many in an anonymous one.

use std::collections::HashMap;

use kampus_access::Actor;
use kampus_activities::{ModuleId, Window};
use kampus_activity::people::Asked;
use kampus_common::{Clock, Error, PageRequest, Result, SystemClock, Timestamp};
use kampus_module::ServiceContext;
use sqlx::Row;
use uuid::Uuid;

use super::{Held, ROSTER, person, sql};
use crate::module::NAME;
use crate::permissions::RESPONSES_MANAGE;
use crate::{Participation, Respondent, Respondents, Surveys};

impl Surveys {
    /// How many people are expected to answer and did, and whether the rest may be reminded. Needs
    /// `activity_survey.responses.view`.
    ///
    /// # Errors
    ///
    /// Those of opening it and of [`Roster::page`](kampus_activity::people::Roster::page).
    pub async fn participation(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<Participation> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let (did, kept) = self.took_part(id).await?;
        let found = ROSTER
            .page(
                actor,
                (&opened, &did),
                &Asked::default(),
                &PageRequest::first(1),
                services,
            )
            .await?;
        let now = SystemClock.now();
        let open = matches!(opened.values.window(now), Window::Open | Window::Late);
        let reminded_at = kept.map(Timestamp::from_offset_date_time);
        let may_remind = open
            && found.took_part < found.expected
            && super::remind::may_again(reminded_at, now)
            && person(actor).is_some()
            && self
                .access
                .check(actor, RESPONSES_MANAGE, opened.module.scope)
                .await?
                .allowed;
        Ok(Participation {
            expected: found.expected,
            answered: found.took_part,
            reminded_at,
            may_remind,
        })
    }

    /// A page of the people of a survey with names, by name: those of a search, of a group, those who answered or did not.
    /// Needs `activity_survey.responses.view`.
    ///
    /// # Errors
    ///
    /// Those of opening it and of [`Roster::page`](kampus_activity::people::Roster::page), and `conflict`
    /// (`activity_survey.anonymous`) for an anonymous one.
    pub async fn respondents(
        &self,
        actor: &Actor,
        id: ModuleId,
        (asked, page): (Asked, &PageRequest),
        services: &ServiceContext,
    ) -> Result<Respondents> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let (did, _) = self.took_part(id).await?;
        let found = ROSTER
            .page(actor, (&opened, &did), &asked, page, services)
            .await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        if self.kept_in(&mut conn, id, Held::Not).await?.anonymous {
            return Err(Error::conflict("activity_survey.anonymous"));
        }
        let accounts: Vec<Uuid> = found.people.iter().map(|p| p.account.as_uuid()).collect();
        let done: HashMap<Uuid, (i32, time::OffsetDateTime)> = sqlx::query(sql(format!(
            "select account_id, times, last_at from {} where course_module_id = $1 and account_id = any($2)",
            self.table("participation")
        )))
        .bind(id.as_uuid())
        .bind(&accounts)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|row| (row.get("account_id"), (row.get("times"), row.get("last_at"))))
        .collect();
        let items = found.people.into_iter().map(|p| {
            let done = done.get(&p.account.as_uuid());
            Respondent {
                account: p.account,
                name: p.name,
                active: p.active,
                times: done.map_or(0, |(times, _)| *times),
                answered_at: done.map(|(_, at)| Timestamp::from_offset_date_time(*at)),
            }
        });
        Ok(Respondents {
            items: items.collect(),
            next: found.next,
            total: found.total,
        })
    }

    /// Who took part in a survey, and when the rest were last reminded.
    pub(super) async fn took_part(&self, id: ModuleId) -> Result<(Vec<Uuid>, Option<time::OffsetDateTime>)> {
        let row = sqlx::query(sql(format!(
            "select s.reminded_at, coalesce((select array_agg(p.account_id) from {} p
                 where p.course_module_id = s.course_module_id), '{{}}') as people
             from {} s where s.course_module_id = $1",
            self.table("participation"),
            self.table("survey")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map_or_else(Default::default, |row| {
            (row.get("people"), row.get("reminded_at"))
        }))
    }
}
