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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Where reports are read: a campus or a course, with who may be told of in it.

use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, Result};
use kampus_courses::{CourseId, GroupId};
use kampus_module::{ReportPlace, ScopeKind};
use uuid::Uuid;

use crate::Reports;

/// A place where reports are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Place {
    /// Its scope.
    pub scope: ScopeId,
    /// The scope of its campus.
    pub campus: ScopeId,
    /// The course, when it is one.
    pub course: Option<CourseId>,
}

impl Place {
    /// What kind of place it is.
    pub(crate) const fn kind(&self) -> ReportPlace {
        if self.course.is_some() {
            ReportPlace::Course
        } else {
            ReportPlace::Campus
        }
    }
}

impl Reports {
    /// The place of a scope.
    ///
    /// # Errors
    ///
    /// `not_found` (`reports.place_unknown`) for a scope that is neither a campus nor a course.
    pub(crate) async fn place(&self, scope: ScopeId) -> Result<Place> {
        let unknown = || Error::not_found("reports.place_unknown");
        let path = self.access.path_of(scope).await.map_err(|_| unknown())?;
        let campus = path
            .iter()
            .find(|above| above.kind == ScopeKind::Campus)
            .ok_or_else(unknown)?
            .id;
        let course = if campus == scope {
            None
        } else {
            let named = self.courses.named(&[scope]).await?.pop();
            Some(named.and_then(|named| named.course).ok_or_else(unknown)?)
        };
        Ok(Place {
            scope,
            campus,
            course,
        })
    }

    /// Whom the actor may be told of with a permission in a place: everybody as none, or in a course the people of the
    /// groups they may look at and of the one asked for.
    ///
    /// # Errors
    ///
    /// `not_found` for a course they do not enter, `permission_denied` without the permission.
    pub(crate) async fn told_of(
        &self,
        actor: &Actor,
        permission: &str,
        place: &Place,
        group: Option<Uuid>,
    ) -> Result<Option<Vec<Uuid>>> {
        if let Some(course) = place.course {
            return self
                .activities
                .looked_at(actor, permission, course, group.map(GroupId::from_uuid))
                .await;
        }
        self.access.require(actor, permission, place.scope).await?;
        Ok(None)
    }
}
