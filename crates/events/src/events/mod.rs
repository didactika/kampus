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
// @package   kampus-events
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The event types this module declares: `events.any`, which is never published, a listener of it receives every event of
//! every module, as rules do; and what operators do with the deliveries that failed.

use kampus_module::EventDeclaration;

/// The type a listener names to receive every event; publishing it is refused.
pub const ANY: &str = "events.any";

/// Someone had failed deliveries run again: how many, of one event or listener when only theirs.
pub const DELIVERIES_RETRIED: &str = "events.deliveries_retried";

/// The event types of this module.
pub const EVENTS: &[EventDeclaration] = &[
    EventDeclaration {
        code: ANY,
        version: 1,
        summary: "Any event: a listener of it receives every event; it is never published",
        fields: &[],
        audited: false,
        personal_fields: &[],
    },
    EventDeclaration {
        code: DELIVERIES_RETRIED,
        version: 1,
        summary: "Someone had failed deliveries run again",
        fields: &["listener", "event", "deliveries"],
        audited: true,
        personal_fields: &[],
    },
];
