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

//! What the assignment tells people. A new grade is told by the gradebook, which knows when it may be read.

use kampus_module::NotificationTypeDeclaration;

/// Somebody handed work in, for whoever grades it.
pub const HANDED_IN: &str = "activity_assignment.work_handed_in";

/// The work of the person was given back.
pub const RETURNED: &str = "activity_assignment.work_returned";

/// Something new was said of the work of the person.
pub const COMMENTED: &str = "activity_assignment.work_commented";

/// The person was given other dates.
pub const DATES_GIVEN: &str = "activity_assignment.dates_given";

/// What the person has not handed in is due soon.
pub const DUE_SOON: &str = "activity_assignment.due_soon";

/// A type of notification, with where it arrives unless somebody chooses otherwise.
const fn told(
    code: &'static str,
    summary: &'static str,
    channels: &'static [&'static str],
) -> NotificationTypeDeclaration {
    NotificationTypeDeclaration {
        code,
        summary,
        channels,
        required: false,
    }
}

/// The types of notification of this plugin. Whoever grades is not told of each piece of work unless they ask for it.
pub const TYPES: &[NotificationTypeDeclaration] = &[
    told(HANDED_IN, "Somebody handed in work that you grade", &[]),
    told(RETURNED, "Your work was given back", &["inbox", "email"]),
    told(COMMENTED, "Your work has new comments", &["inbox"]),
    told(DATES_GIVEN, "You have other dates in an assignment", &["inbox"]),
    told(
        DUE_SOON,
        "An assignment you have not handed in is due soon",
        &["inbox"],
    ),
];
