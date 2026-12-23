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
// @package   kampus-records
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Reading grades: one with its history, those of a person, and the grader report of a course, a page of people at a
//! time, each showing what the reader may see.

use std::collections::{HashMap, HashSet};

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, Result};
use kampus_courses::CourseId;
use serde::Serialize;

use super::{entry, grade};
use crate::permissions::VIEW_ALL;
use crate::{Entry, Grade, RecordId, Records, sql};

/// The grades a person has in a course that a reader may not see: by grade record, and by the course module each
/// one ends. A record on which the person has no grade hides nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HiddenGrades {
    /// The grade records whose grade of the person the reader does not see.
    pub records: HashSet<RecordId>,
    /// The course modules those grade records end.
    pub modules: HashSet<kampus_activities::ModuleId>,
}

/// The most people in a page of a report.
const PAGE_LIMIT: i64 = 200;

/// A grade with the entries that made it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Detail {
    /// The grade.
    pub grade: Grade,
    /// Its history, oldest first.
    pub entries: Vec<Entry>,
}

/// The grades of one person in a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ReportRow {
    /// The person.
    pub account: PrincipalId,
    /// Whether they take part in the course now; the grades of those who left stay, out of the report
    /// unless asked for.
    pub active: bool,
    /// Their grades, those the viewer may see.
    pub grades: Vec<Grade>,
}

/// A page of the grader report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Report {
    /// The people of the page, in the order of their ids.
    pub rows: Vec<ReportRow>,
    /// Where the next page starts, when there is one.
    pub next: Option<PrincipalId>,
}

impl Records {
    /// The grades of some people in a course, all of them.
    async fn grades_in_course(&self, course: CourseId, accounts: &[uuid::Uuid]) -> Result<Vec<Grade>> {
        let rows = sqlx::query(sql(format!(
            "select g.record_id, g.account_id, g.raw, g.\"final\", g.\"text\", g.overridden, g.excluded,
             g.hidden_until, g.locked_at, g.version from {} g join {} r on r.id = g.record_id
             where r.course_id = $1 and g.account_id = any($2) order by g.account_id, r.sort_key, g.record_id",
            self.table("grade"),
            self.table("record")
        )))
        .bind(course.as_uuid())
        .bind(accounts)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(grade).collect())
    }

    /// One grade with its entries, as the actor may see it: their own when it is shown, anyone's with
    /// `records.view_all`, hidden ones only with `records.view_hidden`.
    ///
    /// # Errors
    ///
    /// `not_found` (`records.grade_not_found`) for a grade that does not exist or that the actor may not see.
    pub async fn grade_detail(
        &self,
        actor: &Actor,
        record: RecordId,
        account: PrincipalId,
    ) -> Result<Detail> {
        let stored = self.stored_record(record).await?;
        let course = self.courses.course(stored.course).await?;
        self.require_view(actor, &course).await?;
        let viewer = self.viewer(actor, &course).await?;
        let all = self.grades_in_course(course.id, &[account.as_uuid()]).await?;
        let found = self
            .visible_grades(&viewer, course.id, all)
            .await?
            .into_iter()
            .find(|g| g.record == record)
            .ok_or_else(|| Error::not_found("records.grade_not_found"))?;
        let rows = sqlx::query(sql(format!(
            "select id, record_id, account_id, raw, \"text\", feedback, source, actor, \"at\" from {}
             where record_id = $1 and account_id = $2 order by \"at\", id",
            self.table("entry")
        )))
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(Detail {
            grade: found,
            entries: rows.iter().map(entry).collect(),
        })
    }

    /// The grades each of some people has in a course that the actor may not see, for modules that tell what a grade
    /// decides and must keep quiet about what is hidden: someone who may read no grades there sees none of them.
    /// Someone from whom nothing is hidden is left out.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course, `unavailable` when the database fails.
    pub async fn hidden_grades(
        &self,
        actor: &Actor,
        course: CourseId,
        accounts: &[PrincipalId],
    ) -> Result<HashMap<PrincipalId, HiddenGrades>> {
        let found = self.courses.course(course).await?;
        let viewer = self.viewer(actor, &found).await?;
        let ids: Vec<uuid::Uuid> = accounts.iter().map(PrincipalId::as_uuid).collect();
        let all = self.grades_in_course(found.id, &ids).await?;
        let mut unseen: HashSet<(PrincipalId, RecordId)> =
            all.iter().map(|g| (g.account, g.record)).collect();
        for seen in self.visible_grades(&viewer, found.id, all).await? {
            unseen.remove(&(seen.account, seen.record));
        }
        let records: HashSet<uuid::Uuid> = unseen.iter().map(|(_, r)| r.as_uuid()).collect();
        let modules: HashMap<uuid::Uuid, uuid::Uuid> = sqlx::query_as(sql(format!(
            "select id, course_module_id from {} where id = any($1) and course_module_id is not null",
            self.table("record")
        )))
        .bind(records.into_iter().collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .collect();
        let mut hidden: HashMap<PrincipalId, HiddenGrades> = HashMap::new();
        for (account, record) in unseen {
            let entry = hidden.entry(account).or_default();
            entry.records.insert(record);
            if let Some(module) = modules.get(&record.as_uuid()) {
                entry
                    .modules
                    .insert(kampus_activities::ModuleId::from_uuid(*module));
            }
        }
        Ok(hidden)
    }

    /// The grades of a person in a course that the actor may see; a person sees their own, and someone with
    /// `records.view_all` sees anyone's.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`.
    pub async fn grades_for(
        &self,
        actor: &Actor,
        course: CourseId,
        account: PrincipalId,
    ) -> Result<Vec<Grade>> {
        let course = self.courses.course(course).await?;
        self.require_view(actor, &course).await?;
        let viewer = self.viewer(actor, &course).await?;
        let all = self.grades_in_course(course.id, &[account.as_uuid()]).await?;
        self.visible_grades(&viewer, course.id, all).await
    }

    /// People with a grade in a course, in the order of their ids after a cursor. Each record gives its first people from
    /// its own index, so a page costs the same in a course of ten people and in one of thousands.
    async fn graded_after(
        &self,
        course: CourseId,
        after: Option<uuid::Uuid>,
        limit: i64,
    ) -> Result<Vec<PrincipalId>> {
        let found: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct g.account_id from {} r cross join lateral (
                 select g.account_id from {} g where g.record_id = r.id and ($2::uuid is null or g.account_id > $2)
                 order by g.account_id limit $3
             ) g where r.course_id = $1 order by g.account_id limit $3",
            self.table("record"),
            self.table("grade")
        )))
        .bind(course.as_uuid())
        .bind(after)
        .bind(limit)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// A page of the grader report: the people with grades in a course, each with the grades the actor may
    /// see, ordered by person; needs `records.view_all`. The grades of people who no longer take part stay,
    /// and they are left out unless `include_inactive` asks for them, marked as not active.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`.
    pub async fn grader_report(
        &self,
        actor: &Actor,
        course: CourseId,
        limit: i64,
        after: Option<PrincipalId>,
        include_inactive: bool,
    ) -> Result<Report> {
        let course = self.courses.course(course).await?;
        if !self.courses.enters(actor, course.scope).await? {
            return Err(Error::not_found("courses.course_not_found"));
        }
        self.access.require(actor, VIEW_ALL, course.scope).await?;
        let viewer = self.viewer(actor, &course).await?;
        let limit = limit.clamp(1, PAGE_LIMIT);
        let size = usize::try_from(limit).unwrap_or(1);
        let mut rows: Vec<ReportRow> = Vec::new();
        let mut cursor = after.map(|a| a.as_uuid());
        while rows.len() <= size {
            let candidates = self.graded_after(course.id, cursor, limit + 1).await?;
            cursor = candidates.last().map(PrincipalId::as_uuid);
            let taking_part = self.courses.taking_part_among(course.id, &candidates).await?;
            rows.extend(
                candidates
                    .iter()
                    .map(|account| ReportRow {
                        account: *account,
                        active: taking_part.contains_key(account),
                        grades: Vec::new(),
                    })
                    .filter(|row| row.active || include_inactive),
            );
            if candidates.len() <= size {
                break;
            }
        }
        let more = rows.len() > size;
        rows.truncate(size);
        let page: Vec<uuid::Uuid> = rows.iter().map(|r| r.account.as_uuid()).collect();
        let all = self.grades_in_course(course.id, &page).await?;
        let mut grades: HashMap<PrincipalId, Vec<Grade>> = HashMap::new();
        for found in self.visible_grades(&viewer, course.id, all).await? {
            grades.entry(found.account).or_default().push(found);
        }
        for row in &mut rows {
            row.grades = grades.remove(&row.account).unwrap_or_default();
        }
        let next = rows.last().map(|r| r.account).filter(|_| more);
        Ok(Report { rows, next })
    }
}
