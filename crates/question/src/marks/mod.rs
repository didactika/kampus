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
// @package   kampus-question
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
//! What the answers of a question are worth: parts of its mark, from -1 to 1, which every type that lets a teacher write
//! them checks and adds in the same way.

use kampus_common::{Error, FieldError, Result};
use rust_decimal::Decimal;

/// The decimals a part may be written with: enough for a third.
const DECIMALS: u32 = 5;

/// How far the parts of the right answers may be from the whole mark: three thirds of five decimals are not one.
const SLACK: Decimal = Decimal::from_parts(1, 0, 0, false, 3);

/// Whether a number is a part of a mark: from -1 to 1, with five decimals at most.
#[must_use]
pub fn is_part(part: Decimal) -> bool {
    part.abs() <= Decimal::ONE && part.normalize().scale() <= DECIMALS
}

/// Whether some parts make a whole mark.
#[must_use]
pub fn are_whole(parts: impl IntoIterator<Item = Decimal>) -> bool {
    let sum: Decimal = parts.into_iter().filter(|p| *p > Decimal::ZERO).sum();
    (sum - Decimal::ONE).abs() <= SLACK
}

/// What some parts are worth together: from 0 to 1, and the whole mark when they are as good as it.
#[must_use]
pub fn together(parts: impl IntoIterator<Item = Decimal>) -> Decimal {
    let sum: Decimal = parts.into_iter().sum();
    if sum >= Decimal::ONE - SLACK {
        Decimal::ONE
    } else {
        sum.max(Decimal::ZERO)
    }
}

/// The error of a definition with fields that are wrong; nothing without any.
///
/// # Errors
///
/// `validation` (`questions.definition_invalid`) with the fields.
pub fn refuse(wrong: Vec<FieldError>) -> Result<()> {
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(Error::validation("questions.definition_invalid", wrong))
    }
}
