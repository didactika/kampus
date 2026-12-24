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

//! What may be done in an assignment: hand work in, look at what others handed in, and grade it.

use kampus_module::{PermissionDeclaration, PermissionKind, Risk, ScopeKind};

pub mod templates;

pub use templates::TEMPLATES;

/// Hands work in.
pub const SUBMIT: &str = "activity_assignment.submit";

/// Looks at the work others handed in.
pub const SUBMISSIONS_VIEW: &str = "activity_assignment.submissions.view";

/// Grades the work of others and gives it back.
pub const GRADE: &str = "activity_assignment.grade";

/// Writes what people of a campus accept when they hand work in.
pub const DECLARATION_MANAGE: &str = "activity_assignment.declaration.manage";

/// The permissions of this plugin.
pub const PERMISSIONS: &[PermissionDeclaration] = &[
    PermissionDeclaration {
        code: SUBMIT,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: SUBMISSIONS_VIEW,
        kind: PermissionKind::Read,
        risks: &[Risk::PersonalData],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: GRADE,
        kind: PermissionKind::Write,
        risks: &[Risk::PersonalData],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: DECLARATION_MANAGE,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Campus,
    },
];
