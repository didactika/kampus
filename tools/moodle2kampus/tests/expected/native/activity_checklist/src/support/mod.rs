// This file is part of activity_checklist, a plugin of Kampus.
//
// Converted from mod_checklist 2026010100 with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the functions of the plugin ask Kampus for.

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::CourseId;
use uuid::Uuid;

use crate::Checklist;

impl Checklist {
    /// The present.
    #[must_use]
    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }

    /// The scope of the whole campus of an installation: its platform.
    ///
    /// # Errors
    ///
    /// `not_found` (`activity_checklist.platform_missing`) before the installation has one.
    pub async fn platform(&self) -> Result<ScopeId> {
        self.access
            .platform()
            .await?
            .ok_or_else(|| Error::not_found("activity_checklist.platform_missing"))
    }

    /// Fails unless somebody may do something in a scope.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission.
    pub async fn require(&self, actor: &Actor, permission: &str, scope: ScopeId) -> Result<()> {
        self.access.require(actor, permission, scope).await
    }

    /// Whether somebody may do something in a scope.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn may(&self, actor: &Actor, permission: &str, scope: ScopeId) -> Result<bool> {
        Ok(self.access.check(actor, permission, scope).await?.allowed)
    }

    /// The scope of a course.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course.
    pub async fn course_scope(&self, course: Uuid) -> Result<ScopeId> {
        Ok(self.courses.course(CourseId::from_uuid(course)).await?.scope)
    }

    /// Whether somebody takes part in a course.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn takes_part(&self, course: Uuid, account: Uuid) -> Result<bool> {
        self.courses
            .takes_part(CourseId::from_uuid(course), PrincipalId::from_uuid(account))
            .await
    }

    /// Fails unless somebody is let into the course of a scope.
    ///
    /// # Errors
    ///
    /// `permission_denied` for who is not.
    pub async fn enter(&self, actor: &Actor, scope: ScopeId) -> Result<()> {
        if self.courses.enters(actor, scope).await? {
            Ok(())
        } else {
            Err(Error::permission_denied("activity_checklist.not_let_in"))
        }
    }
}
