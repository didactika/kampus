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

//! What happens in a forum. None says what was written.

use kampus_module::EventDeclaration;

/// Somebody wrote a message: an answer, or the first of a discussion.
pub const WRITTEN: &str = "activity_forum.message_written";

/// A message changed.
pub const EDITED: &str = "activity_forum.message_edited";

/// A message was deleted.
pub const DELETED: &str = "activity_forum.message_deleted";

/// A discussion was deleted with its messages.
pub const DISCUSSION_DELETED: &str = "activity_forum.discussion_deleted";

/// A discussion was put before the others, or back among them, closed or opened again.
pub const DISCUSSION_CHANGED: &str = "activity_forum.discussion_changed";

/// What is told of a message: `private` says that it is an answer for one person, and `to` for whom.
const MESSAGE: &[&str] = &[
    "module",
    "course",
    "discussion",
    "message",
    "account",
    "private",
    "to",
];

/// The events of this plugin.
pub const EVENTS: &[EventDeclaration] = &[
    EventDeclaration {
        code: WRITTEN,
        version: 1,
        summary: "Somebody wrote a message in a forum",
        fields: MESSAGE,
        audited: false,
        personal_fields: &["account", "to"],
    },
    EventDeclaration {
        code: EDITED,
        version: 1,
        summary: "A message of a forum changed",
        fields: MESSAGE,
        audited: true,
        personal_fields: &["account", "to"],
    },
    EventDeclaration {
        code: DELETED,
        version: 1,
        summary: "A message of a forum was deleted",
        fields: MESSAGE,
        audited: true,
        personal_fields: &["account", "to"],
    },
    EventDeclaration {
        code: DISCUSSION_DELETED,
        version: 1,
        summary: "A discussion of a forum was deleted with its messages",
        fields: &["module", "course", "discussion", "account"],
        audited: true,
        personal_fields: &["account"],
    },
    EventDeclaration {
        code: DISCUSSION_CHANGED,
        version: 1,
        summary: "A discussion of a forum was put first, closed or opened again",
        fields: &["module", "course", "discussion", "pinned", "closed"],
        audited: true,
        personal_fields: &[],
    },
];
