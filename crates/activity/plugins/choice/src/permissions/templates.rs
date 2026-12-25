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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What each role may do in a choice from the start: learners choose, and teachers look at what they chose.

use kampus_module::{RoleTemplateDeclaration, Value};

use super::{ANSWER, ANSWERS_MANAGE, ANSWERS_VIEW};

/// A role that looks at what others chose and chooses for them.
const fn runs(code: &'static str) -> RoleTemplateDeclaration {
    RoleTemplateDeclaration {
        code,
        version: 1,
        values: &[(ANSWERS_VIEW, Value::Allow), (ANSWERS_MANAGE, Value::Allow)],
    }
}

/// The values of the permissions of this plugin in the roles of a campus.
pub const TEMPLATES: &[RoleTemplateDeclaration] = &[
    runs("platform_administrator"),
    runs("campus_administrator"),
    runs("manager"),
    runs("course_creator"),
    runs("teacher"),
    RoleTemplateDeclaration {
        code: "non_editing_teacher",
        version: 1,
        values: &[(ANSWERS_VIEW, Value::Allow)],
    },
    RoleTemplateDeclaration {
        code: "learner",
        version: 1,
        values: &[(ANSWER, Value::Allow)],
    },
];
