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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! Who, of many people, opens a course module now: what a type asks before it tells them something of it, which nobody
//! may who would not find it there.

use std::collections::BTreeSet;

use kampus_access::PrincipalId;
use kampus_common::{Clock, ErrorKind, Result, SystemClock};
use kampus_courses::CourseId;
use kampus_courses::permissions::{COURSE_VIEW, HIDDEN_VIEW};
use kampus_module::ServiceContext;

use crate::{Activities, Module, ModuleId};

/// A course module with those who open it.
#[derive(Debug, Clone)]
pub struct Admitted {
    /// The course module, with its settings.
    pub module: Module,
    /// Its course.
    pub course: CourseId,
    /// The people who open it, among those asked about.
    pub people: BTreeSet<PrincipalId>,
}

impl Activities {
    /// The people, among those given, who take part in the course of a course module of a type and open it now, as
    /// [`Activities::opened`] answers for each: it is shown to them and they meet its access conditions. Only where there
    /// are conditions does the number of queries grow with the people. None for a course module that is gone or of another
    /// type.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn admitted(
        &self,
        id: ModuleId,
        type_code: &str,
        people: &[PrincipalId],
        services: &ServiceContext,
    ) -> Result<Option<Admitted>> {
        let module = match self.stored(id).await {
            Ok(module) if module.type_code == type_code => module,
            Ok(_) => return Ok(None),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let course = self.courses.section(module.section).await?.course;
        let mut inside = self
            .access
            .holding_among(people, COURSE_VIEW, module.scope)
            .await?;
        let shown = module.visibility.shown_at(SystemClock.now()) && self.courses.shown(module.scope).await?;
        if !shown {
            let inside_now: Vec<PrincipalId> = inside.into_iter().collect();
            inside = self
                .access
                .holding_among(&inside_now, HIDDEN_VIEW, module.scope)
                .await?;
        }
        let people = self.meeting(&module, inside, services).await?;
        Ok(Some(Admitted {
            module,
            course,
            people,
        }))
    }
}
