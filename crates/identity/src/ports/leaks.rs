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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Whether a password is known to whoever guesses passwords. The answer comes from a list this build carries, so nothing
//! about a password leaves the server; an installation that knows more passwords, such as one with the whole of a
//! public collection at hand, implements [`LeakedPasswords`] and gives it to
//! [`Identity::with_leaked_passwords`](crate::Identity::with_leaked_passwords).

use async_trait::async_trait;
use kampus_common::Result;

/// The most used passwords, one a line in lower case and in order.
const COMMON: &str = include_str!("../../assets/common-passwords.txt");

/// How many characters added at the ends of a common password still leave it common.
const ADDED: usize = 4;

/// Tells the passwords that are known.
#[async_trait]
pub trait LeakedPasswords: Send + Sync {
    /// Whether a password is known. It is asked for each new password, in the transaction that sets it, so an answer
    /// that comes from outside must be quick; an error refuses the change.
    async fn is_leaked(&self, password: &str) -> Result<bool>;
}

/// The passwords most used by people, kept in this build: one of them in any case, or with up to four digits or signs
/// added at its ends, such as a year.
#[derive(Debug, Clone, Copy, Default)]
pub struct CommonPasswords;

#[async_trait]
impl LeakedPasswords for CommonPasswords {
    async fn is_leaked(&self, password: &str) -> Result<bool> {
        let password = password.to_lowercase();
        let word = password.trim_matches(|c: char| !c.is_alphabetic());
        let added = password.chars().count() - word.chars().count();
        Ok(is_common(&password) || (added <= ADDED && is_common(word)))
    }
}

/// Whether the list holds a word, by halves.
fn is_common(word: &str) -> bool {
    let (mut from, mut to) = (0, COMMON.len());
    while from < to {
        let middle = from + (to - from) / 2;
        let start = COMMON[..middle].rfind('\n').map_or(0, |at| at + 1).max(from);
        let end = COMMON[middle..].find('\n').map_or(COMMON.len(), |at| middle + at);
        match COMMON[start..end].cmp(word) {
            std::cmp::Ordering::Equal => return true,
            std::cmp::Ordering::Less => from = end + 1,
            std::cmp::Ordering::Greater => to = start,
        }
    }
    false
}
