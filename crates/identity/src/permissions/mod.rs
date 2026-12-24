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

//! The permissions identity declares; the values its role templates give them are in
//! [`templates`].

use kampus_access::{PermissionDeclaration, PermissionKind, Risk, ScopeKind};

pub mod templates;

pub use templates::{MEMBER_TEMPLATE, TEMPLATES};

/// Invite people to a campus and create service accounts.
pub const ACCOUNT_INVITE: &str = "identity.account.invite";
/// Suspend and reactivate accounts.
pub const ACCOUNT_SUSPEND: &str = "identity.account.suspend";
/// Schedule and cancel the deletion of accounts.
pub const ACCOUNT_DELETE: &str = "identity.account.delete";
/// Read the accounts of a campus.
pub const ACCOUNT_READ: &str = "identity.account.read";
/// Configure the identity providers of a campus.
pub const PROVIDER_MANAGE: &str = "identity.provider.manage";
/// Take the second factors and the recovery codes of another person away.
pub const SECOND_FACTOR_RESET: &str = "identity.second_factor.reset";
/// Create and revoke one's own API tokens.
pub const TOKEN_MANAGE_OWN: &str = "identity.token.manage_own";
/// Create and revoke the API tokens of any account, such as service accounts.
pub const TOKEN_MANAGE_ANY: &str = "identity.token.manage_any";
/// Change the identity policy of a campus, or of the platform: sign-up, passwords, sessions, tokens.
pub const POLICY_MANAGE: &str = "identity.policy.manage";

/// The permissions of this module.
pub const PERMISSIONS: &[PermissionDeclaration] = &[
    PermissionDeclaration {
        code: ACCOUNT_INVITE,
        kind: PermissionKind::Write,
        risks: &[Risk::PersonalData, Risk::Spam],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: ACCOUNT_SUSPEND,
        kind: PermissionKind::Write,
        risks: &[Risk::PersonalData],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: ACCOUNT_DELETE,
        kind: PermissionKind::Write,
        risks: &[Risk::PersonalData, Risk::DataLoss],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: ACCOUNT_READ,
        kind: PermissionKind::Read,
        risks: &[Risk::PersonalData],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: SECOND_FACTOR_RESET,
        kind: PermissionKind::Write,
        risks: &[Risk::TrustEscalation, Risk::PersonalData],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: PROVIDER_MANAGE,
        kind: PermissionKind::Write,
        risks: &[Risk::TrustEscalation, Risk::Configuration],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: TOKEN_MANAGE_OWN,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: TOKEN_MANAGE_ANY,
        kind: PermissionKind::Write,
        risks: &[Risk::TrustEscalation],
        lowest_kind: ScopeKind::Campus,
    },
    PermissionDeclaration {
        code: POLICY_MANAGE,
        kind: PermissionKind::Write,
        risks: &[Risk::Configuration, Risk::TrustEscalation],
        lowest_kind: ScopeKind::Campus,
    },
];
