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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The interfaces of `wit/kampus.wit`, as the engine sees them.
#![allow(
    unsafe_code,
    missing_docs,
    unreachable_pub,
    clippy::all,
    clippy::pedantic,
    clippy::missing_docs_in_private_items,
    reason = "written by the macro of the engine from the interfaces"
)]

wasmtime::component::bindgen!({
    path: "wit",
    world: "plugin",
    imports: { default: async | trappable },
    exports: { default: async },
    additional_derives: [PartialEq],
});

/// The world of a widget, with the interfaces of every plugin taken from above.
pub mod widget {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "widget-plugin",
        imports: { default: async | trappable },
        exports: { default: async },
        with: {
            "kampus:plugin/types": super::kampus::plugin::types,
            "kampus:plugin/context": super::kampus::plugin::context,
            "kampus:plugin/permissions": super::kampus::plugin::permissions,
            "kampus:plugin/settings": super::kampus::plugin::settings,
            "kampus:plugin/strings": super::kampus::plugin::strings,
            "kampus:plugin/log": super::kampus::plugin::log,
            "kampus:plugin/storage": super::kampus::plugin::storage,
            "kampus:plugin/events": super::kampus::plugin::events,
            "kampus:plugin/jobs": super::kampus::plugin::jobs,
            "kampus:plugin/files": super::kampus::plugin::files,
            "kampus:plugin/courses": super::kampus::plugin::courses,
            "kampus:plugin/people": super::kampus::plugin::people,
            "kampus:plugin/http": super::kampus::plugin::http,
        },
    });
}

/// The world of a local plugin, with the interfaces of every plugin taken from above.
pub mod local {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "local-plugin",
        imports: { default: async | trappable },
        exports: { default: async },
        with: {
            "kampus:plugin/types": super::kampus::plugin::types,
            "kampus:plugin/context": super::kampus::plugin::context,
            "kampus:plugin/permissions": super::kampus::plugin::permissions,
            "kampus:plugin/settings": super::kampus::plugin::settings,
            "kampus:plugin/strings": super::kampus::plugin::strings,
            "kampus:plugin/log": super::kampus::plugin::log,
            "kampus:plugin/storage": super::kampus::plugin::storage,
            "kampus:plugin/events": super::kampus::plugin::events,
            "kampus:plugin/jobs": super::kampus::plugin::jobs,
            "kampus:plugin/files": super::kampus::plugin::files,
            "kampus:plugin/courses": super::kampus::plugin::courses,
            "kampus:plugin/people": super::kampus::plugin::people,
            "kampus:plugin/http": super::kampus::plugin::http,
        },
    });
}
