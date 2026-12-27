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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The settings the scopes of a course hand down to its forums.

use kampus_courses::permissions::COURSE_UPDATE;
use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};

/// For how many minutes somebody may change or delete what they wrote; never with 0.
pub const EDIT_MINUTES: &str = "activity_forum.edit_minutes";

/// How many they are where no scope says.
pub const DEFAULT_EDIT_MINUTES: i64 = 30;

/// The settings of this plugin.
pub const SETTINGS: &[SettingDeclaration] = &[SettingDeclaration {
    key: EDIT_MINUTES,
    summary: "For how many minutes people may change or delete what they wrote in a forum; with 0, never",
    group: "forums",
    kind: ValueKind::Integer {
        min: 0,
        max: 10_080,
        default: DEFAULT_EDIT_MINUTES,
    },
    levels: &[
        ScopeKind::Platform,
        ScopeKind::Tenant,
        ScopeKind::Campus,
        ScopeKind::Category,
        ScopeKind::Course,
    ],
    permission: COURSE_UPDATE,
    restart_required: false,
}];
