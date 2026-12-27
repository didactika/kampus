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

//! What the forum tells people.

use kampus_module::NotificationTypeDeclaration;

/// Something was announced.
pub const ANNOUNCEMENT: &str = "activity_forum.announcement";

/// A discussion started.
pub const DISCUSSION: &str = "activity_forum.discussion";

/// Somebody wrote in a discussion they follow.
pub const ANSWER: &str = "activity_forum.answer";

/// What happened in a day.
pub const SUMMARY: &str = "activity_forum.summary";

/// A type of notification.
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

/// The types of notification of this plugin.
pub const TYPES: &[NotificationTypeDeclaration] = &[
    told(
        ANNOUNCEMENT,
        "A new announcement in a course",
        &["inbox", "email"],
    ),
    told(DISCUSSION, "A new discussion in a forum", &["inbox"]),
    told(ANSWER, "A new message in a discussion you follow", &["inbox"]),
    told(
        SUMMARY,
        "What happened in a day in the forums you follow",
        &["inbox", "email"],
    ),
];
