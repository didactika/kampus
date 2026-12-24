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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The events identity publishes: the life of an account and what guards it. They name an account only by its id, and
//! say neither the name someone tried, nor an address, nor the reason a person wrote.

use kampus_module::EventDeclaration;

/// An account was made without an invitation: a sign-up, a person whose password was chosen for them or a service.
pub const ACCOUNT_CREATED: &str = "identity.account_created";

/// A person was invited and has not accepted yet.
pub const ACCOUNT_INVITED: &str = "identity.account_invited";

/// A person accepted their invitation or confirmed their address: the account is active for the first time.
pub const ACCOUNT_CONFIRMED: &str = "identity.account_confirmed";

/// An account was suspended; its sessions and tokens ended.
pub const ACCOUNT_SUSPENDED: &str = "identity.account_suspended";

/// A suspended account is active again.
pub const ACCOUNT_REACTIVATED: &str = "identity.account_reactivated";

/// An account will be deleted when its grace period ends.
pub const DELETION_SCHEDULED: &str = "identity.account_deletion_scheduled";

/// A scheduled deletion was cancelled; the account stays suspended.
pub const DELETION_CANCELLED: &str = "identity.account_deletion_cancelled";

/// An account was deleted and only its tombstone stays.
pub const ACCOUNT_DELETED: &str = "identity.account_deleted";

/// A person signed in.
pub const SIGNED_IN: &str = "identity.signed_in";

/// Someone did not prove who they are; `account` is `null` when what they tried has none.
pub const SIGN_IN_FAILED: &str = "identity.sign_in_failed";

/// A person added a second factor.
pub const SECOND_FACTOR_ADDED: &str = "identity.second_factor_added";

/// A person removed a second factor.
pub const SECOND_FACTOR_REMOVED: &str = "identity.second_factor_removed";

/// The administration took every second factor and the recovery codes of a person away.
pub const SECOND_FACTORS_RESET: &str = "identity.second_factors_reset";

/// A person set a new password with a recovery link.
pub const RECOVERY_USED: &str = "identity.recovery_used";

/// An API token was made for an account.
pub const TOKEN_CREATED: &str = "identity.token_created";

/// An API token was revoked by itself; those that end with the account are told by the event of the account.
pub const TOKEN_REVOKED: &str = "identity.token_revoked";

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
        ACCOUNT_CREATED,
        "An account was made without an invitation, in the status it says",
        &["account", "kind", "status"],
        true,
        &["account"],
    ),
    event(
        ACCOUNT_INVITED,
        "A person was invited to the campus",
        &["account"],
        true,
        &["account"],
    ),
    event(
        ACCOUNT_CONFIRMED,
        "An account became active for the first time",
        &["account"],
        true,
        &["account"],
    ),
    event(
        ACCOUNT_SUSPENDED,
        "An account was suspended and its sessions and tokens ended",
        &["account"],
        true,
        &["account"],
    ),
    event(
        ACCOUNT_REACTIVATED,
        "A suspended account is active again",
        &["account"],
        true,
        &["account"],
    ),
    event(
        DELETION_SCHEDULED,
        "An account will be deleted when its grace period ends",
        &["account", "due_at"],
        true,
        &["account"],
    ),
    event(
        DELETION_CANCELLED,
        "The scheduled deletion of an account was cancelled",
        &["account"],
        true,
        &["account"],
    ),
    event(
        ACCOUNT_DELETED,
        "An account was deleted and only its tombstone stays",
        &["account"],
        true,
        &["account"],
    ),
    event(
        SIGNED_IN,
        "A person signed in, with a second factor or without it",
        &["account", "second_factor"],
        true,
        &["account"],
    ),
    event(
        SIGN_IN_FAILED,
        "Someone did not prove who they are, at the step it says",
        &["account", "step"],
        true,
        &["account"],
    ),
    event(
        SECOND_FACTOR_ADDED,
        "A person added a second factor",
        &["account", "factor", "kind"],
        true,
        &["account"],
    ),
    event(
        SECOND_FACTOR_REMOVED,
        "A person removed a second factor",
        &["account", "factor"],
        true,
        &["account"],
    ),
    event(
        SECOND_FACTORS_RESET,
        "The administration took the second factors and the recovery codes of a person away, and their sessions ended",
        &["account"],
        true,
        &["account"],
    ),
    event(
        RECOVERY_USED,
        "A person set a new password with a recovery link",
        &["account"],
        true,
        &["account"],
    ),
    event(
        TOKEN_CREATED,
        "An API token was made for an account",
        &["account", "token", "expires_at"],
        true,
        &["account"],
    ),
    event(
        TOKEN_REVOKED,
        "An API token was revoked",
        &["account", "token"],
        true,
        &["account"],
    ),
];
