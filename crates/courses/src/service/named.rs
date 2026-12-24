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

//! The names of the courses and categories behind some scopes.

use std::collections::{BTreeMap, BTreeSet};

use kampus_access::{Actor, ScopeId};
use kampus_common::Result;
use sqlx::Row;

use crate::{CategoryId, CourseId, Courses, Named, Whereabouts, sql};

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

    /// Where each of some scopes is: the course or the category it is, or the nearest one above it. A scope that is in
    /// none, or in one the actor does not see, is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn whereabouts(&self, actor: &Actor, scopes: &[ScopeId]) -> Result<Vec<Whereabouts>> {
        if scopes.is_empty() {
            return Ok(Vec::new());
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let paths = self.access.paths_in(&mut conn, scopes).await?;
        let above: BTreeSet<uuid::Uuid> = paths.values().flatten().map(|s| s.id.as_uuid()).collect();
        let above: Vec<uuid::Uuid> = above.into_iter().collect();
        let rows = sqlx::query(sql(format!(
            "select scope_id, id as course_id, null::uuid as category_id, full_name as name from {}
             where scope_id = any($1)
             union all
             select scope_id, null::uuid, id, name from {} where scope_id = any($1)",
            self.table("course"),
            self.table("category")
        )))
        .bind(&above)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let places: BTreeMap<ScopeId, _> = rows
            .iter()
            .map(|r| (ScopeId::from_uuid(r.get("scope_id")), r))
            .collect();
        let known: Vec<ScopeId> = places.keys().copied().collect();
        let seen = self.seen_among_in(&mut conn, actor, &known).await?;
        Ok(paths
            .iter()
            .filter_map(|(scope, path)| {
                let nearest = path.iter().find(|s| places.contains_key(&s.id))?.id;
                let row = places.get(&nearest).filter(|_| seen.contains(&nearest))?;
                Some(Whereabouts {
                    scope: *scope,
                    course: row
                        .get::<Option<uuid::Uuid>, _>("course_id")
                        .map(CourseId::from_uuid),
                    category: row
                        .get::<Option<uuid::Uuid>, _>("category_id")
                        .map(CategoryId::from_uuid),
                    name: row.get("name"),
                })
            })
            .collect())
    }
}
