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

//! What somebody has left to do in their courses: the activities that ask for something and wait for them, what is due
//! first.

use std::collections::HashSet;

use kampus_access::Actor;
use kampus_activities::{Dated, ModuleId};
use kampus_common::{Result, Timestamp};
use kampus_courses::CourseId;
use kampus_module::ServiceContext;

use super::principal;
use crate::{Progress, Unfinished, UnfinishedActivity, sql};

/// Whether something can be done now in a course module: it opened and it did not close.
fn takes(dated: &Dated, now: Timestamp) -> bool {
    let values = &dated.values;
    values.opens_at.is_none_or(|at| at <= now)
        && values.closes_at.is_none_or(|at| at > now)
        && values.cutoff_at.is_none_or(|at| at > now)
}

impl Progress {
    /// What the actor has left to do in some courses where progress follows them: the course modules they may open now
    /// that ask for something and are not done, those due first and then the others in the order of the courses and of
    /// their content; at most as many as asked for, with how many there are. The number of queries does not grow with
    /// how many courses there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn unfinished(
        &self,
        actor: &Actor,
        courses: &[CourseId],
        limit: usize,
        services: &ServiceContext,
    ) -> Result<Unfinished> {
        let Some(account) = principal(actor) else {
            return Ok(Unfinished::default());
        };
        let courses = self.followed_among(actor, courses).await?;
        let modules = self.activities.modules_of_courses(actor, &courses).await?;
        let left: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct r.course_module_id from {} r
             where r.course_module_id = any($1) and not exists (
                 select 1 from {} s where s.course_module_id = r.course_module_id and s.account_id = $2
                 and s.state in ('done', 'done_passed', 'done_failed'))",
            self.table("rule"),
            self.table("activity_state")
        )))
        .bind(modules.iter().map(|(_, m)| m.as_uuid()).collect::<Vec<_>>())
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let left: HashSet<ModuleId> = left.into_iter().map(ModuleId::from_uuid).collect();
        let now = Timestamp::from_offset_date_time(time::OffsetDateTime::now_utc());
        let mut open: Vec<Dated> = self
            .activities
            .openable_among(account, actor, &courses, &left, services)
            .await?
            .into_iter()
            .filter(|dated| takes(dated, now))
            .collect();
        open.sort_by_key(|dated| (dated.values.due_at.is_none(), dated.values.due_at));
        Ok(Unfinished {
            total: u32::try_from(open.len()).unwrap_or(u32::MAX),
            activities: open
                .into_iter()
                .take(limit)
                .map(|dated| UnfinishedActivity {
                    course: dated.course,
                    course_module: dated.module.id,
                    type_code: dated.module.type_code,
                    title: dated.module.title,
                    due_at: dated.values.due_at,
                })
                .collect(),
        })
    }
}
