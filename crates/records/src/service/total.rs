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

//! The total of a person in each of their courses, many courses at once: what the list of their grades shows.

use std::collections::{BTreeMap, HashMap};

use kampus_access::{Actor, ScopeId};
use kampus_common::Result;
use kampus_courses::CourseId;
use sqlx::Row;

use super::visibility::{Viewer, visible};
use super::{grade, principal};
use crate::formula::Expr;
use crate::{CourseTotal, Grade, RecordId, RecordKind, Records, sql};

impl Records {
    /// The total of the actor in each of some courses, in the order given, with what is needed to show it, as they may
    /// see it: one hidden, or computed from something hidden, has no grade. A course the actor is not a member of, whose
    /// grades they may not see or that has no total is left out. The number of queries does not grow with how many
    /// courses there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn my_totals(&self, actor: &Actor, courses: &[CourseId]) -> Result<Vec<CourseTotal>> {
        let Some(account) = principal(actor) else {
            return Ok(Vec::new());
        };
        let joined = self.courses.joined_among(actor, courses).await?;
        let scopes: Vec<ScopeId> = joined.values().copied().collect();
        let viewers = self.viewers(actor, &scopes).await?;
        let courses: Vec<(CourseId, ScopeId)> = courses
            .iter()
            .filter_map(|c| joined.get(c).map(|scope| (*c, *scope)))
            .filter(|(_, scope)| viewers.get(scope).is_some_and(Viewer::sees_own))
            .collect();
        let ids: Vec<CourseId> = courses.iter().map(|(c, _)| *c).collect();
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let mut layouts = self.layouts_in(&mut conn, &ids).await?;
        let formulas = self.formulas_among(&mut conn, &ids).await?;
        let letters = self.letters_among(&mut conn, &scopes).await?;
        let rows = sqlx::query(sql(format!(
            "select r.course_id, g.record_id, g.account_id, g.raw, g.\"final\", g.\"text\", g.overridden, g.excluded,
             g.hidden_until, g.locked_at, g.version from {} g join {} r on r.id = g.record_id
             where r.course_id = any($1) and g.account_id = $2",
            self.table("grade"),
            self.table("record")
        )))
        .bind(ids.iter().map(CourseId::as_uuid).collect::<Vec<_>>())
        .bind(account)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        drop(conn);
        let mut grades: HashMap<CourseId, Vec<Grade>> = HashMap::new();
        for row in &rows {
            grades
                .entry(CourseId::from_uuid(row.get("course_id")))
                .or_default()
                .push(grade(row));
        }
        let shown = self.display_among(&scopes).await?;
        let none: BTreeMap<RecordId, Expr> = BTreeMap::new();
        Ok(courses
            .into_iter()
            .filter_map(|(course, scope)| {
                let layout = layouts.remove(&course)?;
                let theirs = visible(
                    viewers.get(&scope)?,
                    &layout,
                    formulas.get(&course).unwrap_or(&none),
                    grades.remove(&course).unwrap_or_default(),
                );
                let record = layout
                    .records
                    .into_iter()
                    .find(|r| r.kind == RecordKind::CourseTotal)?;
                Some(CourseTotal {
                    course,
                    grade: theirs.into_iter().find(|g| g.record == record.id),
                    record,
                    letters: letters.get(&scope).cloned(),
                    display: *shown.get(&scope)?,
                })
            })
            .collect())
    }
}
