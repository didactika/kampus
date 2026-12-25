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
// @package   kampus-common
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Lists taken to a spreadsheet.

use kampus_common::text::csv::{field, line, line_with, lines};

#[test]
fn a_field_is_quoted_when_it_has_to_be_and_is_never_a_formula() {
    for (text, expected) in [
        ("plain", "plain"),
        ("Lee, Ana", "\"Lee, Ana\""),
        ("she said \"yes\"", "\"she said \"\"yes\"\"\""),
        ("=1+1", "'=1+1"),
        ("@who,ever", "\"'@who,ever\""),
        ("", ""),
    ] {
        assert_eq!(field(text), expected);
    }
}

#[test]
fn only_a_cell_that_is_wholly_a_number_keeps_its_sign_bare() {
    for number in ["-3", "+3", "-3.5", "-0.25"] {
        assert_eq!(field(number), number);
    }
    assert_eq!(field("-3,5"), "\"-3,5\"");
    for other in [
        "-1+cmd", "-A1", "-3+4", "-1.2.3", "-1.", "-.5", "-", "--1", "+1 ", "-1e5", "-١",
    ] {
        assert_eq!(field(other), format!("'{other}"));
    }
}

#[test]
fn a_line_ends_and_keeps_its_empty_fields() {
    assert_eq!(line(["a", "", "b,c"]), "a,,\"b,c\"\n");
    assert_eq!(line_with(';', ["a", "7,5", "b;c"]), "a;\"7,5\";\"b;c\"\n");
}

#[test]
fn a_file_is_read_as_a_spreadsheet_writes_it() {
    let read = |text: &str| -> Vec<(usize, Vec<String>)> { lines(text) };
    let line = |at: usize, fields: &[&str]| (at, fields.iter().map(|f| (*f).to_owned()).collect::<Vec<_>>());
    for (text, expected) in [
        ("a,b\n1,2", vec![line(1, &["a", "b"]), line(2, &["1", "2"])]),
        (
            "\u{feff}a;b\r\n1,5;2\r\n",
            vec![line(1, &["a", "b"]), line(2, &["1,5", "2"])],
        ),
        (
            "a\tb\n\n,\t\n3\t",
            vec![line(1, &["a", "b"]), line(3, &[",", ""]), line(4, &["3", ""])],
        ),
        (
            "\"a, \"\"b\"\"\",c\n\"two\nlines\",d\ne,",
            vec![
                line(1, &["a, \"b\"", "c"]),
                line(2, &["two\nlines", "d"]),
                line(4, &["e", ""]),
            ],
        ),
        ("", vec![]),
    ] {
        assert_eq!(read(text), expected, "{text:?}");
    }
}
