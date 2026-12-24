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

//! Who is let into a course. Seeing a course in the catalogue shows its card and its door; its sections, activities,
//! files, groups, calendar, grades and progress are for who enters: whoever holds `courses.course.view` in it, which
//! taking part gives, and guests while the course is open to them. Every module asks here.

use std::collections::{BTreeMap, BTreeSet};

use kampus_access::{Actor, ScopeId};
use kampus_common::Result;
use sqlx::{PgConnection, Row};

use crate::permissions::{COURSE_VIEW, GUEST_VIEW};
use crate::{CourseId, Courses, Entrance, sql};

/// The course a scope is in: itself, or the one above it.
#[derive(Debug, Clone, Copy)]
struct Within {
    /// The course.
    course: CourseId,
    /// Its scope.
    scope: ScopeId,
}

impl Courses {
    /// How the actor is inside a node of a course, if they are let in. A category or a campus is no course: whoever
    /// sees it is let in.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn entrance(&self, actor: &Actor, scope: ScopeId) -> Result<Option<Entrance>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        Ok(self
            .entrances_in(&mut conn, actor, &[scope])
            .await?
            .remove(&scope))
    }

    /// Whether the actor is let into a node of a course, as a member or as a guest.
    ///
    /// # Errors
    ///
    /// As [`Courses::entrance`].
    pub async fn enters(&self, actor: &Actor, scope: ScopeId) -> Result<bool> {
        Ok(self.entrance(actor, scope).await?.is_some())
    }

    /// As [`Courses::enters`], on a connection the caller holds, such as the transaction of a change.
    ///
    /// # Errors
    ///
    /// As [`Courses::entrance`].
    pub async fn enters_in(&self, conn: &mut PgConnection, actor: &Actor, scope: ScopeId) -> Result<bool> {
        Ok(self
            .entrances_in(conn, actor, &[scope])
            .await?
            .contains_key(&scope))
    }

    /// The nodes, among those given, the actor is let into, as [`Courses::enters`] answers for each, in a number of
    /// queries that does not grow with how many there are.
    ///
    /// # Errors
    ///
    /// As [`Courses::entrance`].
    pub async fn entered_among(&self, actor: &Actor, scopes: &[ScopeId]) -> Result<BTreeSet<ScopeId>> {
        if scopes.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        Ok(self
            .entrances_in(&mut conn, actor, scopes)
            .await?
            .into_keys()
            .collect())
    }

    /// The courses, among those given, the actor is let into as a member, each with its scope, as [`Courses::entrance`]
    /// answers for each, in a number of queries that does not grow with how many there are.
    ///
    /// # Errors
    ///
    /// As [`Courses::entrance`].
    pub async fn joined_among(
        &self,
        actor: &Actor,
        courses: &[CourseId],
    ) -> Result<BTreeMap<CourseId, ScopeId>> {
        if courses.is_empty() {
            return Ok(BTreeMap::new());
        }
        let ids: Vec<uuid::Uuid> = courses.iter().map(CourseId::as_uuid).collect();
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let found: Vec<(uuid::Uuid, uuid::Uuid)> = sqlx::query_as(sql(format!(
            "select id, scope_id from {} where id = any($1)",
            self.table("course")
        )))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let scopes: Vec<ScopeId> = found.iter().map(|(_, s)| ScopeId::from_uuid(*s)).collect();
        let entrances = self.entrances_in(&mut conn, actor, &scopes).await?;
        Ok(found
            .into_iter()
            .map(|(course, scope)| (CourseId::from_uuid(course), ScopeId::from_uuid(scope)))
            .filter(|(_, scope)| entrances.get(scope) == Some(&Entrance::Member))
            .collect())
    }

    /// How the actor is inside each of some nodes; one they are not let into is left out. A course lets in who holds
    /// the permission in one of its sections only, such as the leader of a section; its other sections do not.
    async fn entrances_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        scopes: &[ScopeId],
    ) -> Result<BTreeMap<ScopeId, Entrance>> {
        let seen: Vec<ScopeId> = self
            .seen_among_in(&mut *conn, actor, scopes)
            .await?
            .into_iter()
            .collect();
        let members = self
            .access
            .allowed_among_in(&mut *conn, actor, COURSE_VIEW, &seen)
            .await?;
        let mut found: BTreeMap<ScopeId, Entrance> =
            members.iter().map(|scope| (*scope, Entrance::Member)).collect();
        let rest: Vec<ScopeId> = seen.into_iter().filter(|s| !members.contains(s)).collect();
        if rest.is_empty() {
            return Ok(found);
        }
        let mut within = self.courses_above_in(&mut *conn, &rest).await?;
        found.extend(
            rest.iter()
                .filter(|s| !within.contains_key(s))
                .map(|s| (*s, Entrance::Member)),
        );
        let asked: BTreeSet<CourseId> = within
            .iter()
            .filter(|(scope, w)| **scope == w.scope)
            .map(|(_, w)| w.course)
            .collect();
        let partly = self.partly_entered_in(&mut *conn, actor, &asked).await?;
        found.extend(
            within
                .iter()
                .filter(|(scope, w)| **scope == w.scope && partly.contains(&w.course))
                .map(|(scope, _)| (*scope, Entrance::Member)),
        );
        within.retain(|scope, _| !found.contains_key(scope));
        let open = self.open_to_guest_in(&mut *conn, actor, within.values()).await?;
        found.extend(
            within
                .iter()
                .filter(|(_, w)| open.contains(&w.course))
                .map(|(scope, _)| (*scope, Entrance::Guest)),
        );
        Ok(found)
    }

    /// The course each of some nodes is in; one outside every course is left out.
    async fn courses_above_in(
        &self,
        conn: &mut PgConnection,
        scopes: &[ScopeId],
    ) -> Result<BTreeMap<ScopeId, Within>> {
        let paths = self.access.paths_in(&mut *conn, scopes).await?;
        let above: BTreeSet<uuid::Uuid> = paths.values().flatten().map(|s| s.id.as_uuid()).collect();
        let above: Vec<uuid::Uuid> = above.into_iter().collect();
        let rows = sqlx::query(sql(format!(
            "select scope_id, id from {} where scope_id = any($1)",
            self.table("course")
        )))
        .bind(&above)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let courses: BTreeMap<uuid::Uuid, uuid::Uuid> =
            rows.iter().map(|r| (r.get("scope_id"), r.get("id"))).collect();
        Ok(paths
            .into_iter()
            .filter_map(|(scope, path)| {
                path.iter().find_map(|s| {
                    courses.get(&s.id.as_uuid()).map(|id| {
                        let within = Within {
                            course: CourseId::from_uuid(*id),
                            scope: s.id,
                        };
                        (scope, within)
                    })
                })
            })
            .collect())
    }

    /// The courses, among those given, where the actor is let into one section at least.
    async fn partly_entered_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        courses: &BTreeSet<CourseId>,
    ) -> Result<BTreeSet<CourseId>> {
        if courses.is_empty() || matches!(actor, Actor::Visitor(_)) {
            return Ok(BTreeSet::new());
        }
        let ids: Vec<uuid::Uuid> = courses.iter().map(CourseId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select scope_id, course_id from {} where course_id = any($1) and deleted_at is null",
            self.table("section")
        )))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let sections: BTreeMap<ScopeId, CourseId> = rows
            .iter()
            .map(|r| {
                (
                    ScopeId::from_uuid(r.get("scope_id")),
                    CourseId::from_uuid(r.get("course_id")),
                )
            })
            .collect();
        let scopes: Vec<ScopeId> = sections.keys().copied().collect();
        Ok(self
            .access
            .allowed_among_in(conn, actor, COURSE_VIEW, &scopes)
            .await?
            .iter()
            .filter_map(|scope| sections.get(scope).copied())
            .collect())
    }

    /// The courses, among those given, open to guests now where the actor may come in as one.
    async fn open_to_guest_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        courses: impl Iterator<Item = &Within>,
    ) -> Result<BTreeSet<CourseId>> {
        let scopes: BTreeMap<CourseId, ScopeId> = courses.map(|w| (w.course, w.scope)).collect();
        if scopes.is_empty() {
            return Ok(BTreeSet::new());
        }
        let ids: Vec<CourseId> = scopes.keys().copied().collect();
        let open = self.participants.open_to_guests_in(&mut *conn, &ids).await?;
        let asked: Vec<ScopeId> = open.iter().filter_map(|c| scopes.get(c).copied()).collect();
        let allowed = self
            .access
            .allowed_among_in(conn, actor, GUEST_VIEW, &asked)
            .await?;
        Ok(open
            .into_iter()
            .filter(|c| scopes.get(c).is_some_and(|s| allowed.contains(s)))
            .collect())
    }
}
