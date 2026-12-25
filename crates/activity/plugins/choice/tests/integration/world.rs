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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the tests of a choice do again and again.

use axum::http::Method;
use serde_json::{Value, json};

use super::support::site::{Answer, Course, Person, Site};

/// The type.
pub(crate) const TYPE: &str = "activity_choice";

/// Monday, an option.
pub(crate) const MONDAY: &str = "018f0000-0000-7000-8000-000000000001";

/// Tuesday, another.
pub(crate) const TUESDAY: &str = "018f0000-0000-7000-8000-000000000002";

/// Friday, the last.
pub(crate) const FRIDAY: &str = "018f0000-0000-7000-8000-000000000003";

/// The settings of a choice of a day, with some more.
pub(crate) fn days(places: i64, more: &Value) -> Value {
    let option = |id: &str, text: &str| json!({ "id": id, "text": text, "places": places });
    let mut settings = json!({
        "about": "<p>When do we meet?</p>",
        "options": [option(MONDAY, "Monday"), option(TUESDAY, "Tuesday"), option(FRIDAY, "Friday")],
    });
    for (key, value) in more.as_object().unwrap() {
        settings[key] = value.clone();
    }
    settings
}

/// Adds a choice of a day to a course.
pub(crate) async fn choice(site: &Site, course: &Course, places: i64, more: Value) -> String {
    let settings = days(places, &more);
    site.add(course, TYPE, "Which day?", settings).await.ok().id()
}

/// People of a course who learn in it.
pub(crate) async fn learners(site: &Site, course: &Course, names: &[&str]) -> Vec<Person> {
    let mut people = Vec::new();
    for name in names {
        people.push(site.person(name).await);
    }
    site.enrol(course, "learner", &people.iter().collect::<Vec<_>>())
        .await;
    people
}

/// Chooses with a session.
pub(crate) async fn choose(site: &Site, module: &str, session: &str, options: &[&str]) -> Answer {
    let path = format!("/activity_choice/choices/{module}/answer");
    site.put(session, &path, json!({ "options": options })).await
}

/// Chooses for some people with a session.
pub(crate) async fn choose_for(
    site: &Site,
    module: &str,
    session: &str,
    people: &[&Person],
    options: &[&str],
) -> Answer {
    let path = format!("/activity_choice/choices/{module}/people/answers");
    let accounts: Vec<_> = people.iter().map(|p| p.id).collect();
    let body = json!({ "accounts": accounts, "options": options });
    site.call(Method::PUT, &path, Some(session), Some(body)).await
}

/// Reads a choice with a session.
pub(crate) async fn read(site: &Site, module: &str, session: &str) -> Value {
    let path = format!("/activity_choice/choices/{module}");
    site.get(session, &path).await.ok().body
}

/// Reads something of the people of a choice with a session.
pub(crate) async fn people(site: &Site, module: &str, session: &str, query: &str) -> Value {
    let path = format!("/activity_choice/choices/{module}/people{query}");
    site.get(session, &path).await.ok().body
}

/// The names of a page of people.
pub(crate) fn names(page: &Value) -> Vec<&str> {
    let items = page["items"].as_array().unwrap();
    items.iter().map(|one| one["name"].as_str().unwrap()).collect()
}
