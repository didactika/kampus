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

//! Writes plugins that are installed on a running campus. A plugin is a WebAssembly component: this crate gives it the
//! interfaces of the campus as Rust functions, and the traits it implements.
//!
//! ```ignore
//! use kampus_sdk::prelude::*;
//!
//! struct Greeting;
//!
//! impl Plugin for Greeting {}
//!
//! impl Widget for Greeting {
//!     fn render(_: &Place) -> Result<View> {
//!         Ok(View::new().with(Text::new(text("hello"))))
//!     }
//! }
//!
//! kampus_sdk::widget!(Greeting);
//! ```
//!
//! What it may use of the campus is what its manifest, `kampus-plugin.toml`, asks for. `kampus plugin new` starts one,
//! `kampus plugin test` runs its tests and `kampus plugin pack` makes the package a campus installs.

#[doc(hidden)]
pub mod bindings;
mod campus;
#[doc(hidden)]
pub mod export;
pub mod http;
mod plugin;
mod problem;
pub mod storage;

pub use campus::{Caller, caller, log, may, new_id, scope, setting, signed_in, term, terms, text, text_with};
pub use kampus_view as view;
pub use plugin::{Action, Answer, Happened, Page, Pages, Place, Plugin, Widget};
pub use problem::{FieldProblem, Problem, ProblemKind, Result};

/// The courses, as whoever the plugin works for sees them. They need the capability `read:courses`.
pub use bindings::plugin::kampus::plugin::courses;
/// The files of the plugin in the scope of the call. They need the capability `files`.
pub use bindings::plugin::kampus::plugin::files;
/// The people, as whoever the plugin works for sees them. They need the capability `read:people`.
pub use bindings::plugin::kampus::plugin::people;

/// Everything a plugin usually needs.
pub mod prelude {
    pub use crate::view::{
        Badge, Button, Column, Columns, Day, Element, Fact, Facts, Field, Form, Heading, Image, Input, Item,
        Link, List, Moment, Notice, Number, Press, Progress, Row, Section, Table, Text, Tone, View, Weight,
    };
    pub use crate::{
        Action, Answer, Happened, Page, Pages, Place, Plugin, Problem, Result, Widget, caller, log, may,
        new_id, scope, setting, signed_in, storage, text, text_with,
    };
    pub use serde_json::{Value, json};
}
