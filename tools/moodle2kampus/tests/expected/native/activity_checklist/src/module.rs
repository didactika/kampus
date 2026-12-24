// This file is part of activity_checklist, a plugin of Kampus.
//
// Converted from mod_checklist 2026010100 with moodle2kampus on 2026-12-24, which changed it.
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
pub const NAME: &str = "activity_checklist";

/// The plugin as the server reads it.
pub const MODULE: Module = Module {
    name: NAME,
    manifest: kampus_common::manifest!(),
    summary: "Checklist",
    steps: crate::db::STEPS,
    permissions: crate::permissions::PERMISSIONS,
    templates: crate::permissions::TEMPLATES,
    privacy_handlers: crate::privacy::HANDLERS,
    activity_types: crate::settings::activities::ACTIVITY_TYPES,
    services: Some(crate::service::register),
    ..Module::EMPTY
};
