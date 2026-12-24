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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The views of a converted plugin: a tree of what a template shows, free of the way it is drawn.

use serde::Serialize;

/// A piece of a view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "element", rename_all = "snake_case")]
pub enum Element {
    /// Pieces one under another.
    Stack {
        /// The pieces.
        children: Vec<Element>,
    },
    /// Pieces side by side.
    Row {
        /// The pieces.
        children: Vec<Element>,
    },
    /// A heading.
    Heading {
        /// Its level, from 1 to 6.
        level: u8,
        /// What it says.
        children: Vec<Element>,
    },
    /// A paragraph, or a piece of text with a role.
    Text {
        /// Whether it is said more quietly.
        quiet: bool,
        /// What it says.
        children: Vec<Element>,
    },
    /// Fixed text.
    Literal {
        /// The text.
        text: String,
    },
    /// A text of the plugin.
    Message {
        /// Its key.
        key: String,
        /// The names of its values, each with its path in the data.
        values: Vec<(String, String)>,
    },
    /// A value.
    Value {
        /// Its path in the data.
        path: String,
        /// Whether it is written as HTML, which only cleaned text may be.
        html: bool,
    },
    /// A list.
    List {
        /// Its pieces.
        children: Vec<Element>,
    },
    /// An element of a list.
    Item {
        /// Its pieces.
        children: Vec<Element>,
    },
    /// A table.
    Table {
        /// Its rows, those of the head first.
        rows: Vec<Element>,
    },
    /// A row of a table.
    Cells {
        /// Whether it is of the head.
        head: bool,
        /// Its cells.
        cells: Vec<Element>,
    },
    /// A link.
    Link {
        /// Where it goes: text and values, joined.
        to: Vec<Element>,
        /// What it says.
        children: Vec<Element>,
    },
    /// A button.
    Button {
        /// What it does, when the template says it.
        action: Option<String>,
        /// Whether it is the main one.
        main: bool,
        /// What it says.
        children: Vec<Element>,
    },
    /// A label of a few characters.
    Badge {
        /// What it says.
        children: Vec<Element>,
    },
    /// An icon.
    Icon {
        /// Its name in Kampus.
        name: String,
    },
    /// A message that stands out.
    Notice {
        /// Its tone: `info`, `success`, `warning` or `error`.
        tone: &'static str,
        /// What it says.
        children: Vec<Element>,
    },
    /// The same pieces for each element of a list, or once for an object or a value that holds.
    Each {
        /// The path of the list or the value.
        path: String,
        /// The pieces.
        children: Vec<Element>,
    },
    /// Pieces for when a value is empty.
    Without {
        /// The path of the value.
        path: String,
        /// The pieces.
        children: Vec<Element>,
    },
    /// Another view.
    View {
        /// Its name.
        name: String,
    },
    /// Something a person has to do.
    Pending {
        /// What it is.
        what: String,
    },
}

/// A view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct View {
    /// The template it comes from.
    pub source: String,
    /// Its name.
    pub name: String,
    /// What it shows.
    pub summary: String,
    /// Its pieces.
    pub root: Vec<Element>,
    /// An example of its data, when the template gives one.
    pub example: Option<serde_json::Value>,
}

impl Element {
    /// The pieces inside it.
    #[must_use]
    pub fn inside(&self) -> &[Self] {
        match self {
            Self::Stack { children }
            | Self::Row { children }
            | Self::Heading { children, .. }
            | Self::Text { children, .. }
            | Self::List { children }
            | Self::Item { children }
            | Self::Link { children, .. }
            | Self::Button { children, .. }
            | Self::Badge { children }
            | Self::Notice { children, .. }
            | Self::Each { children, .. }
            | Self::Without { children, .. } => children,
            Self::Table { rows } => rows,
            Self::Cells { cells, .. } => cells,
            Self::Literal { .. }
            | Self::Message { .. }
            | Self::Value { .. }
            | Self::Icon { .. }
            | Self::View { .. }
            | Self::Pending { .. } => &[],
        }
    }

    /// Calls `visit` with it and every piece inside it.
    pub fn visit(&self, visit: &mut dyn FnMut(&Self)) {
        visit(self);
        for child in self.inside() {
            child.visit(visit);
        }
        if let Self::Link { to, .. } = self {
            for piece in to {
                piece.visit(visit);
            }
        }
    }

    /// The same, to change them.
    pub fn visit_mut(&mut self, visit: &mut dyn FnMut(&mut Self)) {
        visit(self);
        let inside = match self {
            Self::Stack { children }
            | Self::Row { children }
            | Self::Heading { children, .. }
            | Self::Text { children, .. }
            | Self::List { children }
            | Self::Item { children }
            | Self::Button { children, .. }
            | Self::Badge { children }
            | Self::Notice { children, .. }
            | Self::Each { children, .. }
            | Self::Without { children, .. } => children,
            Self::Table { rows } => rows,
            Self::Cells { cells, .. } => cells,
            Self::Link { to, children } => {
                for piece in to {
                    piece.visit_mut(visit);
                }
                children
            }
            Self::Literal { .. }
            | Self::Message { .. }
            | Self::Value { .. }
            | Self::Icon { .. }
            | Self::View { .. }
            | Self::Pending { .. } => return,
        };
        for child in inside {
            child.visit_mut(visit);
        }
    }
}
