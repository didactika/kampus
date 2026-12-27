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

//! The events of the assignment: work was handed in, given back, or something was said of it. None says what was handed
//! in, said or graded.

use kampus_module::EventDeclaration;

/// Somebody handed work in.
pub const HANDED_IN: &str = "activity_assignment.handed_in";

/// Work was given back to go on with it.
pub const RETURNED: &str = "activity_assignment.returned";

/// Something new was said of the work of somebody, whose grade stays as it was.
pub const COMMENTED: &str = "activity_assignment.commented";

/// An event about the work of a person in an assignment.
const fn of_work(code: &'static str, summary: &'static str) -> EventDeclaration {
    EventDeclaration {
        code,
        version: 1,
        summary,
        fields: &["module", "course", "account"],
        audited: false,
        personal_fields: &["account"],
    }
}

/// The events of this plugin.
pub const EVENTS: &[EventDeclaration] = &[
    of_work(HANDED_IN, "Somebody handed in their work in an assignment"),
    of_work(RETURNED, "The work of somebody was given back to go on with it"),
    of_work(
        COMMENTED,
        "Something new was said of the work of somebody, whose grade stays as it was",
    ),
];
