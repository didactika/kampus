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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The names of some courses, and of the courses and categories behind some scopes.

use std::collections::HashMap;

use kampus_access::ScopeId;
use kampus_common::Result;
use sqlx::Row;

use crate::{CourseId, Courses, Named, sql};

impl Courses {
    /// The courses and the categories among some scopes, each with its name; a scope that is neither is left
    /// out. Nothing is checked: the caller asks only for scopes it already answers for.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn named(&self, scopes: &[ScopeId]) -> Result<Vec<Named>> {
        if scopes.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<uuid::Uuid> = scopes.iter().map(ScopeId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select scope_id, id as course_id, full_name as name from {} where scope_id = any($1)
             union all
             select scope_id, null::uuid, name from {} where scope_id = any($1)",
            self.table("course"),
            self.table("category")
        )))
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| Named {
                scope: ScopeId::from_uuid(r.get("scope_id")),
                course: r
                    .get::<Option<uuid::Uuid>, _>("course_id")
                    .map(CourseId::from_uuid),
                name: r.get("name"),
            })
            .collect())
    }

    /// The names of some courses; one that does not exist is left out. Nothing is checked, as in [`Courses::named`].
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn names_of(&self, courses: &[CourseId]) -> Result<HashMap<CourseId, String>> {
        let rows: Vec<(uuid::Uuid, String)> = sqlx::query_as(sql(format!(
            "select id, full_name from {} where id = any($1)",
            self.table("course")
        )))
        .bind(courses.iter().map(CourseId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .into_iter()
            .map(|(id, name)| (CourseId::from_uuid(id), name))
            .collect())
    }
}
