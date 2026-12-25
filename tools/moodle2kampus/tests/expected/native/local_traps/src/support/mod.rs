// This file is part of local_traps, a plugin of Kampus.
//
// Converted from local_traps 1.0.0 (2026060100) with moodle2kampus on 2026-12-24, which changed it.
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

use crate::Traps;

/// How many elements a list has.
pub(crate) fn count<T>(list: &[T]) -> i64 {
    i64::try_from(list.len()).unwrap_or(i64::MAX)
}

/// Whether a text says something other than nothing or zero, which is when it counted as true in the plugin.
pub(crate) fn filled(text: &str) -> bool {
    !text.is_empty() && text != "0"
}

/// The only row found, when there is one: several are refused.
pub(crate) fn only<T>(mut found: Vec<T>) -> Result<Option<T>> {
    if found.len() > 1 {
        return Err(Error::conflict("local_traps.several_rows"));
    }
    Ok(found.pop())
}

/// A text without the blanks around it that the plugin took out.
pub(crate) fn trimmed(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\u{b}'])
}

/// The answer of a function nobody has written yet, with what it was in the plugin.
pub(crate) fn waiting<T>(source: &str) -> std::future::Ready<Result<T>> {
    std::future::ready(Err(
        Error::unavailable("local_traps.not_written").with_param("source", source)
    ))
}

impl Traps {
    /// The present.
    #[must_use]
    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }

    /// The scope of the whole campus of an installation: its platform.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_traps.platform_missing`) before the installation has one.
    pub async fn platform(&self) -> Result<ScopeId> {
        self.access
            .platform()
            .await?
            .ok_or_else(|| Error::not_found("local_traps.platform_missing"))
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
            Err(Error::permission_denied("local_traps.not_let_in"))
        }
    }
}
