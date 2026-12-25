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

//! The plugin of traps: functions with one thing each that is easy to get wrong. Each one is either written whole, and
//! then the tests of the converted plugins run it with values worked out by hand, or stops and says why.

use std::collections::BTreeMap;

use moodle2kampus::analysis;
use moodle2kampus::equivalence::Table;
use moodle2kampus::model::LogicState;
use moodle2kampus::translate;

use super::support::parsed;

/// Why each of those that are not certain stops.
const STOPS: &[(&str, &str)] = &[
    ("after_failing", "it goes on after something fails"),
    ("after_the_loop", "what `step` holds is not known here"),
    (
        "as_list",
        "the type it declares makes another value of what it answers",
    ),
    ("by_reference", "it makes a variable another name of something"),
    ("changed_in_the_list", "it changes a row that somebody else holds"),
    ("copy_some", "the values of a row depend on a condition"),
    ("default_of", "it answers no in one place and nothing in another"),
    ("doubles", "it changes a variable of whoever calls it"),
    (
        "event_name",
        "it gives the name of a class, which is another thing now",
    ),
    (
        "filled_in",
        "it asks whether something is there that always is now",
    ),
    (
        "followed_by_any",
        "it looks for `next_id` with something that may be empty in another way",
    ),
    (
        "followed_where",
        "a condition of a table has something the converter does not read",
    ),
    ("forgotten", "what `one` holds is not known here"),
    (
        "get_sort_field",
        "it gives the name of a table or of a column, which is another one now",
    ),
    ("half", "it divides, which gives a number with decimals"),
    ("half_down", "it uses `intdiv` of the language"),
    ("halves", "a loop repeats while a condition holds"),
    ("in_order", "it puts together a statement of the database"),
    (
        "in_the_middle",
        "it does something in the middle of an expression",
    ),
    (
        "is_alone",
        "what the constant `TRAPS_ALONE` holds depends on something",
    ),
    (
        "is_closed",
        "which `has_end` runs depends on the class of the object",
    ),
    (
        "is_same",
        "it compares texts that may be numbers without looking at their types",
    ),
    ("is_set", "it asks whether something is there that always is now"),
    (
        "is_ten_loosely",
        "it compares texts that may be numbers without looking at their types",
    ),
    ("keys_of_a_filled_list", "what `key` holds is not known here"),
    (
        "labels_apart",
        "it gives `count_records_select` something the converter does not read",
    ),
    ("left_two_levels", "the converter does not read this statement"),
    (
        "marked",
        "it does something else than show a text that is ready for a page",
    ),
    (
        "most",
        "what the constant `TRAPS_MOST` holds depends on something",
    ),
    (
        "name_of",
        "it gives a name made of that of the plugin, which is another one now",
    ),
    (
        "next_is_nothing",
        "it looks for `next_id` empty in a way it never is",
    ),
    (
        "next_of",
        "`kind_of_next` tells nothing, no and zero apart, and it is given another one",
    ),
    (
        "no_label",
        "the type it declares makes another value of what it answers",
    ),
    ("number_of", "it makes `int` of a text"),
    ("one_of_two", "what `label` holds is not known here"),
    (
        "page_of_steps",
        "it gives the address of a page, which is another one now",
    ),
    (
        "permissions",
        "it gives the name of a permission of the platform, which is another one now",
    ),
    (
        "picture",
        "it gives a name made of that of the plugin, which is another one now",
    ),
    (
        "room",
        "what `static::ROOM` holds depends on the class of the object",
    ),
    ("size", "a case of a `switch` goes on with the next one"),
    (
        "table_value",
        "it gives the name of a table, which is another one now",
    ),
    ("times_called", "it remembers something from one call to the next"),
    (
        "two_names",
        "it changes an object that something else may hold too",
    ),
    (
        "weighs_nothing",
        "it tells nothing, no and zero apart, and what this had is not known",
    ),
    (
        "weighs_zero",
        "it compares two values with their types, and one of them is not certain",
    ),
];

/// The functions of the plugin, with why they stop; nothing for those written whole.
fn functions() -> BTreeMap<String, String> {
    let parsed = parsed("local_traps");
    let equivalences = Table::load().unwrap();
    let analysis = analysis::analyse(&parsed, &equivalences).unwrap();
    let model =
        translate::translate(&parsed, &analysis, &equivalences, &translate::Options::default()).unwrap();
    model
        .pieces
        .iter()
        .map(|piece| {
            let why = if piece.logic.state == LogicState::Written {
                String::new()
            } else {
                piece.logic.why.clone()
            };
            (piece.name.clone(), why)
        })
        .collect()
}

#[test]
fn what_is_not_certain_stops() {
    let found = functions();
    let stop: Vec<(&str, &str)> = found
        .iter()
        .filter(|(_, why)| !why.is_empty())
        .map(|(name, why)| (name.as_str(), why.as_str()))
        .collect();
    assert_eq!(stop, STOPS);
}
