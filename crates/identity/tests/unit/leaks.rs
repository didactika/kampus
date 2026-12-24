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

//! The most used passwords, as the list of the build answers for them.

use kampus_identity::{CommonPasswords, LeakedPasswords};

/// The list.
const LIST: &str = include_str!("../../assets/common-passwords.txt");

#[tokio::test]
async fn every_password_of_the_list_is_known_and_the_list_is_in_order() {
    let words: Vec<&str> = LIST.lines().collect();
    assert!(words.is_sorted(), "it is searched by halves");
    for word in &words {
        assert!(CommonPasswords.is_leaked(word).await.unwrap(), "{word}");
    }
}

#[tokio::test]
async fn a_common_password_stays_common_with_a_little_added() {
    for known in ["PASSWORD", "password2026", "12liverpool!!", "qwertyuiop123"] {
        assert!(CommonPasswords.is_leaked(known).await.unwrap(), "{known}");
    }
    for unknown in [
        "",
        "2026",
        "password20261",
        "a-long-and-quiet-river",
        "ñandú-del-monte",
        "~~~~~~~~~~~~~",
    ] {
        assert!(!CommonPasswords.is_leaked(unknown).await.unwrap(), "{unknown}");
    }
}
