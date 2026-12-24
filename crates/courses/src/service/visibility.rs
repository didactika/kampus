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

use std::collections::{BTreeMap, BTreeSet, HashMap};

use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, Result, Timestamp};
use sqlx::{PgConnection, Row};

use super::visibility_of;
use crate::permissions::{COURSE_UPDATE, HIDDEN_VIEW};
use crate::{Category, Course, CourseState, Courses, sql};

/// What a node says of itself now, from the most open to the least: what a node is with those above it is the largest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Standing {
    /// Learners see it.
    Shown,
    /// A course not published yet, or on its way to be deleted, that is not hidden: for who may change it.
    Unpublished,
    /// Only who sees what is hidden sees it.
    Hidden,
}

/// A node as the listing of its parent sees it.
pub(crate) trait Listed {
    /// Its scope.
    fn scope(&self) -> ScopeId;
    /// What it says of itself at an instant.
    fn standing(&self, now: Timestamp) -> Standing;
}

impl Listed for Category {
    fn scope(&self) -> ScopeId {
        self.scope
    }

    fn standing(&self, now: Timestamp) -> Standing {
        standing(self.visibility.shown_at(now), true)
    }
}

impl Listed for Course {
    fn scope(&self) -> ScopeId {
        self.scope
    }

    fn standing(&self, now: Timestamp) -> Standing {
        standing(
            self.visibility.shown_at(now),
            matches!(self.state, CourseState::Published | CourseState::Archived),
        )
    }
}

/// The standing of a node from its own visibility and whether it is published.
const fn standing(shown: bool, published: bool) -> Standing {
    match (shown, published) {
        (false, _) => Standing::Hidden,
        (true, false) => Standing::Unpublished,
        (true, true) => Standing::Shown,
    }
}

impl Courses {
    /// The nodes of the catalogue and of the courses among some scopes, each with its own standing now; a deleted
    /// section is hidden, and a scope that is no such node is left out.
    async fn own_standings_in(
        &self,
        conn: &mut PgConnection,
        scopes: &[uuid::Uuid],
    ) -> Result<HashMap<uuid::Uuid, Standing>> {
        let rows = sqlx::query(sql(format!(
            "select scope_id, visibility, visible_from, visible_until, false as deleted, true as published
             from {} where scope_id = any($1)
             union all select scope_id, visibility, visible_from, visible_until, false, state in ('published', 'archived')
             from {} where scope_id = any($1)
             union all select scope_id, visibility, visible_from, visible_until, deleted_at is not null, true
             from {} where scope_id = any($1)",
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
                (r.get("scope_id"), standing(shown, r.get("published")))
            })
            .collect())
    }

    /// What each of some scopes is now with every node above it; an unknown scope is left out.
    pub(super) async fn standings_in(
        &self,
        conn: &mut PgConnection,
        scopes: &[ScopeId],
    ) -> Result<BTreeMap<ScopeId, Standing>> {
        if scopes.is_empty() {
            return Ok(BTreeMap::new());
        }
        let paths = self.access.paths_in(&mut *conn, scopes).await?;
        let above: BTreeSet<uuid::Uuid> = paths.values().flatten().map(|s| s.id.as_uuid()).collect();
        let above: Vec<uuid::Uuid> = above.into_iter().collect();
        let own = self.own_standings_in(conn, &above).await?;
        Ok(paths
            .into_iter()
            .map(|(scope, path)| {
                let standing = path
                    .iter()
                    .filter_map(|s| own.get(&s.id.as_uuid()).copied())
                    .max()
                    .unwrap_or(Standing::Shown);
                (scope, standing)
            })
            .collect())
    }

    /// The nodes the actor sees among some whose standing is known: those shown, those not published where they may
    /// change the course, and any where they hold `courses.hidden.view`.
    pub(super) async fn seen_of_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        standings: &BTreeMap<ScopeId, Standing>,
    ) -> Result<BTreeSet<ScopeId>> {
        let of = |wanted: fn(Standing) -> bool| -> Vec<ScopeId> {
            standings
                .iter()
                .filter(|(_, s)| wanted(**s))
                .map(|(scope, _)| *scope)
                .collect()
        };
        let mut seen: BTreeSet<ScopeId> = of(|s| s == Standing::Shown).into_iter().collect();
        let others = of(|s| s != Standing::Shown);
        seen.extend(
            self.access
                .allowed_among_in(&mut *conn, actor, HIDDEN_VIEW, &others)
                .await?,
        );
        let mut unpublished = of(|s| s == Standing::Unpublished);
        unpublished.retain(|s| !seen.contains(s));
        seen.extend(
            self.access
                .allowed_among_in(conn, actor, COURSE_UPDATE, &unpublished)
                .await?,
        );
        Ok(seen)
    }

    /// Whether learners see a node now: it and every node above it are shown, and its course is published or archived;
    /// a deleted section never is.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn shown(&self, scope: ScopeId) -> Result<bool> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        Ok(self.standing_in(&mut conn, scope).await? == Standing::Shown)
    }

    /// The nodes, among those given, that learners see now, as [`Courses::shown`] answers for each, in a number of
    /// queries that does not grow with how many there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn shown_among(&self, scopes: &[ScopeId]) -> Result<BTreeSet<ScopeId>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let standings = self.standings_in(&mut conn, scopes).await?;
        Ok(standings
            .into_iter()
            .filter_map(|(scope, standing)| (standing == Standing::Shown).then_some(scope))
            .collect())
    }

    /// What a scope is now with every node above it.
    async fn standing_in(&self, conn: &mut PgConnection, scope: ScopeId) -> Result<Standing> {
        self.standings_in(conn, &[scope])
            .await?
            .remove(&scope)
            .ok_or_else(|| Error::not_found("access.scope_not_found"))
    }

    /// Whether the actor sees a node, which for a course is its card and its door: learners see it, or the actor holds
    /// `courses.hidden.view` there and sees it marked as hidden; a course that is not published and not hidden is also
    /// seen by who may change it. What is inside a course asks [`Courses::enters`].
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn sees(&self, actor: &Actor, scope: ScopeId) -> Result<bool> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let standing = self.standing_in(&mut conn, scope).await?;
        Ok(self
            .seen_of_in(&mut conn, actor, &BTreeMap::from([(scope, standing)]))
            .await?
            .contains(&scope))
    }

    /// The nodes, among those given, that the actor sees, as [`Courses::sees`] answers for each, in a number of queries
    /// that does not grow with how many there are; an unknown scope is left out.
    pub(super) async fn seen_among_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        scopes: &[ScopeId],
    ) -> Result<BTreeSet<ScopeId>> {
        let standings = self.standings_in(&mut *conn, scopes).await?;
        self.seen_of_in(conn, actor, &standings).await
    }

    /// The children of a node the actor sees, in their order. The nodes above are read once.
    pub(crate) async fn visible_children<T: Listed>(
        &self,
        actor: &Actor,
        parent: ScopeId,
        children: Vec<T>,
    ) -> Result<Vec<T>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let above = self.standing_in(&mut conn, parent).await?;
        let now = self.now();
        let standings = children
            .iter()
            .map(|child| (child.scope(), child.standing(now).max(above)))
            .collect();
        let seen = self.seen_of_in(&mut conn, actor, &standings).await?;
        Ok(children
            .into_iter()
            .filter(|child| seen.contains(&child.scope()))
            .collect())
    }
}
