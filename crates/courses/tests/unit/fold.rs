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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Folded texts: a search finds a word whatever its case and accents, and its wildcards are taken as they are.

use kampus_courses::support::fold::{fold, folded, pattern, words};

#[test]
fn a_text_folds_to_lower_case_without_accents() {
    assert_eq!(fold("Física Cuántica"), "fisica cuantica");
    assert_eq!(fold("ÑANDÚ"), "nandu");
    assert_eq!(fold("Ça va, Zoë"), "ca va, zoe");
}

#[test]
fn the_texts_of_a_record_are_joined_without_the_absent_ones() {
    assert_eq!(
        folded([Some("Física"), None, Some("PHY101"), Some("  ")]),
        "fisica phy101"
    );
}

#[test]
fn a_search_is_its_folded_words_once_each() {
    assert_eq!(words("  Física  FISICA   cuántica "), ["fisica", "cuantica"]);
    assert_eq!(words("   "), Vec::<String>::new());
}

#[test]
fn the_wildcards_of_a_word_are_escaped() {
    assert_eq!(pattern("100%"), "%100\\%%");
    assert_eq!(pattern("a_b"), "%a\\_b%");
    assert_eq!(pattern("c:\\x"), "%c:\\\\x%");
}
