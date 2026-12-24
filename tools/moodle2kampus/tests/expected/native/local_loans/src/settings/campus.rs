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

//! The settings a campus gives the plugin.

use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};

/// Remind people.
pub const REMIND: &str = "local_loans.remind";

/// Days of a loan.
pub const DAYS: &str = "local_loans.days";

/// Order of the list.
pub const ORDER: &str = "local_loans.order";

/// The settings of this plugin.
pub const SETTINGS: &[SettingDeclaration] = &[
    SettingDeclaration {
        key: REMIND,
        summary: "Remind people",
        group: "reminders",
        kind: ValueKind::Boolean { default: true },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: crate::permissions::CONFIGURE,
        restart_required: false,
    },
    SettingDeclaration {
        key: DAYS,
        summary: "Days of a loan",
        group: "reminders",
        kind: ValueKind::Integer {
            min: 0,
            max: 1_000_000,
            default: 14,
        },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: crate::permissions::CONFIGURE,
        restart_required: false,
    },
    SettingDeclaration {
        key: ORDER,
        summary: "Order of the list",
        group: "reminders",
        kind: ValueKind::Choice {
            options: &["name", "code"],
            default: "name",
        },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: crate::permissions::CONFIGURE,
        restart_required: false,
    },
];
