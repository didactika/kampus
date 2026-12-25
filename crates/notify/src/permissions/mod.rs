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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The permissions notify declares: writing the templates of a campus, setting its defaults, writing to
//! anyone of it and to many people at once. Everyone reads
//! their own inbox and sets their own preferences; what a notification links to is checked against the
//! permissions of the person when they open it.

use kampus_module::{PermissionDeclaration, PermissionKind, Risk, ScopeKind};

pub mod templates;

pub use templates::TEMPLATES;

/// Write the templates of email and push of a campus.
pub const TEMPLATE_MANAGE: &str = "notify.template.manage";

/// Set what a campus gives by default for each type and channel, and lock it.
pub const DEFAULTS_MANAGE: &str = "notify.defaults.manage";

/// Write to anyone of a campus, whatever its rule of messaging says.
pub const MESSAGE_ANYONE: &str = "notify.message.anyone";

/// Attach files to messages.
pub const MESSAGE_ATTACH: &str = "notify.message.attach";

/// Write the same to many people at once, each in their own conversation.
pub const MESSAGE_MANY: &str = "notify.message.many";

/// The permissions of this module.
pub const PERMISSIONS: &[PermissionDeclaration] = &[
    PermissionDeclaration {
        code: TEMPLATE_MANAGE,
        kind: PermissionKind::Write,
        risks: &[Risk::Configuration, Risk::Spam],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: DEFAULTS_MANAGE,
        kind: PermissionKind::Write,
        risks: &[Risk::Configuration],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: MESSAGE_ATTACH,
        kind: PermissionKind::Write,
        risks: &[Risk::Spam],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: MESSAGE_ANYONE,
        kind: PermissionKind::Write,
        risks: &[Risk::Spam],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: MESSAGE_MANY,
        kind: PermissionKind::Write,
        risks: &[Risk::Spam],
        lowest_kind: ScopeKind::Course,
    },
];
