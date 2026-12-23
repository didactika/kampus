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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The events notify publishes: a notification reached a person, or one of its deliveries was given up.

use kampus_module::EventDeclaration;

/// A notification was delivered to the inbox of a person.
pub const DELIVERED: &str = "notify.delivered";

/// The delivery of a notification by email or push was given up.
pub const DELIVERY_DEAD: &str = "notify.delivery_dead";

/// The events of this module.
pub const EVENTS: &[EventDeclaration] = &[
    EventDeclaration {
        code: DELIVERED,
        version: 1,
        summary: "A notification was delivered to the inbox of a person",
        fields: &["notification", "type", "recipient"],
        audited: false,
        personal_fields: &["recipient"],
    },
    EventDeclaration {
        code: DELIVERY_DEAD,
        version: 1,
        summary: "The delivery of a notification by email or push was given up",
        fields: &["notification", "type", "recipient", "channel", "error"],
        audited: false,
        personal_fields: &["recipient"],
    },
];
