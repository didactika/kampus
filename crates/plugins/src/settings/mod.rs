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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The settings of plugins: whether packages nobody signed are taken.

pub mod files;
pub mod notifications;

use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};

use crate::permissions::MANAGE;

/// Whether packages nobody signed are taken, which only whoever develops a plugin needs. A plugin runs in every campus,
/// so every campus has to say so.
pub const ALLOW_UNSIGNED: &str = "plugins.allow_unsigned";

/// The settings of this module.
pub const SETTINGS: &[SettingDeclaration] = &[SettingDeclaration {
    key: ALLOW_UNSIGNED,
    summary: "Take packages nobody signed, for whoever develops plugins; nothing says who made them",
    group: "packages",
    kind: ValueKind::Boolean { default: false },
    levels: &[ScopeKind::Platform, ScopeKind::Campus],
    permission: MANAGE,
    restart_required: false,
}];
