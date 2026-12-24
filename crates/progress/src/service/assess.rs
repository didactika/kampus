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

//! Where people stand against what a course requires: the people it follows are its active participants who hold
//! `progress.tracked`, and each criterion is asked about all of them at once, so a page of people costs as many
//! queries as criteria, not as people.

use std::collections::{BTreeSet, HashMap, HashSet};

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Cursor, Error, FieldError, Page, PageRequest, Result, Timestamp};
use kampus_courses::{Course, CourseId};
use sqlx::Row;

use super::principal;
use super::visibility::Seen;
use crate::permissions::{TRACKED, VIEW_ALL, VIEW_OWN};
use crate::{CourseProgress, Criterion, CriterionState, Progress, sql};

/// Where some people stand against the criteria of a course.
pub(super) struct Assessment {
    /// `all` of the criteria, or `any` of them.
    aggregation: String,
    /// Each criterion with the people who meet it now.
    criteria: Vec<(uuid::Uuid, Criterion, HashSet<PrincipalId>)>,
}

impl Assessment {
    /// Whether a person meets the course: a course without criteria is met by nobody.
    pub(super) fn met(&self, account: PrincipalId) -> bool {
        let mut met = self
            .criteria
            .iter()
            .map(|(_, _, people)| people.contains(&account));
        if self.aggregation == "any" {
            met.any(|m| m)
        } else {
            !self.criteria.is_empty() && met.all(|m| m)
        }
    }

    /// Each criterion with whether a person meets it.
    fn states(&self, account: PrincipalId) -> Vec<CriterionState> {
        self.criteria
            .iter()
            .map(|(id, criterion, people)| CriterionState {
                id: *id,
                criterion: criterion.clone(),
                met: people.contains(&account),
                hidden: false,
            })
            .collect()
    }
}

impl Progress {
    /// The people progress follows in a course: its active participants who hold `progress.tracked` there, in the
    /// order of their ids.
    ///
    /// # Errors
    ///
    /// `unavailable` when the participants cannot be read.
    pub async fn tracked(&self, course: &Course) -> Result<Vec<PrincipalId>> {
        let participants = self.courses.participants_of(course.id).await?;
        let followed = self
            .access
            .holding_among(&participants, TRACKED, course.scope)
            .await?;
        Ok(followed.into_iter().collect())
    }

    /// The people, among those given, that progress follows in a course.
    pub(super) async fn tracked_among(
        &self,
        course: &Course,
        accounts: &[PrincipalId],
    ) -> Result<BTreeSet<PrincipalId>> {
        let taking_part: Vec<PrincipalId> = self
            .courses
            .taking_part_among(course.id, accounts)
            .await?
            .into_keys()
            .collect();
        self.access
            .holding_among(&taking_part, TRACKED, course.scope)
            .await
    }

    /// Whether a course follows one person.
    pub(crate) async fn tracked_one(&self, course: &Course, account: PrincipalId) -> Result<bool> {
        Ok(!self.tracked_among(course, &[account]).await?.is_empty())
    }

    /// The people, among those given, that a query about a target finds.
    async fn found_among(
        &self,
        query: String,
        target: uuid::Uuid,
        accounts: &[uuid::Uuid],
    ) -> Result<HashSet<PrincipalId>> {
        let found: Vec<uuid::Uuid> = sqlx::query_scalar(sql(query))
            .bind(target)
            .bind(accounts)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
        Ok(found.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// The people, among those given, who meet one criterion now.
    async fn meeting(
        &self,
        course: &Course,
        id: uuid::Uuid,
        criterion: &Criterion,
        accounts: &[PrincipalId],
    ) -> Result<HashSet<PrincipalId>> {
        let now = Timestamp::from_offset_date_time(time::OffsetDateTime::now_utc());
        let ids: Vec<uuid::Uuid> = accounts.iter().map(PrincipalId::as_uuid).collect();
        match criterion {
            Criterion::Activity { module, required } => {
                let states = if required == "passed" {
                    "'done_passed'"
                } else {
                    "'done', 'done_passed', 'done_failed'"
                };
                self.found_among(
                    format!(
                        "select account_id from {} where course_module_id = $1 and account_id = any($2)
                         and state in ({states})",
                        self.table("activity_state")
                    ),
                    module.as_uuid(),
                    &ids,
                )
                .await
            }
            Criterion::Grade { record, min_percent } => Ok(self
                .records
                .grade_shares(*record, accounts)
                .await?
                .into_iter()
                .filter(|(_, share)| share >= min_percent)
                .map(|(account, _)| account)
                .collect()),
            Criterion::Date { on_or_after } => Ok(if now >= *on_or_after {
                accounts.iter().copied().collect()
            } else {
                HashSet::new()
            }),
            Criterion::Duration { enrolled_days } => {
                let enough = time::Duration::days(i64::from(*enrolled_days));
                Ok(self
                    .courses
                    .taking_part_among(course.id, accounts)
                    .await?
                    .into_iter()
                    .filter(|(_, since)| {
                        since.is_some_and(|since| {
                            since.as_offset_date_time() + enough <= now.as_offset_date_time()
                        })
                    })
                    .map(|(account, _)| account)
                    .collect())
            }
            Criterion::RoleApproval { .. } => {
                self.found_among(
                    format!(
                        "select account_id from {} where criterion_id = $1 and account_id = any($2)",
                        self.table("approval")
                    ),
                    id,
                    &ids,
                )
                .await
            }
            Criterion::Course { course: other } => {
                self.found_among(
                    format!(
                        "select account_id from {} where course_id = $1 and account_id = any($2)
                         and state = 'completed'",
                        self.table("course_state")
                    ),
                    other.as_uuid(),
                    &ids,
                )
                .await
            }
        }
    }

    /// Where some people stand against each criterion of a course.
    pub(super) async fn assess(&self, course: &Course, accounts: &[PrincipalId]) -> Result<Assessment> {
        let (aggregation, _) = self.setting(course.id).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let stored = self.criteria_in(&mut conn, course.id).await?;
        drop(conn);
        let mut criteria = Vec::with_capacity(stored.len());
        for (id, criterion) in stored {
            let met = self.meeting(course, id, &criterion, accounts).await?;
            criteria.push((id, criterion, met));
        }
        Ok(Assessment {
            aggregation,
            criteria,
        })
    }

    /// The progress of a person in a course: their own with `progress.view_own`, anyone's with
    /// `progress.view_all`.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`.
    pub async fn course_progress(
        &self,
        actor: &Actor,
        course: CourseId,
        account: PrincipalId,
    ) -> Result<CourseProgress> {
        let found = self.seen_course(actor, course).await?;
        let own = principal(actor) == Some(account);
        let permission = if own { VIEW_OWN } else { VIEW_ALL };
        if !self.access.check(actor, permission, found.scope).await?.allowed
            && !self.access.check(actor, VIEW_ALL, found.scope).await?.allowed
        {
            return Err(Error::permission_denied("access.denied").with_param("permission", permission));
        }
        let tracked = self.tracked_among(&found, &[account]).await?;
        self.standings(actor, &found, &[account], &tracked)
            .await?
            .pop()
            .map(|(standing, _)| standing)
            .ok_or_else(|| Error::internal("progress.standing_missing"))
    }

    /// Where each of some people stands in a course already checked, in the order given, as the actor may see it, with
    /// what of their grades the actor does not see.
    pub(super) async fn standings(
        &self,
        actor: &Actor,
        found: &Course,
        accounts: &[PrincipalId],
        tracked: &BTreeSet<PrincipalId>,
    ) -> Result<Vec<(CourseProgress, Seen)>> {
        let ids: Vec<uuid::Uuid> = accounts.iter().map(PrincipalId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select account_id, state, completed_at from {} where course_id = $1 and account_id = any($2)",
            self.table("course_state")
        )))
        .bind(found.id.as_uuid())
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let stored: HashMap<uuid::Uuid, _> = rows.iter().map(|r| (r.get("account_id"), r)).collect();
        let assessment = self.assess(found, accounts).await?;
        let mut seen = self.seen(actor, found.id, accounts).await?;
        Ok(accounts
            .iter()
            .map(|account| {
                let row = stored.get(&account.as_uuid());
                let standing = CourseProgress {
                    course: found.id,
                    account: *account,
                    state: match row {
                        Some(r) => r.get("state"),
                        None if tracked.contains(account) => "in_progress".to_owned(),
                        None => "not_tracked".to_owned(),
                    },
                    completed_at: row.and_then(|r| {
                        r.get::<Option<time::OffsetDateTime>, _>("completed_at")
                            .map(Timestamp::from_offset_date_time)
                    }),
                    criteria: assessment.states(*account),
                };
                let seen = seen.remove(account).unwrap_or_default();
                (seen.progress(standing), seen)
            })
            .collect())
    }

    /// A page of the progress of everyone a course follows, in the order of their identifiers; needs
    /// `progress.view_all`.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation` (`common.page_invalid`) for a cursor of another list.
    pub async fn course_report(
        &self,
        actor: &Actor,
        course: CourseId,
        page: &PageRequest,
    ) -> Result<Page<CourseProgress>> {
        let after = page
            .after()
            .map(|cursor| uuid::Uuid::from_slice(cursor.as_bytes()).map(PrincipalId::from_uuid))
            .transpose()
            .map_err(|_| {
                Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")])
            })?;
        let found = self.seen_course(actor, course).await?;
        self.access.require(actor, VIEW_ALL, found.scope).await?;
        let mut people = self.tracked(&found).await?;
        people.retain(|p| after.is_none_or(|after| *p > after));
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let more = people.len() > limit;
        people.truncate(limit);
        let next = people
            .last()
            .filter(|_| more)
            .map(|p| Cursor::from_bytes(p.as_uuid().as_bytes().to_vec()));
        let tracked: BTreeSet<PrincipalId> = people.iter().copied().collect();
        let standings = self.standings(actor, &found, &people, &tracked).await?;
        Ok(Page {
            items: standings.into_iter().map(|(standing, _)| standing).collect(),
            next,
        })
    }
}
