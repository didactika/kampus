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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The setting of a campus: what people accept when they hand work in.

use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};

use crate::permissions::DECLARATION_MANAGE;

/// The text people accept when an assignment asks them to declare that the work is their own; the one of the client when
/// it is empty.
pub const DECLARATION: &str = "activity_assignment.campus_declaration";

/// The settings of this plugin.
pub const SETTINGS: &[SettingDeclaration] = &[SettingDeclaration {
    key: DECLARATION,
    summary: "What people accept when they declare that the work they hand in is their own",
    group: "assignments",
    kind: ValueKind::Text {
        max: 2_000,
        default: "",
    },
    levels: &[ScopeKind::Platform, ScopeKind::Campus],
    permission: DECLARATION_MANAGE,
    restart_required: false,
}];
