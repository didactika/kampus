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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The names of files and folders, and the paths they make.

use kampus_activity_folder::MAX_PATH;
use kampus_activity_folder::path::{checked, is_name, name_of, numbered, parents, within};

#[test]
fn a_name_is_one_any_system_keeps() {
    for name in ["Reading.pdf", "Unit 1", ".notes", "año (2).txt", "文書.docx"] {
        assert!(is_name(name), "{name:?}");
    }
    for name in [
        "", ".", "..", "a/b", "a\\b", " a", "a ", "a.", "a\0", "a\n", "a:b", "a?", "\"a\"", "<a>", "a|b", "*",
    ] {
        assert!(!is_name(name), "{name:?}");
    }
    assert!(is_name(&"a".repeat(255)) && !is_name(&"a".repeat(256)));
}

#[test]
fn a_path_is_made_of_names_and_never_leaves_the_folder() {
    assert_eq!(checked("Unit 1/Reading.pdf").unwrap(), "Unit 1/Reading.pdf");
    for path in ["", "/a", "a/", "a//b", "../a", "a/../../b", "a/./b", "C:\\a"] {
        assert!(checked(path).is_err(), "{path:?}");
    }
    let long = vec!["a".repeat(200); 6].join("/");
    assert!(long.len() > MAX_PATH && checked(&long).is_err());
}

#[test]
fn any_name_becomes_one_that_may_be_kept() {
    assert_eq!(name_of("a/b:c?.txt"), "a_b_c_.txt");
    assert_eq!(name_of("  notes. "), "notes");
    assert_eq!(name_of(".."), "_");
    assert!(is_name(&name_of(&"ñ".repeat(300))));
    for end in [" ", ".", ". . ", "\u{2003}"] {
        let long = format!("{}{end}{}", "a".repeat(254), "b".repeat(20));
        assert_eq!(name_of(&long), "a".repeat(254), "{end:?}");
    }
}

#[test]
fn a_name_that_is_taken_is_numbered_before_its_extension() {
    assert_eq!(numbered("Unit.1/Reading.pdf", 2), "Unit.1/Reading (2).pdf");
    assert_eq!(numbered("Unit.1/Notes", 3), "Unit.1/Notes (3)");
    assert_eq!(numbered(".notes", 2), ".notes (2)");
}

#[test]
fn the_folders_of_a_path_go_from_the_root() {
    assert_eq!(parents("a/b/c.txt").collect::<Vec<_>>(), ["a", "a/b"]);
    assert_eq!(parents("c.txt").count(), 0);
    assert_eq!(
        (within("", "a"), within("a", "b")),
        ("a".to_owned(), "a/b".to_owned())
    );
}
