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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The events plugins publishes: each step of the life of a plugin, and the publishers that are trusted. All of them
//! are written in the log of the activity of the campus.

use kampus_module::EventDeclaration;

/// A plugin was installed.
pub const INSTALLED: &str = "plugins.installed";

/// A new version of a plugin took the place of the one before.
pub const UPGRADED: &str = "plugins.upgraded";

/// A plugin started to run.
pub const ENABLED: &str = "plugins.enabled";

/// A plugin stopped running.
pub const DISABLED: &str = "plugins.disabled";

/// A plugin was removed with its data.
pub const REMOVED: &str = "plugins.removed";

/// A plugin failed several times in a row and was disabled.
pub const FAILED: &str = "plugins.failed";

/// A publisher is trusted.
pub const PUBLISHER_ADDED: &str = "plugins.publisher_added";

/// A publisher is trusted no more.
pub const PUBLISHER_REMOVED: &str = "plugins.publisher_removed";

/// A declaration of an event.
const fn declared(
    code: &'static str,
    summary: &'static str,
    fields: &'static [&'static str],
) -> EventDeclaration {
    EventDeclaration {
        code,
        version: 1,
        summary,
        fields,
        audited: true,
        personal_fields: &[],
    }
}

/// The events of this module.
pub const EVENTS: &[EventDeclaration] = &[
    declared(
        INSTALLED,
        "A plugin was installed, with what it was granted",
        &["plugin", "component", "version", "capabilities"],
    ),
    declared(
        UPGRADED,
        "A new version of a plugin took the place of the one before",
        &["plugin", "component", "version", "from", "capabilities"],
    ),
    declared(
        ENABLED,
        "A plugin started to run",
        &["plugin", "component", "version"],
    ),
    declared(
        DISABLED,
        "A plugin stopped running; its data stays",
        &["plugin", "component", "version", "reason"],
    ),
    declared(
        REMOVED,
        "A plugin was removed with its data",
        &["plugin", "component", "version"],
    ),
    declared(
        FAILED,
        "A plugin failed several times in a row and was disabled",
        &["plugin", "component", "version", "kind", "during"],
    ),
    declared(PUBLISHER_ADDED, "A publisher is trusted", &["publisher", "name"]),
    declared(
        PUBLISHER_REMOVED,
        "A publisher is trusted no more",
        &["publisher", "name"],
    ),
];
