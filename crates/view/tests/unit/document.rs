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
// @package   kampus-view
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! How a view is written, which is what plugins built with other tools have to write.

use kampus_view::{
    Badge, Button, Choice, Facts, Field, Form, Heading, Input, Item, List, Moment, Pages, Press, Row,
    Section, Table, Tone, View, Weight,
};
use serde_json::{from_value, json, to_value};

#[test]
fn what_the_builders_make_is_written_as_the_contract_says() {
    let view = View::new()
        .title("Attendance")
        .with(Heading::new("Today"))
        .with("Two people are missing.")
        .with(Facts::new().with("Present", Badge::new("18", Tone::Success)));
    assert_eq!(
        to_value(&view).unwrap(),
        json!({
            "version": 1,
            "title": "Attendance",
            "body": [
                { "kind": "heading", "text": "Today", "level": "part" },
                { "kind": "text", "text": "Two people are missing.", "style": "normal" },
                { "kind": "facts", "items": [
                    { "label": "Present", "value": { "kind": "badge", "text": "18", "tone": "success" } },
                ] },
            ],
        })
    );
}

#[test]
fn a_view_reads_back_as_it_was_written() {
    let view = View::new()
        .with(
            Section::new("People").about("Who came").with(
                List::new([Item::new("Ana")
                    .about("On time")
                    .to("/courses")
                    .end(Moment::ago("2027-01-31T09:00:00Z"))])
                .pages(Pages {
                    text: Some("1–1 of 2".to_owned()),
                    previous: None,
                    next: Some(Press::new("people").input(json!({ "after": 1 }))),
                }),
            ),
        )
        .with(
            Table::new("People").column("Name").figures("Times").row([
                "Ana".into(),
                Row::new()
                    .with(
                        Button::new("Remove", "remove")
                            .weight(Weight::Danger)
                            .confirm("Remove?", "It is lost."),
                    )
                    .into(),
            ]),
        )
        .with(
            Form::new("Save", Press::new("save"))
                .field(Field::line("name", "Name", "", 80).required())
                .field(
                    Field::new(
                        "state",
                        "State",
                        Input::One {
                            options: vec![Choice::new("in", "Present")],
                            value: "in".to_owned(),
                        },
                    )
                    .hint("As it is now"),
                ),
        );
    assert_eq!(view.check(), Ok(()));
    let read: View = from_value(to_value(&view).unwrap()).unwrap();
    assert_eq!(read, view);
}

#[test]
fn what_may_be_left_out_has_a_value() {
    let view: View = from_value(json!({ "body": [{ "kind": "text", "text": "Hello" }] })).unwrap();
    assert_eq!(view, View::new().with("Hello"));
    assert!(from_value::<View>(json!({})).unwrap().is_empty());
}

#[test]
fn what_the_contract_does_not_know_is_refused() {
    for unknown in [
        json!({ "html": "<b>Hello</b>" }),
        json!({ "body": [{ "kind": "html", "text": "<b>Hello</b>" }] }),
        json!({ "body": [{ "kind": "text", "text": "Hello", "color": "red" }] }),
        json!({ "body": [{ "kind": "form", "submit": "Send", "press": { "action": "go" }, "fields": [
            { "name": "word", "label": "Word", "input": { "type": "password" } },
        ] }] }),
    ] {
        assert!(from_value::<View>(unknown.clone()).is_err(), "{unknown}");
    }
}
