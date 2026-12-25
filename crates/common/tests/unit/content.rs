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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! What teachers write: what the format keeps, and the files it names.

use std::collections::HashMap;

use kampus_common::text::content::{files, is_empty, sanitise, with_files, without_files};

/// The identifier of a file.
const FILE: &str = "0197f0e0-0000-7000-8000-000000000001";

#[test]
fn content_keeps_headings_tables_media_of_the_campus_and_links() {
    let kept = format!(
        "<h2>Cells</h2><table><tbody><tr><th scope=\"col\">Part</th><td colspan=\"2\">Role</td></tr></tbody></table>\
         <figure><img src=\"kampus-file:{FILE}\" alt=\"A cell\" width=\"320\"><figcaption>A cell</figcaption></figure><hr>"
    );
    assert_eq!(sanitise(&kept), kept);
    let link = sanitise(&format!("<a href=\"kampus-file:{FILE}\">Notes</a>"));
    assert!(link.contains(&format!("href=\"kampus-file:{FILE}\"")), "{link}");
    let video = sanitise(&format!("<video src=\"kampus-file:{FILE}\" autoplay></video>"));
    assert_eq!(
        video,
        format!("<video src=\"kampus-file:{FILE}\" controls=\"\"></video>")
    );
}

#[test]
fn content_loads_nothing_from_elsewhere_and_runs_nothing() {
    for (given, kept) in [
        ("<img src=\"https://example.org/spy.png\">", "<img>"),
        ("<img src=\"kampus-file:not-a-file\">", "<img>"),
        ("<img src=\"data:image/png;base64,AAAA\">", "<img>"),
        ("<p style=\"color:red\" onclick=\"x()\">Hi</p>", "<p>Hi</p>"),
        ("<iframe src=\"https://example.org\"></iframe>", ""),
        ("<td colspan=\"99999\">x</td>", "x"),
    ] {
        assert_eq!(sanitise(given), kept, "{given}");
    }
    let link = sanitise("<a href=\"javascript:alert(1)\">x</a>");
    assert!(!link.contains("javascript"), "{link}");
}

#[test]
fn the_files_of_a_text_are_found_once_each_and_changed_for_others() {
    let text = format!("<img src=\"kampus-file:{FILE}\"><a href=\"kampus-file:{FILE}\">Notes</a>");
    let named = files(&text);
    assert_eq!(named.len(), 1);
    let file = named.into_iter().next().unwrap();
    let other = uuid::Uuid::from_u128(7);
    let changed = with_files(&text, &HashMap::from([(file, other)]));
    assert_eq!(files(&changed).into_iter().collect::<Vec<_>>(), [other]);
    assert_eq!(files("<p>kampus-file:</p>").len(), 0);
}

#[test]
fn a_text_with_only_a_picture_is_not_empty() {
    assert!(is_empty("<p> </p>"));
    assert!(!is_empty("<img>"));
    assert!(!is_empty("<p>Hi</p>"));
}

#[test]
fn a_text_goes_elsewhere_without_its_files() {
    let text = format!(
        "<h2>Read</h2><img src=\"kampus-file:{FILE}\" alt=\"Map\"><a href=\"kampus-file:{FILE}\">Notes</a>\
         <a href=\"https://example.org/\">More</a>"
    );
    let taken = without_files(&text);
    assert!(files(&taken).is_empty(), "{taken}");
    assert!(!taken.contains("<img"), "{taken}");
    assert!(
        taken.contains("<h2>Read</h2>") && taken.contains("Notes"),
        "{taken}"
    );
    assert!(taken.contains("https://example.org/"), "{taken}");
}
