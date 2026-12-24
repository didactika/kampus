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
// @package   kampus-sdk
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Unit tests: what does not ask the campus for anything. What does is tested by the samples, in the engine.

#![allow(clippy::unwrap_used, reason = "a failing test stops on the first error")]

use kampus_sdk::view::{Text, Tone, View};
use kampus_sdk::{Action, Answer, Page, Place, Problem, ProblemKind, storage};
use serde_json::json;

#[test]
fn an_action_gives_what_was_filled_in_and_refuses_what_is_something_else() {
    let sent = Action {
        name: "add".to_owned(),
        sent: json!({ "values": { "count": 3 }, "input": { "list": "a" } }),
    };
    let filled: serde_json::Value = sent.filled().unwrap();
    assert_eq!(filled["count"], 3);
    let with: serde_json::Value = sent.form_input().unwrap();
    assert_eq!(with["list"], "a");
    let wrong: Problem = sent.filled::<Vec<String>>().unwrap_err();
    assert_eq!(wrong.kind, ProblemKind::Invalid);
}

#[test]
fn a_place_and_a_page_say_what_they_were_given() {
    let place = Place {
        page_kind: "customise.dashboard".to_owned(),
        width: 4,
        height: 2,
        settings: json!({ "shown": 5 }),
    };
    assert_eq!(place.setting::<u32>("shown").unwrap(), 5);
    assert_eq!(
        place.setting::<u32>("other").unwrap_err().kind,
        ProblemKind::Internal
    );
    let page = Page {
        name: "index".to_owned(),
        path: String::new(),
        query: vec![("page".to_owned(), "2".to_owned())],
    };
    assert_eq!((page.query("page"), page.query("order")), (Some("2"), None));
}

#[test]
fn a_problem_and_an_answer_are_built_step_by_step() {
    let problem = Problem::invalid("notes.empty").field("text", "required");
    assert_eq!((problem.code.as_str(), problem.fields.len()), ("notes.empty", 1));
    let answer = Answer::view(View::new().with(Text::new("a"))).toast(Tone::Success, "Saved");
    assert!(answer.view.is_some() && answer.go_to.is_none());
    assert_eq!(Answer::go_to("/courses").go_to.as_deref(), Some("/courses"));
}

#[test]
fn a_row_is_written_from_a_structure_and_nothing_else() {
    let change = storage::insert(
        "note",
        &json!({ "text": "a", "count": 2, "done": false, "of": null, "tags": ["b"] }),
    );
    let storage::Change::Insert(row) = change.unwrap() else {
        unreachable!("an insert is an insert")
    };
    let value = |column: &str| {
        row.values
            .iter()
            .find(|c| c.column == column)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(value("text"), storage::Value::from("a"));
    assert_eq!(value("count"), storage::Value::from(2));
    assert_eq!(value("of"), storage::Value::Null);
    assert_eq!(value("tags"), storage::Value::Json(r#"["b"]"#.to_owned()));
    assert_eq!(
        storage::insert("note", &"a").unwrap_err().kind,
        ProblemKind::Internal
    );
}
