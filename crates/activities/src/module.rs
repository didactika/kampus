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

//! The descriptor of activities, which the server reads to install and wire it.

use kampus_module::Module;

/// The name of the module, which names its schema.
pub const NAME: &str = "activities";

/// The module as the server reads it.
pub const MODULE: Module = Module {
    name: NAME,
    manifest: kampus_common::manifest!(),
    summary: "Course modules: activities and materials placed in the sections of a course",
    steps: crate::db::STEPS,
    permissions: crate::permissions::PERMISSIONS,
    templates: crate::permissions::TEMPLATES,
    preferences: crate::settings::PREFERENCES,
    settings: crate::settings::SETTINGS,
    terms: crate::settings::customise::TERMS,
    file_areas: crate::settings::files::FILE_AREAS,
    activity_types: crate::settings::types::TYPES,
    privacy_handlers: crate::privacy::HANDLERS,
    course_modules: crate::service::people::HOOKS,
    condition_kinds: crate::settings::conditions::KINDS,
    reports: crate::settings::reports::REPORTS,
    strings: &[
        ("en", include_str!("../web/strings/en.json")),
        ("es", include_str!("../web/strings/es.json")),
    ],
    events: crate::events::EVENTS,
    jobs: crate::jobs::JOBS,
    schedules: crate::jobs::SCHEDULES,
    routes: Some(crate::http::routes),
    operations: crate::http::OPERATIONS,
    ..Module::EMPTY
};
