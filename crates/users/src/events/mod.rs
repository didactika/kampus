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
// @package   kampus-users
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The events users publishes.

use kampus_module::EventDeclaration;

/// The members of a system group changed, whatever their origin.
pub const MEMBERS_CHANGED: &str = "users.system_group_members_changed";

/// A system group was deleted.
pub const GROUP_DELETED: &str = "users.system_group_deleted";

/// The profile of a person changed; it names the fields and never what they hold.
pub const PROFILE_UPDATED: &str = "users.profile_updated";

/// The events of this module.
pub const EVENTS: &[EventDeclaration] = &[
    EventDeclaration {
        code: MEMBERS_CHANGED,
        version: 1,
        summary: "The members of a system group changed",
        fields: &["group"],
        audited: false,
        personal_fields: &[],
    },
    EventDeclaration {
        code: GROUP_DELETED,
        version: 1,
        summary: "A system group was deleted, with its memberships",
        fields: &["group", "code"],
        audited: true,
        personal_fields: &[],
    },
    EventDeclaration {
        code: PROFILE_UPDATED,
        version: 1,
        summary: "The profile of a person changed: which fields, `picture` among them, without their values",
        fields: &["account", "fields"],
        audited: true,
        personal_fields: &["account"],
    },
];
