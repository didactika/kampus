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

//! The interfaces of `wit/kampus.wit`, as the component of a plugin sees them: what every plugin asks and answers, and
//! then what each type answers. A component exports the interfaces of both, which the encoder joins in one world.
#![allow(
    unsafe_code,
    missing_docs,
    unreachable_pub,
    clippy::all,
    clippy::pedantic,
    clippy::missing_docs_in_private_items,
    reason = "written by the macro of the interfaces"
)]

/// What every plugin may ask of the campus, and what every plugin answers.
pub mod plugin {
    wit_bindgen::generate!({
        path: "../plugin-host/wit",
        world: "plugin",
        pub_export_macro: true,
        additional_derives: [PartialEq],
    });
}

/// What a widget answers besides.
pub mod widget {
    wit_bindgen::generate!({
        path: "../plugin-host/wit",
        inline: "package kampus:sdk-widget; world widget { export kampus:plugin/widget@1.0.0; }",
        world: "widget",
        pub_export_macro: true,
        additional_derives: [PartialEq],
        with: { "kampus:plugin/types@1.0.0": super::plugin::kampus::plugin::types },
    });
}

/// What a local plugin answers besides.
pub mod local {
    wit_bindgen::generate!({
        path: "../plugin-host/wit",
        inline: "package kampus:sdk-local; world local { export kampus:plugin/pages@1.0.0; }",
        world: "local",
        pub_export_macro: true,
        additional_derives: [PartialEq],
        with: { "kampus:plugin/types@1.0.0": super::plugin::kampus::plugin::types },
    });
}
