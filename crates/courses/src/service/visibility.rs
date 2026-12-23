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

//! Effective visibility: a category, course or section is shown to learners only when it and every
//! ancestor are shown now. Each node keeps only its own setting, so hiding a category and showing it again
//! restores exactly what was there.

use std::collections::{BTreeSet, HashMap};

use kampus_access::{Actor, ScopeId};
use kampus_common::Result;
use sqlx::{PgConnection, Row};

use super::visibility_of;
use crate::permissions::HIDDEN_VIEW;
use crate::{Courses, sql};

impl Courses {
    /// The nodes of the catalogue and of the courses among some scopes, each with whether its own setting shows it now;
    /// a deleted section is never shown, and a scope that is no such node is left out.
    async fn own_settings_in(
        &self,
        conn: &mut PgConnection,
        scopes: &[uuid::Uuid],
    ) -> Result<HashMap<uuid::Uuid, bool>> {
        let rows = sqlx::query(sql(format!(
            "select scope_id, visibility, visible_from, visible_until, false as deleted from {} where scope_id = any($1)
             union all select scope_id, visibility, visible_from, visible_until, false from {} where scope_id = any($1)
             union all select scope_id, visibility, visible_from, visible_until, deleted_at is not null from {}
             where scope_id = any($1)",
            self.table("category"),
            self.table("course"),
            self.table("section")
        )))
        .bind(scopes)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let now = self.now();
        Ok(rows
            .iter()
            .map(|r| {
                let shown = !r.get::<bool, _>("deleted") && visibility_of(r).shown_at(now);
                (r.get("scope_id"), shown)
            })
            .collect())
    }

    /// Whether a node and every ancestor are shown now; a deleted section is never shown.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn shown(&self, scope: ScopeId) -> Result<bool> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.shown_in(&mut conn, scope).await
    }

    /// As [`Courses::shown`], on a connection the caller holds.
    async fn shown_in(&self, conn: &mut PgConnection, scope: ScopeId) -> Result<bool> {
        let path = self.access.path(&mut *conn, scope).await?;
        let above: Vec<uuid::Uuid> = path.iter().map(|s| s.id.as_uuid()).collect();
        Ok(self
            .own_settings_in(conn, &above)
            .await?
            .values()
            .all(|shown| *shown))
    }

    /// Whether the actor sees a node: it is shown, or the actor holds `courses.hidden.view` there and sees
    /// it marked as hidden.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn sees(&self, actor: &Actor, scope: ScopeId) -> Result<bool> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.sees_in(&mut conn, actor, scope).await
    }

    /// As [`Courses::sees`], on a connection the caller holds, such as the transaction of a change.
    ///
    /// # Errors
    ///
    /// As [`Courses::sees`].
    pub async fn sees_in(&self, conn: &mut PgConnection, actor: &Actor, scope: ScopeId) -> Result<bool> {
        if self.shown_in(&mut *conn, scope).await? {
            return Ok(true);
        }
        Ok(self
            .access
            .check_in(conn, actor, HIDDEN_VIEW, scope)
            .await?
            .allowed)
    }
}

impl Courses {
    /// The nodes, among those given, that are shown now with every ancestor, in a fixed number of queries; an
    /// unknown scope is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn shown_among(&self, scopes: &[ScopeId]) -> Result<BTreeSet<ScopeId>> {
        if scopes.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let paths = self.access.paths_in(&mut conn, scopes).await?;
        let above: BTreeSet<uuid::Uuid> = paths.values().flatten().map(|s| s.id.as_uuid()).collect();
        let above: Vec<uuid::Uuid> = above.into_iter().collect();
        let own = self.own_settings_in(&mut conn, &above).await?;
        Ok(paths
            .into_iter()
            .filter(|(_, path)| {
                path.iter()
                    .all(|s| own.get(&s.id.as_uuid()).is_none_or(|shown| *shown))
            })
            .map(|(scope, _)| scope)
            .collect())
    }

    /// The nodes, among those given, that the actor sees, as [`Courses::sees`] answers for each.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn seen_among(&self, actor: &Actor, scopes: &[ScopeId]) -> Result<BTreeSet<ScopeId>> {
        let mut seen = self.shown_among(scopes).await?;
        let hidden: Vec<ScopeId> = scopes.iter().filter(|s| !seen.contains(s)).copied().collect();
        seen.extend(self.access.allowed_among(actor, HIDDEN_VIEW, &hidden).await?);
        Ok(seen)
    }

    /// The children of a node the actor sees, in their order: those shown when the node is shown, and the
    /// others only with `courses.hidden.view` in them. The node's ancestors are read once.
    pub(crate) async fn visible_children<T>(
        &self,
        actor: &Actor,
        parent: ScopeId,
        children: Vec<T>,
        node: impl Fn(&T) -> (ScopeId, crate::Visibility),
    ) -> Result<Vec<T>> {
        let parent_shown = self.shown(parent).await?;
        let now = self.now();
        let shown = |child: &T| parent_shown && node(child).1.shown_at(now);
        let hidden: Vec<ScopeId> = children.iter().filter(|c| !shown(c)).map(|c| node(c).0).collect();
        let allowed = self.access.allowed_among(actor, HIDDEN_VIEW, &hidden).await?;
        Ok(children
            .into_iter()
            .filter(|c| shown(c) || allowed.contains(&node(c).0))
            .collect())
    }
}
