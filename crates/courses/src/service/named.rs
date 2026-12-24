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

use std::collections::{BTreeSet, HashMap};

use kampus_access::{Acting, Actor, ScopeId};
use kampus_common::{Error, Result};
use sqlx::Row;

use crate::{CategoryId, CourseId, Courses, Named, NamedPlace, Whereabouts, sql};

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
            "select scope_id, id as course_id, null::uuid as category_id, full_name as name from {} where scope_id = any($1)
             union all
             select scope_id, null::uuid, id, name from {} where scope_id = any($1)",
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
                category: r
                    .get::<Option<uuid::Uuid>, _>("category_id")
                    .map(CategoryId::from_uuid),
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

    /// The course or the category of a scope, for whoever sees it. Whoever looks at it as a role that does not see it
    /// is told its name all the same, since they chose it.
    ///
    /// # Errors
    ///
    /// `not_found` (`courses.scope_not_found`) for a scope that is neither, and for one the caller does not see.
    pub async fn place(&self, acting: &Acting, scope: ScopeId) -> Result<NamedPlace> {
        let unknown = || Error::not_found("courses.scope_not_found");
        let named = self.named(&[scope]).await?.pop().ok_or_else(unknown)?;
        let seen = self.sees(&acting.actor, scope).await?;
        let chosen = !seen
            && matches!(acting.actor, Actor::ViewAs(..))
            && self.access.view_as(acting).await?.scope == scope;
        if seen || chosen {
            let enters = seen && self.enters(&acting.actor, scope).await?;
            Ok(NamedPlace { named, seen, enters })
        } else {
            Err(unknown())
        }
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
        let paths = {
            let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
            self.access.paths_in(&mut conn, scopes).await?
        };
        let above: BTreeSet<ScopeId> = paths.values().flatten().map(|s| s.id).collect();
        let above: Vec<ScopeId> = above.into_iter().collect();
        let places: HashMap<ScopeId, Named> = self
            .named(&above)
            .await?
            .into_iter()
            .map(|place| (place.scope, place))
            .collect();
        let known: Vec<ScopeId> = places.keys().copied().collect();
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let seen = self.seen_among_in(&mut conn, actor, &known).await?;
        Ok(paths
            .iter()
            .filter_map(|(scope, path)| {
                let place = path.iter().find_map(|above| places.get(&above.id))?;
                seen.contains(&place.scope).then(|| Whereabouts {
                    scope: *scope,
                    course: place.course,
                    category: place.category,
                    name: place.name.clone(),
                })
            })
            .collect())
    }
}
