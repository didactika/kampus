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

//! The permissions of the plugin.

pub mod templates;

use kampus_module::{PermissionDeclaration, PermissionKind, ScopeKind};

pub use templates::TEMPLATES;

/// See a checklist.
pub const VIEW: &str = "activity_checklist.view";

/// The permissions this plugin declares.
pub const PERMISSIONS: &[PermissionDeclaration] = &[PermissionDeclaration {
    code: VIEW,
    kind: PermissionKind::Read,
    risks: &[],
    lowest_kind: ScopeKind::Activity,
}];
