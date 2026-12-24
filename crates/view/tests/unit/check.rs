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

//! Which views can be drawn, and what is said of those that cannot.

use kampus_view::{
    Badge, Button, Choice, Columns, Element, Field, Form, Image, Input, Item, Link, List, MAX_DEPTH,
    MAX_ELEMENTS, MAX_TEXT, Number, Press, Progress, Row, Section, Table, Tone, View, is_place,
};

/// What is wrong with a view that holds an element.
fn wrong(element: impl Into<Element>) -> String {
    View::new().with(element).check().unwrap_err()
}

#[test]
fn a_view_says_where_it_is_wrong() {
    let table = Table::new("People")
        .column("Name")
        .row(["Ana".into(), "Leo".into()]);
    assert_eq!(wrong(table), "body[0].rows[0]: a cell for each column");
    let deep = Section::new("People").with(List::new([Item::new("Ana").end(Badge::new(" ", Tone::Info))]));
    assert_eq!(wrong(deep), "body[0].body[0].items[0].end[0].text: empty");
}

#[test]
fn what_does_not_fit_on_a_line_is_not_put_on_one() {
    let inside = Row::new().with(Section::new("People"));
    assert_eq!(
        wrong(inside),
        "body[0].items[0]: this kind does not fit on a line"
    );
    let cell = Table::new("People")
        .column("Name")
        .row([Image::new("a-file", "").into()]);
    assert!(wrong(cell).contains("does not fit"));
}

#[test]
fn a_view_is_neither_endless_nor_bottomless() {
    let many = View::new().with_all(vec!["one"; MAX_ELEMENTS + 1]);
    assert!(many.check().unwrap_err().contains("more than"));
    let mut deep: Element = "here".into();
    for _ in 0..MAX_DEPTH {
        deep = Section::new("Inside").with(deep).into();
    }
    assert!(wrong(deep).contains("deeper than"));
    assert!(wrong("a".repeat(MAX_TEXT + 1)).contains("longer than"));
    let later = View {
        version: 2,
        ..View::new()
    };
    assert!(later.check().is_err());
}

#[test]
fn a_link_leads_where_it_can_be_read() {
    for good in [
        "/courses?view=all",
        "https://example.org",
        "https://www.example.org:8443/a?b=c#d",
    ] {
        assert!(is_place(good), "{good}");
    }
    for bad in [
        "javascript:alert(1)",
        "http://example.org",
        "https://",
        "https://campus.example.org@other.example/",
        "https://localhost/",
        "https://example.org/a b",
        "//example.org",
        "/\\example.org",
        "data:text/html,hello",
        "https://ex\u{430}mple.org/",
    ] {
        assert!(!is_place(bad), "{bad}");
        assert!(wrong(Link::new("Go", bad)).contains("body[0].to"));
    }
}

#[test]
fn a_figure_is_a_number_and_progress_has_an_end() {
    assert!(wrong(Number::new(f64::NAN)).contains("not a number"));
    for (value, of) in [(1.0, 0.0), (3.0, 2.0), (-1.0, 2.0)] {
        assert!(wrong(Progress::new("Done", value, of)).contains("from 0"));
    }
    assert!(View::new().with(Progress::new("Done", 2.0, 2.0)).check().is_ok());
}

#[test]
fn an_action_has_a_name_and_carries_little() {
    assert!(wrong(Button::new("Go", "")).contains("press.action"));
    assert!(wrong(Button::new("Go", "../other")).contains("press.action"));
    let heavy = Button::new("Go", "go").input("a".repeat(5000));
    assert!(wrong(heavy).contains("press.input"));
}

#[test]
fn a_form_has_each_field_once_with_a_value_it_may_have() {
    let form = || Form::new("Save", Press::new("save"));
    let twice = form()
        .field(Field::line("name", "Name", "", 10))
        .field(Field::line("name", "Name", "", 10));
    assert!(wrong(twice).contains("fields[1].name"));
    assert!(wrong(form().field(Field::line("name", "Name", "too long", 3))).contains("input.value"));
    let one = |value: &str| Input::One {
        options: vec![Choice::new("in", "Present")],
        value: value.to_owned(),
    };
    assert!(wrong(form().field(Field::new("state", "State", one("out")))).contains("none of the options"));
    let blank = View::new().with(form().field(Field::new("state", "State", one(""))));
    assert!(blank.check().is_ok());
}

#[test]
fn the_images_of_a_view_are_found_wherever_they_are() {
    let view = View::new().with(Image::new("one", "")).with(
        Columns::new()
            .with([Section::new("Photos").with(Image::new("two", "")).into()])
            .with([Image::new("one", "").into()]),
    );
    assert_eq!(view.images().into_iter().collect::<Vec<_>>(), ["one", "two"]);
}
