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
// @package   kampus-files
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Tests of `kampus-files`: the ranges of content requests ask for.

use kampus_files::support::range::{Requested, requested};

#[test]
fn a_request_asks_for_a_part_the_end_or_the_rest_of_the_content() {
    for (header, part) in [
        ("bytes=0-0", 0..1),
        ("bytes=2-5", 2..6),
        ("bytes=2-", 2..10),
        ("bytes=-3", 7..10),
        ("bytes=-30", 0..10),
        ("bytes=8-100", 8..10),
        ("bytes=0-18446744073709551615", 0..10),
    ] {
        assert_eq!(requested(header, 10), Requested::Part(part), "{header}");
    }
}

#[test]
fn what_the_content_does_not_have_is_told_and_what_is_not_understood_is_ignored() {
    for header in ["bytes=10-", "bytes=10-12", "bytes=-0"] {
        assert_eq!(requested(header, 10), Requested::Nothing, "{header}");
    }
    assert_eq!(requested("bytes=0-", 0), Requested::Nothing);
    for header in [
        "",
        "bytes=",
        "bytes=-",
        "bytes=5-2",
        "items=0-1",
        "bytes=0-1,4-5",
        "bytes=+1-2",
    ] {
        assert_eq!(requested(header, 10), Requested::Whole, "{header:?}");
    }
}
