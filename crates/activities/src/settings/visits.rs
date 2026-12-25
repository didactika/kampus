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

//! The setting of visits: how long a campus keeps who opened what.

use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};

use crate::permissions::MODULE_MANAGE;

/// How many days the visits to courses and activities are kept; none are removed for their age with 0.
pub const VISIT_RETENTION: &str = "activities.visit_retention_days";

/// The settings of this module.
pub const SETTINGS: &[SettingDeclaration] = &[SettingDeclaration {
    key: VISIT_RETENTION,
    summary: "How many days is kept who opened each course and activity, and when; 0 keeps it",
    group: "visits",
    kind: ValueKind::Integer {
        min: 0,
        max: 3650,
        default: 365,
    },
    levels: &[ScopeKind::Platform, ScopeKind::Campus],
    permission: MODULE_MANAGE,
    restart_required: false,
}];
