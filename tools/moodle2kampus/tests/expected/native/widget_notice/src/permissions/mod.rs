// This file is part of widget_notice, a plugin of Kampus.
//
// Converted from block_notice 2.0 (2026040100) with moodle2kampus on 2026-12-24, which changed it.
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

//! The permissions of the plugin: none, since it shows only what the reader may already see.

pub mod templates;

use kampus_module::PermissionDeclaration;

pub use templates::TEMPLATES;

/// The permissions this plugin declares.
pub const PERMISSIONS: &[PermissionDeclaration] = &[];
