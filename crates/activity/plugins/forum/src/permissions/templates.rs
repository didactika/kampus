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

//! What each role may do in a forum from the start: learners talk, and whoever teaches leads and keeps it in order.

use kampus_module::{RoleTemplateDeclaration, Value};

use super::{ANSWER, ANSWER_PRIVATELY, CLOSE, LEAD, MANAGE, PIN, START};

/// A role that leads and keeps it in order.
const fn leads(code: &'static str) -> RoleTemplateDeclaration {
    RoleTemplateDeclaration {
        code,
        version: 1,
        values: &[
            (START, Value::Allow),
            (LEAD, Value::Allow),
            (ANSWER, Value::Allow),
            (ANSWER_PRIVATELY, Value::Allow),
            (MANAGE, Value::Allow),
            (PIN, Value::Allow),
            (CLOSE, Value::Allow),
        ],
    }
}

/// The values of the permissions of this plugin in the roles of a campus.
pub const TEMPLATES: &[RoleTemplateDeclaration] = &[
    leads("platform_administrator"),
    leads("campus_administrator"),
    leads("manager"),
    leads("course_creator"),
    leads("teacher"),
    leads("non_editing_teacher"),
    RoleTemplateDeclaration {
        code: "learner",
        version: 1,
        values: &[(START, Value::Allow), (ANSWER, Value::Allow)],
    },
];
