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
// @package   kampus-question-numerical
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A number as people write it, in any of the ways of the languages of a campus.

use rust_decimal::Decimal;

/// Whether a character only groups the digits: a space of any kind or an apostrophe.
fn groups(character: char) -> bool {
    character.is_whitespace() || matches!(character, '\'' | '\u{2019}')
}

/// The number somebody wrote: `3.14`, `3,14`, `1 000,5`, `1.234,5`, `-2` or `6.02e23`. The last point or comma is the
/// decimal mark, unless there are several of it, which then group the digits.
#[must_use]
pub fn read(written: &str) -> Option<Decimal> {
    let written: String = written
        .trim()
        .chars()
        .filter(|c| !groups(*c))
        .map(|c| if c == '\u{2212}' { '-' } else { c })
        .collect();
    let (number, power) = match written.split_once(['e', 'E']) {
        Some((number, power)) => (number.to_owned(), Some(power.to_owned())),
        None => (written, None),
    };
    let mark = number.rfind(['.', ',']).filter(|at| {
        let mark = &number[*at..=*at];
        number.matches(mark).count() == 1
    });
    let plain: String = number
        .char_indices()
        .filter_map(|(at, c)| match c {
            '.' | ',' if Some(at) == mark => Some('.'),
            '.' | ',' => None,
            other => Some(other),
        })
        .collect();
    let digits = plain.trim_start_matches(['-', '+']);
    if !digits.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        || !digits.contains(|c: char| c.is_ascii_digit())
    {
        return None;
    }
    match power {
        Some(power) => Decimal::from_scientific(&format!("{plain}e{power}")).ok(),
        None => plain.parse().ok(),
    }
}
