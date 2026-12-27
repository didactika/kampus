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

//! The views: what a template shows, as a tree and as a component of React.

use moodle2kampus::model::{Element, NoteState};
use moodle2kampus::write::{self, Options};

use crate::support::{model, says};

/// The component of a template of a local plugin.
fn component(template: &str) -> String {
    let model = model(&[("templates/board.mustache", template)]);
    let written = write::write(&model, &Options::default()).unwrap();
    written.beside.get("views/Board.tsx").unwrap().to_owned()
}

#[test]
fn a_template_is_a_tree_of_what_it_shows() {
    let model = model(&[(
        "templates/board.mustache",
        "<div class='d-flex'><h2>{{title}}</h2><button class='btn btn-primary' data-action='add'>{{#str}} add {{/str}}</button></div>\
         <form><input name='q'></form>",
    )]);
    let root = &model.views[0].root;
    let Element::Row { children } = &root[0] else {
        panic!("{root:?}")
    };
    assert!(matches!(children[0], Element::Heading { level: 2, .. }));
    assert!(matches!(&children[1], Element::Button { action: Some(a), main: true, .. } if a == "add"));
    assert!(matches!(root[1], Element::Pending { .. }));
    assert!(says(&model, NoteState::Do, "a form or a field (form)"));
}

#[test]
fn a_list_is_shown_with_the_type_its_example_gives() {
    let text = component(
        "{{! Example context (json): {\"total\": 2, \"notes\": [{\"id\": 4, \"title\": \"One\", \"done\": true}]} }}\
         <p>{{total}}</p><ul>{{#notes}}<li>{{title}}{{#done}}<span class='badge'>{{title}}</span>{{/done}}</li>{{/notes}}</ul>\
         {{^notes}}<p>{{title}}</p>{{/notes}}",
    );
    assert!(text.contains("readonly total: number;"), "{text}");
    assert!(
        text.contains("readonly notes: readonly ({ readonly done: boolean; readonly id: string; readonly title: string })[];"),
        "{text}"
    );
    assert!(text.contains("{data.notes.map((item) => ("), "{text}");
    assert!(
        text.contains("<ListItem key={item.id} sx={{ gap: 1 }}>"),
        "{text}"
    );
    assert!(text.contains("<StatusBadge label={item.title} />"), "{text}");
    assert!(text.contains("{data.notes.length === 0 ? ("), "{text}");
}

#[test]
fn two_views_that_have_each_other_inside_do_not_make_one_type_from_the_other_twice() {
    let model = model(&[
        (
            "templates/branch.mustache",
            "<p>{{title}}</p>{{> local_sample/leaves}}",
        ),
        (
            "templates/leaves.mustache",
            "<p>{{total}}</p>{{> local_sample/branch}}",
        ),
    ]);
    let written = write::write(&model, &Options::default()).unwrap();
    let branch = written.beside.get("views/Branch.tsx").unwrap();
    assert!(
        branch.contains("export interface BranchData extends LeavesData {"),
        "{branch}"
    );
    let leaves = written.beside.get("views/Leaves.tsx").unwrap();
    assert!(leaves.contains("export interface LeavesData {"), "{leaves}");
    assert!(
        leaves.contains("import { Branch, type BranchData } from \"./Branch\";"),
        "{leaves}"
    );
    assert!(
        leaves.contains("<Branch data={data as BranchData} />"),
        "{leaves}"
    );
}

#[test]
fn two_views_whose_files_differ_only_in_their_case_have_names_that_differ_more() {
    let model = model(&[
        ("templates/bookmark.mustache", "<p>{{title}}</p>"),
        ("templates/book_mark.mustache", "<p>{{total}}</p>"),
        (
            "templates/shelf.mustache",
            "{{> local_sample/bookmark}}{{> local_sample/book_mark}}",
        ),
    ]);
    let written = write::write(&model, &Options::default()).unwrap();
    let shelf = written.beside.get("views/Shelf.tsx").unwrap();
    let named = |value: &str| {
        let views = ["Bookmark", "BookMark", "Bookmark2", "BookMark2"];
        let of = |view: &&&str| {
            let text = written.beside.get(&format!("views/{view}.tsx"));
            text.is_some_and(|text| text.contains(value))
        };
        views.iter().find(of).copied().unwrap()
    };
    let (title, total) = (named("title"), named("total"));
    assert!(!title.eq_ignore_ascii_case(total), "{title} {total}");
    assert!(
        shelf.contains(&format!("<{title} ")) && shelf.contains(&format!("<{total} ")),
        "{shelf}"
    );
}

#[test]
fn a_view_without_an_example_is_read_by_what_it_uses() {
    let text = component(
        "{{#hasnotes}}<p>{{intro}}</p>{{/hasnotes}}{{#notes}}<p>{{title}}</p>{{/notes}}{{#words}}<p>{{.}}</p>{{/words}}\
         {{#help}}{{{help}}}{{/help}}",
    );
    assert!(text.contains("readonly hasnotes: boolean;"), "{text}");
    assert!(
        text.contains("readonly notes: readonly ({ readonly title: string })[];"),
        "{text}"
    );
    assert!(text.contains("readonly words: readonly string[];"), "{text}");
    assert!(text.contains("readonly help: string;"), "{text}");
    assert!(text.contains("<RichText html={data.help} />"), "{text}");
}

#[test]
fn a_link_to_a_page_of_the_plugin_waits_for_its_address() {
    let text = component(
        "<a href='{{config.wwwroot}}/local/sample/view.php?id={{id}}'>{{title}}</a><a href='{{url}}'>{{title}}</a>",
    );
    assert!(text.contains("href={data.view_href}"), "{text}");
    assert!(text.contains("href={data.url}"), "{text}");
}

#[test]
fn a_table_has_its_head_apart() {
    let text = component(
        "<table><thead><tr><th>A</th></tr></thead><tbody>{{#rows}}<tr><td>{{cell}}</td></tr>{{/rows}}</tbody></table>",
    );
    let head = text.find("<TableHead>").unwrap();
    let body = text.find("<TableBody>").unwrap();
    assert!(head < body, "{text}");
    assert!(text.contains("t(\"local_sample.board.text_1\")"), "{text}");
}
