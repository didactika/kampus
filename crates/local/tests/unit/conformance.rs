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
// @package   kampus-local
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! The rules of a local plugin, checked on plugins that keep them and on plugins that break them.

use kampus_local::conformance::problems;
use kampus_module::{Module, OutlineDeclaration};

/// A plugin that keeps the rules.
fn plugin(name: &'static str) -> Module {
    Module {
        name,
        manifest: kampus_common::manifest!(),
        summary: "The registers of attendance of the campus",
        ..Module::EMPTY
    }
}

#[test]
fn a_plugin_named_as_its_type_keeps_the_rules() {
    assert_eq!(problems(&plugin("local_attendance")), Vec::<String>::new());
}

#[test]
fn a_plugin_breaks_the_rules_with_another_name_no_summary_or_what_another_type_shows() {
    assert_eq!(problems(&plugin("attendance")).len(), 1);
    let silent = Module {
        summary: "",
        ..plugin("local_attendance")
    };
    assert_eq!(problems(&silent).len(), 1);
    let outline = Module {
        outlines: &[OutlineDeclaration {
            code: "local_attendance",
            summary: "By day",
            icon: "calendar_today",
        }],
        ..plugin("local_attendance")
    };
    assert_eq!(problems(&outline).len(), 1);
}
