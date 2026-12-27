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

//! Who is in a course now: the people whoever asks may see in its list who opened something in it a few minutes ago,
//! without those who chose not to be told.

use kampus_access::{Actor, PrincipalId};
use kampus_common::{PageRequest, Result};
use kampus_courses::CourseId;
use kampus_enrol::permissions::ENROLMENT_READ;
use kampus_module::ServiceContext;
use kampus_users::Users;
use serde::Serialize;
use serde_json::json;

use crate::settings::SHOWN_ONLINE;
use crate::{Activities, sql};

/// How long after they opened something a person is still told as being in a course, in minutes.
pub const ONLINE_MINUTES: i32 = 5;

/// Somebody who is in a course now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct OnlinePerson {
    /// Their account.
    pub account: PrincipalId,
    /// The name they show.
    pub name: String,
}

/// Who is in a course now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Online {
    /// Within how many minutes they opened something.
    pub minutes: i32,
    /// How many they are, whoever asks left out.
    pub total: i64,
    /// The first of them by name.
    pub people: Vec<OnlinePerson>,
}

impl Activities {
    /// Who is in a course now, among the people of its list the actor may see, by name and as many as the page asks for:
    /// whoever takes part in it and opened something of it within some minutes. Whoever asks is not told of themselves,
    /// nor of those who chose not to be told. Needs `enrol.enrolment.read`; in separate groups it tells only of the
    /// members of the groups of the actor.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not enter, `permission_denied` without the permission.
    pub async fn online(
        &self,
        actor: &Actor,
        course: CourseId,
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<Online> {
        let seen = self.looked_at(actor, ENROLMENT_READ, course, None).await?;
        let myself = match actor {
            Actor::Principal(person) | Actor::ViewAs(person, _) => Some(person.as_uuid()),
            Actor::Visitor(_) => None,
        };
        let around: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where course_id = $1 and at > now() - make_interval(mins => $2)
             and account_id is distinct from $3 and ($4::uuid[] is null or account_id = any($4))",
            self.table("last_visit")
        )))
        .bind(course.as_uuid())
        .bind(ONLINE_MINUTES)
        .bind(myself)
        .bind(seen)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let around: Vec<PrincipalId> = around.into_iter().map(PrincipalId::from_uuid).collect();
        let users = services.service::<Users>()?;
        let taking = self.courses.taking_part_among(course, &around).await?;
        let apart = users.choosing(SHOWN_ONLINE, &json!(false), &around).await?;
        let lines: Vec<_> = around
            .iter()
            .filter(|person| taking.contains_key(person) && !apart.contains(person))
            .map(|person| (person.as_uuid(), *person))
            .collect();
        let found = users.page_by_name(&lines, None, page).await?;
        Ok(Online {
            minutes: ONLINE_MINUTES,
            total: found.total,
            people: found
                .lines
                .into_iter()
                .map(|line| OnlinePerson {
                    account: PrincipalId::from_uuid(line.key),
                    name: line.name,
                })
                .collect(),
        })
    }
}
