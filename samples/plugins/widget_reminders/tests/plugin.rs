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
// @package   kampus-sample-widget-reminders
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The widget on a campus in memory, as each person sees it.

use kampus_sdk_tools::{Campus, written};
use serde_json::json;

#[test]
fn a_reminder_stays_until_it_is_done() {
    let campus = Campus::here();
    let ana = campus.person("Ana");
    let seat = campus.seat(ana);
    assert!(written(&seat.widget().unwrap()).contains("There is nothing to remember."));

    let answer = seat.fill("add", &json!({ "text": " Bring the book " })).unwrap();
    assert!(written(&answer.view.unwrap()).contains(r#""text":"Bring the book""#));

    let id = campus.table("reminder")[0]["id"].clone();
    let answer = seat.press("done", &json!({ "id": id })).unwrap();
    assert!(!written(&answer.view.unwrap()).contains("Bring the book"));
}

#[test]
fn an_empty_one_says_what_is_wrong_under_its_field() {
    let campus = Campus::here();
    let refused = campus
        .seat(campus.person("Ana"))
        .fill("add", &json!({ "text": "  " }))
        .unwrap_err();
    assert_eq!(refused.fields, [("text".to_owned(), "required".to_owned())]);
}

#[test]
fn nobody_sees_or_ends_the_reminder_of_another() {
    let campus = Campus::here();
    let (ana, luis) = (campus.person("Ana"), campus.person("Luis"));
    campus
        .seat(ana)
        .fill("add", &json!({ "text": "Bring the book" }))
        .unwrap();
    let id = campus.table("reminder")[0]["id"].clone();

    let answer = campus.seat(luis).press("done", &json!({ "id": id })).unwrap();
    assert!(!written(&answer.view.unwrap()).contains("Bring the book"));
    assert!(written(&campus.seat(ana).widget().unwrap()).contains("Bring the book"));
}

#[test]
fn it_speaks_the_language_of_the_person_and_shows_as_many_as_the_page_says() {
    let campus = Campus::here();
    let seat = campus.seat(campus.person("Ana")).reading("es").with("shown", 1);
    for text in ["uno", "dos"] {
        seat.fill("add", &json!({ "text": text })).unwrap();
    }
    let view = written(&seat.widget().unwrap());
    assert!(view.contains("Recordatorios"));
    assert!(view.contains(r#""text":"dos""#) && !view.contains(r#""text":"uno""#));
}
