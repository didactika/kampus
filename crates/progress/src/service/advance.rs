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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! How far a person has gone through each of their courses, many courses at once: what a list of courses shows.

use std::collections::{HashMap, HashSet};

use kampus_access::{Actor, ScopeId};
use kampus_common::Result;
use kampus_courses::CourseId;

use super::principal;
use crate::permissions::{TRACKED, VIEW_OWN};
use crate::{CourseAdvance, Progress, sql};

impl Progress {
    /// The courses, among those given and in their order, where progress follows the actor and they may see their own.
    pub(super) async fn followed_among(&self, actor: &Actor, courses: &[CourseId]) -> Result<Vec<CourseId>> {
        let joined = self.courses.joined_among(actor, courses).await?;
        let scopes: Vec<ScopeId> = joined.values().copied().collect();
        let followed = self.access.allowed_among(actor, TRACKED, &scopes).await?;
        let read = self.access.allowed_among(actor, VIEW_OWN, &scopes).await?;
        let asked = |course: &&CourseId| {
            joined
                .get(*course)
                .is_some_and(|scope| followed.contains(scope) && read.contains(scope))
        };
        Ok(courses.iter().filter(asked).copied().collect())
    }

    /// How far the actor has gone through each of some courses, in the order given: of the course modules they see that
    /// ask for something, how many they have done. A course progress does not follow them in, or whose progress they may
    /// not see, is left out. The number of queries does not grow with how many courses there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn my_advances(&self, actor: &Actor, courses: &[CourseId]) -> Result<Vec<CourseAdvance>> {
        let Some(account) = principal(actor) else {
            return Ok(Vec::new());
        };
        let courses = self.followed_among(actor, courses).await?;
        let modules = self.activities.modules_of_courses(actor, &courses).await?;
        let ids: Vec<uuid::Uuid> = modules.iter().map(|(_, m)| m.as_uuid()).collect();
        let counted: HashMap<uuid::Uuid, bool> = sqlx::query_as(sql(format!(
            "select r.course_module_id, coalesce(s.state in ('done', 'done_passed', 'done_failed'), false)
             from (select distinct course_module_id from {} where course_module_id = any($1)) r
             left join {} s on s.course_module_id = r.course_module_id and s.account_id = $2",
            self.table("rule"),
            self.table("activity_state")
        )))
        .bind(&ids)
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .collect();
        let completed: HashSet<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select course_id from {} where course_id = any($1) and account_id = $2 and state = 'completed'",
            self.table("course_state")
        )))
        .bind(courses.iter().map(CourseId::as_uuid).collect::<Vec<_>>())
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .collect();
        let mut tally: HashMap<CourseId, (u32, u32)> = HashMap::new();
        for (course, module) in &modules {
            if let Some(done) = counted.get(&module.as_uuid()) {
                let (dones, total) = tally.entry(*course).or_default();
                *dones += u32::from(*done);
                *total += 1;
            }
        }
        Ok(courses
            .into_iter()
            .map(|course| {
                let (done, total) = tally.get(&course).copied().unwrap_or_default();
                CourseAdvance {
                    course,
                    done,
                    total,
                    completed: completed.contains(&course.as_uuid()),
                }
            })
            .collect())
    }
}
