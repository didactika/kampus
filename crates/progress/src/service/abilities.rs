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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a person may do with progress in a course, so the client offers only what will be accepted: follow
//! everyone, decide states, set what completes it, and mark their own activities done.

use kampus_access::Actor;
use kampus_common::Result;
use kampus_courses::CourseId;

use super::principal;
use crate::permissions::{EXCEPTION, MANAGE, MARK_OWN, VIEW_ALL};
use crate::{Abilities, Criterion, Progress};

impl Progress {
    /// What the actor may do with progress in a course they see.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not see.
    pub async fn abilities(&self, actor: &Actor, course: CourseId) -> Result<Abilities> {
        let found = self.seen_course(actor, course).await?;
        let allowed = async |permission: &str| -> Result<bool> {
            Ok(self.access.check(actor, permission, found.scope).await?.allowed)
        };
        let mark = match principal(actor) {
            Some(person) => allowed(MARK_OWN).await? && self.tracked_one(&found, person).await?,
            None => false,
        };
        // An approval is given by whoever holds the role a criterion names in the course.
        let mut approves = Vec::new();
        if let Some(person) = principal(actor) {
            let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
            let criteria = self.criteria_in(&mut conn, course).await?;
            drop(conn);
            for (id, criterion) in criteria {
                if let Criterion::RoleApproval { role } = criterion
                    && self.access.holds_role(person, role, found.scope).await?
                {
                    approves.push(id);
                }
            }
        }
        Ok(Abilities {
            view_all: allowed(VIEW_ALL).await?,
            decide: allowed(EXCEPTION).await?,
            manage: allowed(MANAGE).await?,
            mark,
            approves,
        })
    }
}
