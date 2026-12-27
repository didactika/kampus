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
// @package   kampus-question-short-answer
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! How what somebody wrote is compared with the words a teacher accepts. Spaces before, after and repeated never count.

use kampus_common::text::fold::fold;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

/// How exact an answer must be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Compare {
    /// Capital letters and accents count.
    Exactly,
    /// Accents count, and capital letters do not.
    #[default]
    AnyCase,
    /// Neither counts.
    Loosely,
}

/// One character of a pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece {
    /// Any characters, or none.
    Anything,
    /// This one.
    One(char),
}

/// The pieces of the words of a teacher.
fn pieces(pattern: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut characters = pattern.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '\\' if characters.peek() == Some(&'*') => {
                characters.next();
                pieces.push(Piece::One('*'));
            }
            '*' if pieces.last() == Some(&Piece::Anything) => {}
            '*' => pieces.push(Piece::Anything),
            other => pieces.push(Piece::One(other)),
        }
    }
    pieces
}

/// The words of a teacher as an answer that fits them: with an ellipsis where anything goes.
pub(super) fn shown(pattern: &str) -> String {
    pieces(pattern)
        .into_iter()
        .map(|piece| match piece {
            Piece::Anything => '…',
            Piece::One(character) => character,
        })
        .collect()
}

/// Whether some characters fit some pieces: each `Anything` takes as few as it can, and gives way to the last one only.
fn matches(pieces: &[Piece], text: &[char]) -> bool {
    let (mut piece, mut at) = (0, 0);
    let mut back: Option<(usize, usize)> = None;
    while at < text.len() {
        match pieces.get(piece) {
            Some(Piece::Anything) => {
                back = Some((piece, at));
                piece += 1;
            }
            Some(Piece::One(character)) if *character == text[at] => {
                piece += 1;
                at += 1;
            }
            _ => {
                let Some((any, from)) = back else {
                    return false;
                };
                back = Some((any, from + 1));
                piece = any + 1;
                at = from + 1;
            }
        }
    }
    pieces[piece..].iter().all(|p| *p == Piece::Anything)
}

impl Compare {
    /// A text as it is compared.
    fn even(self, text: &str) -> String {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        match self {
            Self::Exactly => text.nfc().collect(),
            Self::AnyCase => text.nfc().collect::<String>().to_lowercase(),
            Self::Loosely => fold(&text),
        }
    }

    /// Whether what somebody wrote fits the words of a teacher.
    #[must_use]
    pub fn fits(self, pattern: &str, text: &str) -> bool {
        let text: Vec<char> = self.even(text).chars().collect();
        matches(&pieces(&self.even(pattern)), &text)
    }
}
