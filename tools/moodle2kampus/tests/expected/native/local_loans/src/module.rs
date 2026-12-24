// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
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

//! The descriptor of the plugin, which the server reads to install it.

use kampus_module::Module;

/// The name of the plugin, which names its schema and starts its codes.
pub const NAME: &str = "local_loans";

/// The plugin as the server reads it.
pub const MODULE: Module = Module {
    name: NAME,
    manifest: kampus_common::manifest!(),
    summary: "Lends the things of a course and takes them back",
    steps: crate::db::STEPS,
    permissions: crate::permissions::PERMISSIONS,
    templates: crate::permissions::TEMPLATES,
    settings: crate::settings::campus::SETTINGS,
    notification_types: crate::settings::notifications::TYPES,
    events: crate::events::EVENTS,
    listeners: crate::observers::LISTENERS,
    jobs: crate::jobs::JOBS,
    schedules: crate::jobs::SCHEDULES,
    privacy_handlers: crate::privacy::HANDLERS,
    routes: Some(crate::http::routes),
    operations: crate::http::OPERATIONS,
    services: Some(crate::service::register),
    ..Module::EMPTY
};
