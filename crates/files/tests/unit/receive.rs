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

//! Tests of `kampus-files`: the range of content a sender says it sends.

use kampus_files::service::receive::{Sent, content_range};

#[test]
fn a_sender_says_which_bytes_it_sends_of_how_many() {
    assert_eq!(
        content_range("bytes 5-9/10").unwrap(),
        Sent::Range {
            start: 5,
            end: 10,
            total: 10
        }
    );
    for header in [
        "bytes 5-10/10",
        "bytes 5-4/10",
        "bytes 0-4/*",
        "bytes */10",
        "0-4/10",
        "bytes 0-/10",
    ] {
        assert_eq!(
            content_range(header).unwrap_err().code(),
            "files.content_range_invalid",
            "{header:?}"
        );
    }
}
