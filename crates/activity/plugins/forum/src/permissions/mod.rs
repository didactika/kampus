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

//! What may be done in a forum: start discussions and answer, lead it, and keep it in order.

use kampus_module::{PermissionDeclaration, PermissionKind, Risk, ScopeKind};

pub mod templates;

pub use templates::TEMPLATES;

/// Starts discussions where everybody may.
pub const START: &str = "activity_forum.discussion.start";

/// Leads: starts discussions in forums of announcements and of questions, where it reads every answer, and is held to no
/// limit.
pub const LEAD: &str = "activity_forum.discussion.lead";

/// Answers in a discussion.
pub const ANSWER: &str = "activity_forum.message.answer";

/// Answers to one person alone, and reads such answers of others.
pub const ANSWER_PRIVATELY: &str = "activity_forum.message.answer_privately";

/// Changes and deletes the messages of others.
pub const MANAGE: &str = "activity_forum.message.manage";

/// Keeps a discussion before the others.
pub const PIN: &str = "activity_forum.discussion.pin";

/// Closes a discussion, and writes in a closed one.
pub const CLOSE: &str = "activity_forum.discussion.close";

/// A permission of this plugin.
const fn permission(code: &'static str, risks: &'static [Risk]) -> PermissionDeclaration {
    PermissionDeclaration {
        code,
        kind: PermissionKind::Write,
        risks,
        lowest_kind: ScopeKind::Activity,
    }
}

/// The permissions of this plugin.
pub const PERMISSIONS: &[PermissionDeclaration] = &[
    permission(START, &[]),
    permission(LEAD, &[]),
    permission(ANSWER, &[]),
    permission(ANSWER_PRIVATELY, &[Risk::PersonalData]),
    permission(MANAGE, &[Risk::PersonalData]),
    permission(PIN, &[]),
    permission(CLOSE, &[]),
];
