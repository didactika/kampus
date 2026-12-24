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

use crate::bindings::{local, widget};
use crate::plugin::{Action, Happened, Page, Pages, Place, Widget, written};
use crate::problem::Result;

/// A document of the campus.
fn document(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_default()
}

/// Answers what every plugin does, in the world of its type.
macro_rules! common {
    ($exported:ident, $trait:ident, $world:ident) => {
        impl<P: $trait> $world::exports::kampus::plugin::lifecycle::Guest for $exported<P> {
            fn installed() -> Result<()> {
                P::installed()
            }

            fn upgraded(from_version: String) -> Result<()> {
                P::upgraded(&from_version)
            }
        }

        impl<P: $trait> $world::exports::kampus::plugin::listener::Guest for $exported<P> {
            fn handle(event: $world::exports::kampus::plugin::listener::Happened) -> Result<()> {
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

        impl<P: $trait> $world::exports::kampus::plugin::worker::Guest for $exported<P> {
            fn run(name: String, payload: String) -> Result<()> {
                P::run(&name, &document(&payload))
            }
        }
    };
}

/// A widget, as its world exports it.
#[derive(Debug)]
pub struct Widgets<P>(PhantomData<P>);

common!(Widgets, Widget, widget);

impl<P: Widget> widget::exports::kampus::plugin::widget::Guest for Widgets<P> {
    fn render(place: widget::exports::kampus::plugin::widget::Place) -> Result<String> {
        written(&P::render(&at(place))?)
    }

    fn act(
        place: widget::exports::kampus::plugin::widget::Place,
        name: String,
        input: String,
    ) -> Result<widget::kampus::plugin::types::Answer> {
        let action = Action {
            name,
            sent: document(&input),
        };
        P::act(&at(place), &action)?.into_wit()
    }
}

/// Where a widget is.
fn at(place: widget::exports::kampus::plugin::widget::Place) -> Place {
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

common!(Local, Pages, local);

impl<P: Pages> local::exports::kampus::plugin::pages::Guest for Local<P> {
    fn render(page: local::exports::kampus::plugin::pages::Page) -> Result<String> {
        written(&P::render(&opened(page))?)
    }

    fn act(
        page: local::exports::kampus::plugin::pages::Page,
        name: String,
        input: String,
    ) -> Result<widget::kampus::plugin::types::Answer> {
        let action = Action {
            name,
            sent: document(&input),
        };
        P::act(&opened(page), &action)?.into_wit()
    }
}

/// The page somebody opens.
fn opened(page: local::exports::kampus::plugin::pages::Page) -> Page {
    Page {
        name: page.name,
        path: page.path,
        query: page.query,
    }
}

/// Makes a type the widget of this plugin: `kampus_sdk::widget!(Reminders);`, once in the crate.
#[macro_export]
macro_rules! widget {
    ($plugin:ty) => {
        /// The widget, as the campus runs it.
        #[doc(hidden)]
        type KampusWidget = $crate::export::Widgets<$plugin>;
        $crate::bindings::widget::export!(KampusWidget with_types_in $crate::bindings::widget);
    };
}

/// Makes a type the pages of this plugin: `kampus_sdk::pages!(Suggestions);`, once in the crate.
#[macro_export]
macro_rules! pages {
    ($plugin:ty) => {
        /// The pages, as the campus runs them.
        #[doc(hidden)]
        type KampusPages = $crate::export::Local<$plugin>;
        $crate::bindings::local::export!(KampusPages with_types_in $crate::bindings::local);
    };
}
