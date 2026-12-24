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

//! The table of equivalences.

use std::collections::BTreeSet;

use moodle2kampus::equivalence::{State, Table};

#[test]
fn every_row_says_what_it_is() {
    let table = Table::load().unwrap();
    let mut seen = BTreeSet::new();
    for (area, row) in table.rows() {
        assert!(!area.is_empty() && !row.source.is_empty());
        assert!(
            seen.insert(row.source.to_ascii_lowercase()),
            "{} is there twice",
            row.source
        );
        assert_eq!(row.source, row.source.trim(), "{}", row.source);
        match row.state {
            State::Direct | State::Adapted => {
                assert!(!row.target.is_empty(), "{} has no target", row.source);
            }
            State::Manual | State::None => {
                assert!(
                    !(row.target.is_empty() && row.note.is_empty()),
                    "{} says nothing",
                    row.source
                );
            }
        }
    }
}

#[test]
fn a_call_a_method_and_a_global_find_theirs() {
    let table = Table::load().unwrap();
    assert_eq!(table.function("require_capability").unwrap().state, State::Direct);
    assert_eq!(table.function("REQUIRE_CAPABILITY").unwrap().state, State::Direct);
    assert_eq!(table.method("$DB", "get_record").unwrap().state, State::Direct);
    assert!(table.function("local_sample_nothing_like_it").is_none());
    assert!(table.find("callback:pluginfile").is_some());
    assert!(table.find("script:core/str").is_some());
}

#[test]
fn what_php_brings_is_told_apart() {
    let table = Table::load().unwrap();
    assert!(table.is_php_function("array_map") && table.is_php_function("Str_Replace"));
    assert!(!table.is_php_function("get_string"));
    assert!(table.is_php_class("\\ArrayIterator") && !table.is_php_class("moodle_url"));
}
