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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The descriptor of customisation, which the server reads to install and wire it.

use kampus_module::Module;

/// The name of the module, which names its schema.
pub const NAME: &str = "customise";

/// The module as the server reads it.
pub const MODULE: Module = Module {
    name: NAME,
    manifest: kampus_common::manifest!(),
    summary: "Terminology, feature flags, custom fields, layouts, menus and themes resolved through the scope tree",
    steps: crate::db::STEPS,
    permissions: crate::permissions::PERMISSIONS,
    templates: crate::permissions::TEMPLATES,
    plugin_types: &[],
    commands: &[],
    preferences: &[],
    settings: crate::settings::customise::SETTINGS,
    terms: &[],
    flags: &[],
    field_kinds: &[],
    page_kinds: crate::settings::customise::PAGE_KINDS,
    widgets: &[],
    outlines: &[],
    menu_kinds: crate::settings::customise::MENU_KINDS,
    rule_actions: &[],
    file_areas: crate::settings::files::FILE_AREAS,
    activity_types: &[],
    notification_types: &[],
    strings: &[],
    privacy_handlers: crate::privacy::HANDLERS,
    condition_kinds: &[],
    progress_rules: &[],
    events: crate::events::EVENTS,
    listeners: crate::observers::LISTENERS,
    jobs: crate::jobs::JOBS,
    schedules: crate::jobs::SCHEDULES,
    routes: Some(crate::http::routes),
    operations: crate::http::OPERATIONS,
};
