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

use std::collections::{BTreeSet, HashMap, HashSet};

use kampus_access::{Actor, PrincipalId};
use kampus_common::{PageRequest, Result};
use kampus_courses::CourseId;

use super::read::in_order;
use super::{STATE_COLUMNS, state};
use crate::permissions::VIEW_ALL;
use crate::{ActivityState, Progress, ProgressReport, ProgressRow, ReportFilter, sql};

impl Progress {
    /// The people with something kept about them in a course: where they stand in it, or a state on one of its course
    /// modules.
    async fn with_progress(&self, course: CourseId, modules: &[uuid::Uuid]) -> Result<Vec<PrincipalId>> {
        let found: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where course_id = $1
             union select account_id from {} where course_module_id = any($2)",
            self.table("course_state"),
            self.table("activity_state")
        )))
        .bind(course.as_uuid())
        .bind(modules)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// The people, among those given, who completed a course.
    async fn completed_among(
        &self,
        course: CourseId,
        people: &[PrincipalId],
    ) -> Result<HashSet<PrincipalId>> {
        let found: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where course_id = $1 and account_id = any($2) and state = 'completed'",
            self.table("course_state")
        )))
        .bind(course.as_uuid())
        .bind(people.iter().map(PrincipalId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// A page of the progress report of a course in the order of the names of the people, found by words of those names;
    /// needs `progress.view_all`. It has everyone progress follows there and those who no longer take part and keep
    /// their progress, each with where they stand in the course and their states on the course modules the actor sees,
    /// how a course module ended shown only when the grade it depends on is. In separate groups, without
    /// `courses.groups.access_all`, it has only the members of the groups of the actor.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not see, `permission_denied`, `validation` (`common.page_invalid`) for a
    /// cursor of another list.
    pub async fn progress_report(
        &self,
        actor: &Actor,
        course: CourseId,
        filter: &ReportFilter,
        page: &PageRequest,
    ) -> Result<ProgressReport> {
        let found = self.seen_course(actor, course).await?;
        self.access.require(actor, VIEW_ALL, found.scope).await?;
        let modules: Vec<uuid::Uuid> = self
            .activities
            .course_modules(actor, course)
            .await?
            .iter()
            .map(|m| m.id.as_uuid())
            .collect();
        let tracked: BTreeSet<PrincipalId> = self.tracked(&found).await?.into_iter().collect();
        let mut people: Vec<PrincipalId> = Vec::new();
        if filter.active != Some(false) {
            people.extend(&tracked);
        }
        if filter.active != Some(true) {
            let taking_part: HashSet<PrincipalId> =
                self.courses.participants_of(course).await?.into_iter().collect();
            let kept = self.with_progress(course, &modules).await?;
            people.extend(kept.into_iter().filter(|p| !taking_part.contains(p)));
        }
        if let Some(kept) = self.activities.kept_to(actor, course, found.scope).await? {
            people.retain(|p| kept.contains(p));
        }
        if let Some(wanted) = filter.completed {
            let completed = self.completed_among(course, &people).await?;
            people.retain(|p| completed.contains(p) == wanted);
        }
        let lines: Vec<_> = people.iter().map(|p| (p.as_uuid(), *p)).collect();
        let named = self
            .users
            .page_by_name(&lines, filter.search.as_deref(), page)
            .await?;
        let accounts: Vec<PrincipalId> = named
            .lines
            .iter()
            .map(|line| PrincipalId::from_uuid(line.key))
            .collect();
        let mut states = self.states_of(&modules, &accounts).await?;
        let rows = self
            .standings(actor, &found, &accounts, &tracked)
            .await?
            .into_iter()
            .zip(named.lines)
            .map(|((progress, seen), line)| {
                let mut states: Vec<ActivityState> = states
                    .remove(&progress.account)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|s| seen.state(s))
                    .collect();
                in_order(&modules, &mut states);
                ProgressRow {
                    active: tracked.contains(&progress.account),
                    name: line.name,
                    progress,
                    states,
                }
            })
            .collect();
        Ok(ProgressReport {
            rows,
            next: named.next,
            total: named.total,
        })
    }

    /// The states of some people on some course modules, by person.
    async fn states_of(
        &self,
        modules: &[uuid::Uuid],
        people: &[PrincipalId],
    ) -> Result<HashMap<PrincipalId, Vec<ActivityState>>> {
        let rows = sqlx::query(sql(format!(
            "select {STATE_COLUMNS} from {} where course_module_id = any($1) and account_id = any($2)",
            self.table("activity_state")
        )))
        .bind(modules)
        .bind(people.iter().map(PrincipalId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut by_person: HashMap<PrincipalId, Vec<ActivityState>> = HashMap::new();
        for found in rows.iter().map(state) {
            by_person.entry(found.account).or_default().push(found);
        }
        Ok(by_person)
    }
}
