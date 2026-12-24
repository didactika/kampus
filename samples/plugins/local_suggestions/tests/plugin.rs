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
// @package   kampus-sample-local-suggestions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The pages on a campus in memory, for whoever leaves a suggestion and whoever reads them.

use kampus_sdk_tools::{Campus, written};
use serde_json::json;

#[test]
fn a_suggestion_is_read_by_whoever_may() {
    let campus = Campus::here();
    let (ana, marta) = (campus.person("Ana"), campus.person("Marta"));
    campus.allow(marta, "read");
    let answer = campus
        .seat(ana)
        .fill_on("index", "leave", &json!({ "text": "More light in the library" }))
        .unwrap();
    assert!(answer.toast.is_some());
    assert_eq!(campus.inside().published[0].name, "suggestion_left");

    let view = written(&campus.seat(marta).page("all").unwrap());
    assert!(view.contains("More light in the library") && view.contains("Ana"));
    let refused = campus.seat(ana).page("all").unwrap_err();
    assert_eq!(refused.code, "access.permission_denied");
    let refused = campus.visitor().page("index").unwrap_err();
    assert_eq!(refused.code, "identity.sign_in_required");
}

#[test]
fn an_empty_one_is_not_kept() {
    let campus = Campus::here();
    let refused = campus
        .seat(campus.person("Ana"))
        .fill_on("index", "leave", &json!({ "text": "" }))
        .unwrap_err();
    assert_eq!(refused.fields, [("text".to_owned(), "required".to_owned())]);
    assert!(campus.table("suggestion").is_empty());
}

#[test]
fn a_suggestion_outlives_whoever_left_it_without_their_name() {
    let campus = Campus::here();
    let (ana, marta) = (campus.person("Ana"), campus.person("Marta"));
    campus.allow(marta, "read");
    campus
        .seat(ana)
        .fill_on("index", "leave", &json!({ "text": "More light in the library" }))
        .unwrap();
    campus.forget(ana);
    let view = written(&campus.seat(marta).page("all").unwrap());
    assert!(view.contains("Deleted account") && !view.contains("Ana"));
}

#[test]
fn the_page_says_what_the_campus_wants_and_links_the_list_for_whoever_may_read_it() {
    let campus = Campus::here();
    let ana = campus.person("Ana");
    campus.set("welcome", "Tell us how to improve.");
    let view = written(&campus.seat(ana).page("index").unwrap());
    assert!(view.contains("Tell us how to improve.") && !view.contains("/local/suggestions/all"));
    campus.allow(ana, "read");
    assert!(written(&campus.seat(ana).page("index").unwrap()).contains("/local/suggestions/all"));
}

#[test]
fn the_list_is_read_page_by_page() {
    let campus = Campus::here();
    let marta = campus.person("Marta");
    campus.allow(marta, "read");
    let seat = campus.seat(marta);
    for number in 1..=21 {
        let said = json!({ "text": format!("Suggestion {number:02}") });
        seat.fill_on("index", "leave", &said).unwrap();
    }
    let first = written(&seat.page("all").unwrap());
    assert!(first.contains("Suggestion 21") && !first.contains("Suggestion 01"));
    let second = seat.press_on("all", "turn", &json!(2)).unwrap().view.unwrap();
    assert!(written(&second).contains("Suggestion 01"));
}
