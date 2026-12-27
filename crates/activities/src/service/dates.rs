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

//! The dates of course modules as they apply to a person, across many courses at once: what a calendar shows.

use std::collections::{HashMap, HashSet};

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Result, Timestamp};
use kampus_courses::{CourseId, Section, SectionId};
use kampus_module::ServiceContext;

use crate::{Activities, Module, ModuleId, Values};

/// A course module with a date in a window, as it applies to a person.
#[derive(Debug, Clone)]
pub struct Dated {
    /// Its course.
    pub course: CourseId,
    /// The course module.
    pub module: Module,
    /// What applies to the person.
    pub values: Values,
}

impl Activities {
    /// Some course modules of some courses, among those the person sees and may open, each with what applies to them, in
    /// the order of the courses and of their content. The number of queries does not grow with how many there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn openable_among(
        &self,
        person: PrincipalId,
        actor: &Actor,
        courses: &[CourseId],
        wanted: &HashSet<ModuleId>,
        services: &ServiceContext,
    ) -> Result<Vec<Dated>> {
        let sections = self.courses.sections_among(actor, courses).await?;
        let modules: Vec<Module> = self
            .modules_among(actor, &sections, false)
            .await?
            .into_iter()
            .filter(|module| wanted.contains(&module.id))
            .collect();
        let values = self.effective_values_among(&modules, person).await?;
        self.openable(actor, (&sections, modules), &values, services)
            .await
    }

    /// Those of some course modules the actor may open, each with its course and its values.
    async fn openable(
        &self,
        actor: &Actor,
        (sections, modules): (&[Section], Vec<Module>),
        values: &HashMap<ModuleId, Values>,
        services: &ServiceContext,
    ) -> Result<Vec<Dated>> {
        let course_of: HashMap<SectionId, CourseId> = sections.iter().map(|s| (s.id, s.course)).collect();
        let availability = self.availability_among(actor, &modules, services).await?;
        Ok(modules
            .into_iter()
            .filter(|m| availability.get(&m.id).is_some_and(|a| a.available))
            .filter_map(|module| {
                Some(Dated {
                    course: *course_of.get(&module.section)?,
                    values: *values.get(&module.id)?,
                    module,
                })
            })
            .collect())
    }

    /// The course modules of some courses that open, are due, close or stop accepting late work for a person inside a
    /// window, among those the person sees and may open. The dates of one whose access conditions the person does not
    /// meet are not told, as its settings are not. The number of queries does not grow with how many courses there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn dates_among(
        &self,
        person: PrincipalId,
        actor: &Actor,
        courses: &[CourseId],
        (from, to): (Timestamp, Timestamp),
        services: &ServiceContext,
    ) -> Result<Vec<Dated>> {
        let sections = self.courses.sections_among(actor, courses).await?;
        let modules = self.modules_among(actor, &sections, true).await?;
        let values = self.effective_values_among(&modules, person).await?;
        let inside = |at: Option<Timestamp>| at.is_some_and(|at| at >= from && at < to);
        let modules: Vec<Module> = modules
            .into_iter()
            .filter(|m| {
                values.get(&m.id).is_some_and(|v| {
                    inside(v.opens_at) || inside(v.due_at) || inside(v.closes_at) || inside(v.cutoff_at)
                })
            })
            .collect();
        self.openable(actor, (&sections, modules), &values, services)
            .await
    }
}
