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

//! What stands between the interfaces of the campus and the traits of a plugin.

use std::marker::PhantomData;

use serde_json::Value;

use crate::bindings::local::exports::kampus::plugin::pages;
use crate::bindings::plugin::exports::kampus::plugin::{lifecycle, listener, worker};
use crate::bindings::plugin::kampus::plugin::types;
use crate::bindings::widget::exports::kampus::plugin::widget;
use crate::plugin::{Action, Happened, Page, Pages, Place, Plugin, Widget, written};
use crate::problem::Result;

/// A document of the campus.
fn document(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_default()
}

/// A plugin of any type, as every world exports it.
#[derive(Debug)]
pub struct Common<P>(PhantomData<P>);

impl<P: Plugin> lifecycle::Guest for Common<P> {
    fn installed() -> Result<()> {
        P::installed()
    }

    fn upgraded(from_version: String) -> Result<()> {
        P::upgraded(&from_version)
    }
}

impl<P: Plugin> listener::Guest for Common<P> {
    fn handle(event: listener::Happened) -> Result<()> {
        P::happened(&Happened {
            id: event.id,
            code: event.code,
            actor: event.actor,
            object: event.object,
            payload: document(&event.payload),
            at: event.at,
        })
    }
}

impl<P: Plugin> worker::Guest for Common<P> {
    fn run(name: String, payload: String) -> Result<()> {
        P::run(&name, &document(&payload))
    }
}

/// A widget, as its world exports it.
#[derive(Debug)]
pub struct Widgets<P>(PhantomData<P>);

impl<P: Widget> widget::Guest for Widgets<P> {
    fn render(place: widget::Place) -> Result<String> {
        written(&P::render(&at(place))?)
    }

    fn act(place: widget::Place, name: String, input: String) -> Result<types::Answer> {
        let action = Action {
            name,
            sent: document(&input),
        };
        P::act(&at(place), &action)?.into_wit()
    }
}

/// Where a widget is.
fn at(place: widget::Place) -> Place {
    Place {
        page_kind: place.page_kind,
        width: place.width,
        height: place.height,
        settings: document(&place.settings),
    }
}

/// A local plugin, as its world exports it.
#[derive(Debug)]
pub struct Local<P>(PhantomData<P>);

impl<P: Pages> pages::Guest for Local<P> {
    fn render(page: pages::Page) -> Result<String> {
        written(&P::render(&opened(page))?)
    }

    fn act(page: pages::Page, name: String, input: String) -> Result<types::Answer> {
        let action = Action {
            name,
            sent: document(&input),
        };
        P::act(&opened(page), &action)?.into_wit()
    }
}

/// The page somebody opens.
fn opened(page: pages::Page) -> Page {
    Page {
        name: page.name,
        path: page.path,
        query: page.query,
    }
}

/// Makes a type the plugin, whatever its type.
#[doc(hidden)]
#[macro_export]
macro_rules! common {
    ($plugin:ty) => {
        /// The plugin, as the campus runs it.
        type KampusPlugin = $crate::export::Common<$plugin>;
        $crate::bindings::plugin::export!(KampusPlugin with_types_in $crate::bindings::plugin);
    };
}

/// Makes a type the widget of this plugin: `kampus_sdk::widget!(Reminders);`, once in the crate.
#[macro_export]
macro_rules! widget {
    ($plugin:ty) => {
        $crate::common!($plugin);
        /// The widget, as the campus runs it.
        type KampusWidget = $crate::export::Widgets<$plugin>;
        $crate::bindings::widget::export!(KampusWidget with_types_in $crate::bindings::widget);
    };
}

/// Makes a type the pages of this plugin: `kampus_sdk::pages!(Suggestions);`, once in the crate.
#[macro_export]
macro_rules! pages {
    ($plugin:ty) => {
        $crate::common!($plugin);
        /// The pages, as the campus runs them.
        type KampusPages = $crate::export::Local<$plugin>;
        $crate::bindings::local::export!(KampusPages with_types_in $crate::bindings::local);
    };
}
