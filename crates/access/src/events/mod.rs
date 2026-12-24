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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The events access publishes: who may do what changed, and where. They name people only by the id of their principal.

use kampus_module::EventDeclaration;

/// A scope was made for something of the campus.
pub const SCOPE_CREATED: &str = "access.scope_created";

/// A scope hangs from another one, with everything below it.
pub const SCOPE_MOVED: &str = "access.scope_moved";

/// A scope was frozen, or open again.
pub const SCOPE_FROZEN: &str = "access.scope_frozen";

/// A scope was deleted, with the grants and overrides in it and below it, which no event of theirs tells.
pub const SCOPE_DELETED: &str = "access.scope_deleted";

/// A role was granted; it ends by itself at `valid_until`, which no other event tells.
pub const GRANT_CREATED: &str = "access.grant_created";

/// A role someone holds starts or ends at another moment.
pub const GRANT_UPDATED: &str = "access.grant_updated";

/// A role was taken from someone.
pub const GRANT_REMOVED: &str = "access.grant_removed";

/// A role has another value for a permission in a scope; `null` inherits it.
pub const OVERRIDE_CHANGED: &str = "access.override_changed";

/// A campus has a new role.
pub const ROLE_CREATED: &str = "access.role_created";

/// A role changed, and `what` tells which part, with how it was (`before`) and is (`value`): its `short_name`, its
/// `kinds`, its `allowances`, its `permissions` (the ones that changed), its `second_factor`; or it went back to its
/// `template`, with the `permissions` that differed.
pub const ROLE_UPDATED: &str = "access.role_updated";

/// A role nobody held was deleted, with its overrides.
pub const ROLE_DELETED: &str = "access.role_deleted";

/// Someone began to see a scope as a role.
pub const VIEW_AS_STARTED: &str = "access.view_as_started";

/// Someone stopped seeing a scope as a role.
pub const VIEW_AS_ENDED: &str = "access.view_as_ended";

/// An event of this module.
const fn event(
    code: &'static str,
    summary: &'static str,
    fields: &'static [&'static str],
    audited: bool,
    personal_fields: &'static [&'static str],
) -> EventDeclaration {
    EventDeclaration {
        code,
        version: 1,
        summary,
        fields,
        audited,
        personal_fields,
    }
}

/// The events of this module.
pub const EVENTS: &[EventDeclaration] = &[
    event(
        SCOPE_CREATED,
        "A scope was made",
        &["scope", "kind", "parent"],
        false,
        &[],
    ),
    event(
        SCOPE_MOVED,
        "A scope moved under another one, with everything below it",
        &["scope", "from", "parent"],
        false,
        &[],
    ),
    event(
        SCOPE_FROZEN,
        "A scope was frozen or open again",
        &["scope", "frozen"],
        true,
        &[],
    ),
    event(
        SCOPE_DELETED,
        "A scope was deleted with the grants and overrides in it and below it",
        &["scope", "kind"],
        false,
        &[],
    ),
    event(
        GRANT_CREATED,
        "A role was granted to someone in a scope, until the moment it says if it ends",
        &[
            "grant",
            "role",
            "scope",
            "principal",
            "module",
            "valid_from",
            "valid_until",
        ],
        true,
        &["principal"],
    ),
    event(
        GRANT_UPDATED,
        "A role someone holds starts or ends at another moment, and `before` is the period it had",
        &[
            "grant",
            "role",
            "scope",
            "principal",
            "module",
            "valid_from",
            "valid_until",
            "before",
        ],
        true,
        &["principal"],
    ),
    event(
        GRANT_REMOVED,
        "A role was taken from someone in a scope",
        &["grant", "role", "scope", "principal", "module"],
        true,
        &["principal"],
    ),
    event(
        OVERRIDE_CHANGED,
        "The value of a permission for a role changed in a scope",
        &["scope", "role", "permission", "before", "value"],
        true,
        &[],
    ),
    event(
        ROLE_CREATED,
        "A role was made from a template",
        &["role", "template"],
        true,
        &[],
    ),
    event(
        ROLE_UPDATED,
        "A role changed: its name, where it is granted, whom it may act on, its permissions or the second factor it asks for",
        &["role", "what"],
        true,
        &[],
    ),
    event(
        ROLE_DELETED,
        "A role nobody held was deleted, with its overrides",
        &["role", "short_name", "template"],
        true,
        &[],
    ),
    event(
        VIEW_AS_STARTED,
        "Someone began to see a scope as a role, until the moment it says at the latest",
        &["session", "scope", "role", "expires_at"],
        true,
        &[],
    ),
    event(
        VIEW_AS_ENDED,
        "Someone stopped seeing a scope as a role",
        &["session", "scope", "role"],
        true,
        &[],
    ),
];
