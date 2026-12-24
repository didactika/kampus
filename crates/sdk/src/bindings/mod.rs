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
// @package   kampus-sdk
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The interfaces of `wit/kampus.wit`, as the component of a plugin sees them.
#![allow(
    unsafe_code,
    missing_docs,
    unreachable_pub,
    clippy::all,
    clippy::pedantic,
    clippy::missing_docs_in_private_items,
    reason = "written by the macro of the interfaces"
)]

/// The world of a widget, with what every plugin may ask of the campus.
pub mod widget {
    wit_bindgen::generate!({
        path: "../plugin-host/wit",
        world: "widget-plugin",
        pub_export_macro: true,
        additional_derives: [PartialEq],
    });
}

/// The world of a local plugin, with what every plugin may ask of the campus taken from above.
pub mod local {
    wit_bindgen::generate!({
        path: "../plugin-host/wit",
        world: "local-plugin",
        pub_export_macro: true,
        additional_derives: [PartialEq],
        with: {
            "kampus:plugin/types@1.0.0": super::widget::kampus::plugin::types,
            "kampus:plugin/context@1.0.0": super::widget::kampus::plugin::context,
            "kampus:plugin/permissions@1.0.0": super::widget::kampus::plugin::permissions,
            "kampus:plugin/settings@1.0.0": super::widget::kampus::plugin::settings,
            "kampus:plugin/strings@1.0.0": super::widget::kampus::plugin::strings,
            "kampus:plugin/log@1.0.0": super::widget::kampus::plugin::log,
            "kampus:plugin/storage@1.0.0": super::widget::kampus::plugin::storage,
            "kampus:plugin/events@1.0.0": super::widget::kampus::plugin::events,
            "kampus:plugin/jobs@1.0.0": super::widget::kampus::plugin::jobs,
            "kampus:plugin/files@1.0.0": super::widget::kampus::plugin::files,
            "kampus:plugin/courses@1.0.0": super::widget::kampus::plugin::courses,
            "kampus:plugin/people@1.0.0": super::widget::kampus::plugin::people,
            "kampus:plugin/http@1.0.0": super::widget::kampus::plugin::http,
        },
    });
}
