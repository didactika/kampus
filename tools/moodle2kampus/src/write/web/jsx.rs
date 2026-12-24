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

//! Pieces of JSX and their form: what fits on a line stays on one, and what does not has each piece on its own.

/// The longest line.
const WIDTH: usize = 140;

/// A piece of JSX.
#[derive(Debug, Clone)]
pub(super) enum Jsx {
    /// An expression, a text or an element without anything inside.
    Leaf(String),
    /// Pieces between an opening and an ending: an element, or an expression with elements inside.
    Around {
        /// The opening.
        open: String,
        /// The pieces.
        inside: Vec<Jsx>,
        /// The ending.
        close: String,
    },
}

impl Jsx {
    /// An element with its attributes and its pieces.
    pub(super) fn tag(name: &str, attributes: &str, inside: Vec<Self>) -> Self {
        let open = if attributes.is_empty() {
            name.to_owned()
        } else {
            format!("{name} {attributes}")
        };
        if inside.is_empty() {
            Self::Leaf(format!("<{open} />"))
        } else {
            Self::Around {
                open: format!("<{open}>"),
                inside,
                close: format!("</{name}>"),
            }
        }
    }

    /// Pieces as one: the only one when it is an element, or all of them between `<>` and `</>`.
    pub(super) fn one(mut pieces: Vec<Self>) -> Self {
        if pieces.len() == 1 && pieces[0].opening().starts_with('<') {
            return pieces.remove(0);
        }
        Self::Around {
            open: "<>".to_owned(),
            inside: pieces,
            close: "</>".to_owned(),
        }
    }

    /// How it starts.
    fn opening(&self) -> &str {
        match self {
            Self::Leaf(text) => text,
            Self::Around { open, .. } => open,
        }
    }

    /// Whether it is an element, which an attribute can be added to.
    pub(super) fn is_element(&self) -> bool {
        let opening = self.opening();
        opening.starts_with('<') && !opening.starts_with("<>")
    }

    /// The element with an attribute more, before the others.
    pub(super) fn with(mut self, attribute: &str) -> Self {
        let text = match &mut self {
            Self::Leaf(text) => text,
            Self::Around { open, .. } => open,
        };
        let end = text.find([' ', '>']).unwrap_or(text.len());
        text.insert_str(end, &format!(" {attribute}"));
        self
    }

    /// It on one line.
    fn flat(&self) -> String {
        match self {
            Self::Leaf(text) => text.clone(),
            Self::Around { open, inside, close } => {
                let inside: String = inside.iter().map(Self::flat).collect();
                format!("{open}{inside}{close}")
            }
        }
    }

    /// Whether something in it is told apart by being on a line of its own.
    fn is_long(&self) -> bool {
        match self {
            Self::Leaf(text) => text.starts_with("{/*"),
            Self::Around { open, inside, .. } => {
                open.ends_with('(')
                    || inside.iter().any(Self::is_long)
                    || inside.iter().filter(|p| p.is_element()).count() > 1
            }
        }
    }

    /// Writes it with an indentation.
    pub(super) fn write(&self, indentation: usize, text: &mut String) {
        let space = " ".repeat(indentation);
        let flat = self.flat();
        if !self.is_long() && flat.chars().count() + indentation <= WIDTH {
            text.push_str(&format!("{space}{flat}\n"));
            return;
        }
        match self {
            Self::Leaf(leaf) => text.push_str(&format!("{space}{leaf}\n")),
            Self::Around { open, inside, close } => {
                text.push_str(&format!("{space}{open}\n"));
                for piece in inside {
                    piece.write(indentation + 2, text);
                }
                text.push_str(&format!("{space}{close}\n"));
            }
        }
    }
}
