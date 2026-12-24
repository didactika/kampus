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
// -----------------------------------------------------------------------------//! What the list of the activities of a course tells of each: the dates that apply to the person, where they stand, and,
//! for whoever looks at the work of others, how many handed something in and how many wait to be graded. Each type
//! answers for all its course modules at once.

use kampus_access::Actor;
use kampus_common::{Result, Timestamp};
use kampus_courses::CourseId;
use kampus_module::{OwnWork, ServiceContext, SummaryAsk};
use serde::Serialize;

use super::exception::own_values;
use super::opened::by_type;
use crate::{Activities, ModuleId, Values};

/// What the list of the activities of a course tells of one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Overview {
    /// The course module.
    pub module: ModuleId,
    /// The dates and limits that apply to the person.
    pub values: Values,
    /// Where the person stands, in one where they do something.
    pub mine: Option<OwnWork>,
    /// Since when they stand there.
    pub at: Option<Timestamp>,
    /// How many people handed something in, for whoever looks at the work of others.
    pub handed_in: Option<i64>,
    /// How many of them wait to be graded.
    pub to_grade: Option<i64>,
}

impl Activities {
    /// What is told of each course module of a course the actor may open, in the order of the course. The number of
    /// queries depends on how many types there are, never on how many course modules or people.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not enter, and those of the types.
    pub async fn overview(
        &self,
        actor: &Actor,
        course: CourseId,
        services: &ServiceContext,
    ) -> Result<Vec<Overview>> {
        let mut modules = self.available_course_modules(actor, course, services).await?;
        modules.retain(|m| m.available);
        let person = match actor {
            Actor::Principal(person) => Some(*person),
            Actor::Visitor(_) | Actor::ViewAs(..) => None,
        };
        let mut values = match person {
            Some(person) => self.effective_values_among(&modules, person).await?,
            None => modules.iter().map(|m| (m.id, own_values(m))).collect(),
        };
        let mut told = std::collections::HashMap::new();
        for (code, of_type) in by_type(&modules) {
            let Some(summary) = self.type_declaration(code).and_then(|t| t.summarise) else {
                continue;
            };
            let ids: Vec<uuid::Uuid> = of_type.iter().map(|m| m.id.as_uuid()).collect();
            let reviewed = self
                .reviewed_among(actor, summary.review, course, &of_type)
                .await?;
            told.extend(
                (summary.read)(SummaryAsk {
                    modules: &ids,
                    account: person.map(|p| p.as_uuid()),
                    reviewed: &reviewed,
                    services,
                })
                .await?,
            );
        }
        Ok(modules
            .iter()
            .map(|m| {
                let summary = told.remove(&m.id.as_uuid()).unwrap_or_default();
                Overview {
                    module: m.id,
                    values: values.remove(&m.id).unwrap_or_default(),
                    mine: summary.mine,
                    at: summary.at,
                    handed_in: summary.handed_in,
                    to_grade: summary.to_grade,
                }
            })
            .collect())
    }
}
