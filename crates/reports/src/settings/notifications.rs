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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The types of notification reports declares.

use kampus_module::NotificationTypeDeclaration;

/// A report that is sent to the person is ready.
pub const SENT: &str = "reports.sent";

/// A report the person had sent did not reach somebody.
pub const NOT_SENT: &str = "reports.not_sent";

/// A report the person had sent is sent no more.
pub const STOPPED: &str = "reports.stopped";

/// The types of this module.
pub const TYPES: &[NotificationTypeDeclaration] = &[
    NotificationTypeDeclaration {
        code: SENT,
        summary: "A report that is sent to you is ready",
        channels: &["inbox", "email"],
        required: false,
    },
    NotificationTypeDeclaration {
        code: NOT_SENT,
        summary: "A report you have sent did not reach everybody",
        channels: &["inbox"],
        required: false,
    },
    NotificationTypeDeclaration {
        code: STOPPED,
        summary: "A report you had sent is no longer sent",
        channels: &["inbox"],
        required: false,
    },
];
