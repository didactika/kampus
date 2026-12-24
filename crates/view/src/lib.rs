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
// @package   kampus-view
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Views of installable plugins. A plugin sends no HTML, no styles and no scripts: it answers a [`View`], a tree of a
//! few kinds of element that say what to show, and the campus draws it with its own components, so it looks, reads and
//! works as the rest of the campus. Whoever writes a plugin makes one with the builders of [`element`] and [`form`];
//! whoever draws one checks it first with [`View::check`].

mod check;
pub mod element;
pub mod form;

pub use check::{MAX_DEPTH, MAX_ELEMENTS, MAX_TEXT, is_path, is_place};
pub use element::{
    Badge, Button, Column, Columns, Confirm, Day, Element, Fact, Facts, Heading, Image, Item, Level, Link,
    List, Moment, Notice, Number, Pages, Press, Progress, Row, Section, Style, Table, Telling, Text, Tone,
    Weight,
};
pub use form::{Choice, Field, Form, Input};

use serde::{Deserialize, Serialize};

/// The version of the views this crate knows.
pub const VERSION: u32 = 1;

/// What a page or a widget shows. One with nothing in it shows nothing: a widget then leaves no room behind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct View {
    /// The version of its elements.
    #[serde(default = "version")]
    pub version: u32,
    /// Its title: that of the page or, in a widget, the heading over its content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What it shows, from top to bottom.
    #[serde(default)]
    pub body: Vec<Element>,
}

/// The version of a view that says none.
const fn version() -> u32 {
    VERSION
}

impl Default for View {
    fn default() -> Self {
        Self {
            version: VERSION,
            title: None,
            body: Vec::new(),
        }
    }
}

impl View {
    /// A view with nothing in it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same with a title.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The same with an element more.
    #[must_use]
    pub fn with(mut self, element: impl Into<Element>) -> Self {
        self.body.push(element.into());
        self
    }

    /// The same with more elements.
    #[must_use]
    pub fn with_all<E: Into<Element>>(mut self, elements: impl IntoIterator<Item = E>) -> Self {
        self.body.extend(elements.into_iter().map(Into::into));
        self
    }

    /// Whether it shows nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.body.is_empty()
    }
}
