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
// -----------------------------------------------------------------------------//! The life of a course module as the modules of the build see it: at each moment, the type of the course module and
//! every module that keeps something about any of them do their part, in the transaction of the change and always in
//! the same order, so a failure of one leaves nothing half done.

use std::collections::BTreeMap;

use kampus_common::Result;
use kampus_courses::CourseId;
use kampus_module::{
    ActivityFuture, CourseModuleHooks, ModuleChange, ModuleCopy, ModuleReset, ServiceContext,
};
use serde_json::Value;
use sqlx::PgConnection;

use crate::{Activities, Module};

/// A hook that hears of a change.
type ChangeHook = for<'c> fn(ModuleChange<'c>) -> ActivityFuture<'c, ()>;

/// Who changes a course module, where, and with which services.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Around<'c> {
    /// The course of the course module.
    pub(crate) course: CourseId,
    /// What its type kept before, for one that changes.
    pub(crate) before: Option<&'c BTreeMap<String, Value>>,
    /// Who does it; none for the platform.
    pub(crate) actor: Option<uuid::Uuid>,
    /// The services of the process.
    pub(crate) services: &'c ServiceContext,
}

impl Around<'_> {
    /// The change of a course module, as a hook receives it.
    pub(crate) const fn change<'c>(
        &'c self,
        conn: &'c mut PgConnection,
        module: &'c Module,
    ) -> ModuleChange<'c> {
        ModuleChange {
            module: module.id.as_uuid(),
            scope: module.scope.as_uuid(),
            course: self.course.as_uuid(),
            type_code: module.type_code.as_str(),
            title: module.title.as_str(),
            settings: &module.settings,
            before: self.before,
            actor: self.actor,
            conn,
            services: self.services,
        }
    }
}

impl Activities {
    /// Who does something at each moment of the life of the course modules of a type, by the name of the module: the
    /// type first, and then every module that keeps something about any of them, in dependency order.
    pub(crate) fn hooks_of(&self, type_code: &str) -> Vec<(&'static str, CourseModuleHooks)> {
        let of_type = self.modules.iter().find_map(|m| {
            m.activity_types
                .iter()
                .find(|t| t.code == type_code)
                .map(|t| (t.code, t.hooks))
        });
        of_type
            .into_iter()
            .chain(self.modules.iter().map(|m| (m.name, m.course_modules)))
            .collect()
    }

    /// Runs one of the hooks that hear of a change.
    pub(crate) async fn tell_in(
        &self,
        conn: &mut PgConnection,
        module: &Module,
        around: Around<'_>,
        which: fn(&CourseModuleHooks) -> Option<ChangeHook>,
    ) -> Result<()> {
        for (_, hooks) in self.hooks_of(&module.type_code) {
            if let Some(hook) = which(&hooks) {
                hook(around.change(&mut *conn, module)).await?;
            }
        }
        Ok(())
    }

    /// Tells of a copy: what each module keeps about the course module goes with it.
    pub(crate) async fn tell_copied_in(
        &self,
        conn: &mut PgConnection,
        (source, source_course): (&Module, CourseId),
        copy: &Module,
        around: Around<'_>,
    ) -> Result<()> {
        for (_, hooks) in self.hooks_of(&copy.type_code) {
            if let Some(hook) = hooks.copied {
                hook(ModuleCopy {
                    source: source.id.as_uuid(),
                    source_course: source_course.as_uuid(),
                    copy: around.change(&mut *conn, copy),
                })
                .await?;
            }
        }
        Ok(())
    }

    /// Tells of a reset: what people did goes.
    pub(crate) async fn tell_reset_in(
        &self,
        conn: &mut PgConnection,
        module: &Module,
        around: Around<'_>,
    ) -> Result<()> {
        for (_, hooks) in self.hooks_of(&module.type_code) {
            if let Some(hook) = hooks.reset {
                hook(ModuleReset {
                    module: module.id.as_uuid(),
                    course: around.course.as_uuid(),
                    type_code: &module.type_code,
                    actor: around.actor,
                    conn: &mut *conn,
                    services: around.services,
                })
                .await?;
            }
        }
        Ok(())
    }
}

/// The settings of a course module by key, sorted.
pub(crate) type Kept = BTreeMap<String, serde_json::Value>;
