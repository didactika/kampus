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

//! The rules of every course module of a course at once, read in one query: what the page of a course needs to
//! offer marking done, and what tells the course modules that count towards progress.

use std::collections::{HashMap, HashSet};

use kampus_access::Actor;
use kampus_activities::{Module, ModuleId};
use kampus_common::Result;
use kampus_courses::CourseId;
use sqlx::Row;

use super::principal;
use crate::permissions::MARK_OWN;
use crate::{ModuleRules, OwnMark, Progress, RuleKind, sql};

impl Progress {
    /// The rules of each course module of a course the actor sees, in the order of the course; a course module
    /// that requires nothing is left out.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not see.
    pub async fn course_rules(&self, actor: &Actor, course: CourseId) -> Result<Vec<ModuleRules>> {
        self.seen_course(actor, course).await?;
        let modules = self.activities.course_modules(actor, course).await?;
        self.rules_of(&modules).await
    }

    /// The rules of each of some course modules, in their order; one that requires nothing is left out.
    async fn rules_of(&self, modules: &[Module]) -> Result<Vec<ModuleRules>> {
        let modules: Vec<uuid::Uuid> = modules.iter().map(|m| m.id.as_uuid()).collect();
        let rows = sqlx::query(sql(format!(
            "select course_module_id, kind from {} where course_module_id = any($1) order by kind",
            self.table("rule")
        )))
        .bind(&modules)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut found: HashMap<uuid::Uuid, ModuleRules> = HashMap::new();
        for row in &rows {
            let module: uuid::Uuid = row.get("course_module_id");
            let kind: String = row.get("kind");
            let entry = found.entry(module).or_insert_with(|| ModuleRules {
                course_module: ModuleId::from_uuid(module),
                kinds: Vec::new(),
                of_type: false,
            });
            if kind == "type" {
                entry.of_type = true;
            } else {
                entry.kinds.push(RuleKind::from_code(&kind));
            }
        }
        Ok(modules.iter().filter_map(|m| found.remove(m)).collect())
    }

    /// The course modules of a course the actor marks done themselves, each with whether they marked it: those
    /// that ask for it where the actor may mark, and none when progress does not follow them there.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not see.
    pub async fn my_marks(&self, actor: &Actor, course: CourseId) -> Result<Vec<OwnMark>> {
        let Some(person) = principal(actor) else {
            return Ok(Vec::new());
        };
        let found = self.seen_course(actor, course).await?;
        if !self.tracked_one(&found, person).await? {
            return Ok(Vec::new());
        }
        let modules = self.activities.course_modules(actor, course).await?;
        let asking: HashSet<ModuleId> = self
            .rules_of(&modules)
            .await?
            .into_iter()
            .filter(|r| r.kinds.contains(&RuleKind::Manual))
            .map(|r| r.course_module)
            .collect();
        // Marking is allowed or refused in the scope of each course module, as the mark itself checks it.
        let asking: Vec<Module> = modules.into_iter().filter(|m| asking.contains(&m.id)).collect();
        let scopes: Vec<kampus_access::ScopeId> = asking.iter().map(|m| m.scope).collect();
        let allowed = self.access.allowed_among(actor, MARK_OWN, &scopes).await?;
        let manual: Vec<ModuleId> = asking
            .iter()
            .filter(|m| allowed.contains(&m.scope))
            .map(|m| m.id)
            .collect();
        let ids: Vec<uuid::Uuid> = manual.iter().map(ModuleId::as_uuid).collect();
        let marked: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select course_module_id from {} where course_module_id = any($1) and account_id = $2 and kind = 'manual'",
            self.table("signal")
        )))
        .bind(&ids)
        .bind(person.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(manual
            .into_iter()
            .map(|module| OwnMark {
                course_module: module,
                marked: marked.contains(&module.as_uuid()),
            })
            .collect())
    }
}
