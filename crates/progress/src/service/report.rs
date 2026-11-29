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

//! The progress report of a course: for each person progress follows there, where they stand in the course and
//! their state on each course module, a page of people at a time, ordered by person.

use std::collections::HashMap;

use kampus_access::{Actor, PrincipalId};
use kampus_common::Result;
use kampus_courses::CourseId;

use super::{STATE_COLUMNS, state};
use crate::permissions::{TRACKED, VIEW_ALL};
use crate::{ActivityState, Progress, ProgressReport, ProgressRow, sql};

/// The most people a page gives.
const PAGE_LIMIT: i64 = 200;

impl Progress {
    /// A page of the progress report of a course; needs `progress.view_all`. Each person progress follows there
    /// comes with where they stand in the course and their states on the course modules the actor sees, how a
    /// course module ended shown only when the grade it depends on is.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not see, `permission_denied`.
    pub async fn progress_report(
        &self,
        actor: &Actor,
        course: CourseId,
        limit: i64,
        after: Option<PrincipalId>,
    ) -> Result<ProgressReport> {
        let found = self.seen_course(actor, course).await?;
        self.access.require(actor, VIEW_ALL, found.scope).await?;
        let limit = usize::try_from(limit.clamp(1, PAGE_LIMIT)).unwrap_or(1);
        let mut participants = self.courses.participants_of(course).await?;
        participants.sort_by_key(PrincipalId::as_uuid);
        participants.dedup();
        // Only the people of the page, and the first after it, are asked whether progress follows them.
        let mut page = Vec::with_capacity(limit);
        let mut more = false;
        for account in participants
            .into_iter()
            .filter(|p| after.is_none_or(|a| p.as_uuid() > a.as_uuid()))
        {
            if !self
                .access
                .check(&Actor::Principal(account), TRACKED, found.scope)
                .await?
                .allowed
            {
                continue;
            }
            if page.len() == limit {
                more = true;
                break;
            }
            page.push(account);
        }
        let next = if more { page.last().copied() } else { None };
        let mut modules = Vec::new();
        for section in self.courses.sections(actor, course).await? {
            for module in self.activities.modules(actor, section.id).await? {
                modules.push(module.id.as_uuid());
            }
        }
        let accounts: Vec<uuid::Uuid> = page.iter().map(PrincipalId::as_uuid).collect();
        let found_rows = sqlx::query(sql(format!(
            "select {STATE_COLUMNS} from {} where course_module_id = any($1) and account_id = any($2)",
            self.table("activity_state")
        )))
        .bind(&modules)
        .bind(&accounts)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut by_person: HashMap<PrincipalId, Vec<ActivityState>> = HashMap::new();
        for row in &found_rows {
            let found_state = state(row);
            by_person
                .entry(found_state.account)
                .or_default()
                .push(found_state);
        }
        let mut rows = Vec::with_capacity(page.len());
        for account in page {
            let seen = self.seen(actor, course, account).await?;
            let mut states: Vec<ActivityState> = by_person
                .remove(&account)
                .unwrap_or_default()
                .into_iter()
                .map(|s| seen.state(s))
                .collect();
            states.sort_by_key(|s| modules.iter().position(|m| *m == s.course_module.as_uuid()));
            rows.push(ProgressRow {
                progress: seen.progress(self.standing(&found, account, true).await?),
                states,
            });
        }
        Ok(ProgressReport { rows, next })
    }
}
