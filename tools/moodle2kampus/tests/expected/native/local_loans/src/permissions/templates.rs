// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The values the plugin gives in the role templates of a new campus.

use kampus_module::{RoleTemplateDeclaration, Value};

use super::{CONFIGURE, MANAGE, VIEW};

/// The values of this plugin in the role templates.
pub const TEMPLATES: &[RoleTemplateDeclaration] = &[
    RoleTemplateDeclaration {
        code: "platform_administrator",
        version: 1,
        values: &[
            (VIEW, Value::Allow),
            (MANAGE, Value::Allow),
            (CONFIGURE, Value::Allow),
        ],
    },
    RoleTemplateDeclaration {
        code: "campus_administrator",
        version: 1,
        values: &[
            (VIEW, Value::Allow),
            (MANAGE, Value::Allow),
            (CONFIGURE, Value::Allow),
        ],
    },
    RoleTemplateDeclaration {
        code: "manager",
        version: 1,
        values: &[(VIEW, Value::Allow), (MANAGE, Value::Allow)],
    },
    RoleTemplateDeclaration {
        code: "teacher",
        version: 1,
        values: &[(VIEW, Value::Allow), (MANAGE, Value::Allow)],
    },
    RoleTemplateDeclaration {
        code: "non_editing_teacher",
        version: 1,
        values: &[(VIEW, Value::Allow)],
    },
    RoleTemplateDeclaration {
        code: "learner",
        version: 1,
        values: &[(VIEW, Value::Allow)],
    },
];
