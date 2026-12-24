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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What an assignment asks for and when work may change.

use kampus_activities::Values;
use kampus_activity_assignment::service::rules::{Stand, closed, is_of, kinds, late, may_take_back, of};
use kampus_activity_assignment::{Closed, State};
use kampus_common::Timestamp;
use serde_json::{Value, json};

/// A moment of a day of January.
fn day(day: u8) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("2027-01-{day:02}T10:00:00Z")).unwrap()
}

/// Settings of an assignment.
fn settings(value: Value) -> std::collections::BTreeMap<String, Value> {
    serde_json::from_value(value).unwrap()
}

#[test]
fn the_kinds_of_files_are_read_as_people_write_them() {
    assert_eq!(
        kinds(".pdf, DOCX;*.odt  pdf"),
        (vec!["pdf".to_owned(), "docx".to_owned(), "odt".to_owned()], true)
    );
    assert_eq!(kinds(" "), (Vec::new(), true));
    assert!(!kinds("application/pdf").1);
    let (pdf, _) = kinds("pdf");
    assert!(is_of("Summer.PDF", &pdf) && !is_of("pdf", &pdf) && !is_of("a.pdf.txt", &pdf));
    assert!(is_of("anything", &[]));
}

#[test]
fn an_assignment_asks_for_what_its_settings_say() {
    let files = of(&settings(
        json!({ "hand_in": "files", "max_files": 3, "max_grade": 0, "pass_grade": 5 }),
    ));
    assert_eq!((files.text, files.max_files), (false, 3));
    assert_eq!((files.max_grade, files.pass_grade), (None, None));
    let text = of(&settings(
        json!({ "hand_in": "text", "max_files": 3, "max_words": 200 }),
    ));
    assert_eq!((text.text, text.max_files, text.max_words), (true, 0, Some(200)));
}

#[test]
fn work_changes_while_it_is_open_and_nobody_graded_it() {
    let values = Values {
        opens_at: Some(day(10)),
        due_at: Some(day(15)),
        cutoff_at: Some(day(20)),
        ..Values::default()
    };
    let stand = |state, returned: Option<u8>, graded| Stand {
        state,
        returned_at: returned.map(day),
        graded,
    };
    let sent = Some(State::Submitted);
    let back = Some(State::Returned);
    for (now, stand, drafts, expected) in [
        (9, Stand::default(), true, Some(Closed::NotOpen)),
        (11, Stand::default(), true, None),
        (16, Stand::default(), true, None),
        (21, Stand::default(), true, Some(Closed::Ended)),
        (11, stand(sent, None, false), true, Some(Closed::HandedIn)),
        (11, stand(sent, None, false), false, None),
        (11, stand(sent, None, true), false, Some(Closed::Graded)),
        (21, stand(back, Some(21), false), true, None),
        (21, stand(back, Some(18), false), true, Some(Closed::Ended)),
    ] {
        assert_eq!(
            closed(&values, day(now), stand, drafts),
            expected,
            "{now} {stand:?}"
        );
    }
    assert!(may_take_back(&values, day(11), stand(sent, None, false)));
    assert!(!may_take_back(&values, day(21), stand(sent, None, false)));
    assert!(!may_take_back(&values, day(11), stand(back, Some(11), false)));
    assert!(late(&values, Some(day(16))) && !late(&values, Some(day(15))) && !late(&values, None));
}
