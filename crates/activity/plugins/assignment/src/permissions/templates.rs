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

//! What each role may do in an assignment from the start: learners hand work in, and teachers read and grade it.

use kampus_module::{RoleTemplateDeclaration, Value};

use super::{DECLARATION_MANAGE, GRADE, SUBMISSIONS_VIEW, SUBMIT};

/// A role that reads and grades the work of others.
const fn grades(code: &'static str) -> RoleTemplateDeclaration {
    RoleTemplateDeclaration {
        code,
        version: 1,
        values: &[(SUBMISSIONS_VIEW, Value::Allow), (GRADE, Value::Allow)],
    }
}

/// A role that also writes what people of the campus accept.
const fn manages(code: &'static str) -> RoleTemplateDeclaration {
    RoleTemplateDeclaration {
        code,
        version: 1,
        values: &[
            (SUBMISSIONS_VIEW, Value::Allow),
            (GRADE, Value::Allow),
            (DECLARATION_MANAGE, Value::Allow),
        ],
    }
}

/// The values of the permissions of this plugin in the roles of a campus.
pub const TEMPLATES: &[RoleTemplateDeclaration] = &[
    manages("platform_administrator"),
    manages("campus_administrator"),
    grades("manager"),
    grades("course_creator"),
    grades("teacher"),
    grades("non_editing_teacher"),
    RoleTemplateDeclaration {
        code: "learner",
        version: 1,
        values: &[(SUBMIT, Value::Allow)],
    },
];
