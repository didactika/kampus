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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the tests of a survey do again and again.

use serde_json::{Value, json};

use super::support::site::{Answer, Course, Person, Site};

/// The type.
pub(crate) const TYPE: &str = "activity_survey";

/// Whether they came, a question with options.
pub(crate) const CAME: &str = "018f0000-0000-7000-8000-000000000010";

/// What they liked, of which several may be chosen, for whoever came.
pub(crate) const LIKED: &str = "018f0000-0000-7000-8000-000000000020";

/// What they think of it, a rating.
pub(crate) const RATED: &str = "018f0000-0000-7000-8000-000000000030";

/// How many hours, a number.
pub(crate) const HOURS: &str = "018f0000-0000-7000-8000-000000000040";

/// What they would change, a text.
pub(crate) const CHANGE: &str = "018f0000-0000-7000-8000-000000000050";

/// An option of a question: the question with another end.
pub(crate) fn option(question: &str, number: usize) -> String {
    format!("{}{number}", &question[..question.len() - 1])
}

/// The questions of a visit: whether they came, which has to be answered; for whoever did, what they liked; a rating
/// from one to three; the hours; and a text.
pub(crate) fn questions() -> Vec<Value> {
    let options = |question: &str, texts: &[&str], rated: bool| -> Vec<Value> {
        texts
            .iter()
            .enumerate()
            .map(|(at, text)| {
                let value = rated.then_some(at + 1);
                json!({ "id": option(question, at + 1), "text": text, "value": value })
            })
            .collect()
    };
    vec![
        json!({ "id": CAME, "kind": "choice", "text": "Did you come?", "required": true,
                "options": options(CAME, &["Yes", "No"], false) }),
        json!({ "id": LIKED, "kind": "choice", "text": "What did you like?", "several": true, "required": true,
                "options": options(LIKED, &["The garden", "The library"], false),
                "depends": { "question": CAME, "option": option(CAME, 1) } }),
        json!({ "id": RATED, "kind": "rating", "text": "How was it?",
                "options": options(RATED, &["Poor", "Fair", "Good"], true) }),
        json!({ "id": HOURS, "kind": "number", "text": "How many hours?", "min": "0", "max": "24" }),
        json!({ "id": CHANGE, "kind": "text", "text": "What would you change?" }),
    ]
}

/// Adds a survey with questions to a course.
pub(crate) async fn survey(site: &Site, course: &Course, settings: Value) -> String {
    let module = site.add(course, TYPE, "The visit", settings).await.ok().id();
    ask(site, &module, &site.admin, 1, &questions()).await.ok();
    module
}

/// Changes the questions with a session, from a version.
pub(crate) async fn ask(
    site: &Site,
    module: &str,
    session: &str,
    version: i64,
    questions: &[Value],
) -> Answer {
    let path = format!("/activity_survey/surveys/{module}/questions");
    site.put_version(session, &path, &json!(version), json!({ "questions": questions }))
        .await
}

/// The same questions or answers with identifiers of a course module, for a second survey of a site: from the end of its
/// own, since those made at the same moment begin the same.
pub(crate) fn of_module(module: &str, written: &Value) -> Value {
    let (first, second) = module[24..].split_at(8);
    let own = written
        .to_string()
        .replace("018f0000-0000-", &format!("{first}-{second}-"));
    serde_json::from_str(&own).unwrap()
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

/// What somebody who did not come answers.
pub(crate) fn stayed() -> Value {
    json!([{ "question": CAME, "options": [option(CAME, 2)] }])
}

/// What somebody who came answers: what they liked, how much, for how long and what they would change.
pub(crate) fn came(liked: &[usize], rated: usize, hours: &str, text: &str) -> Value {
    let liked: Vec<String> = liked.iter().map(|number| option(LIKED, *number)).collect();
    json!([
        { "question": CAME, "options": [option(CAME, 1)] },
        { "question": LIKED, "options": liked },
        { "question": RATED, "options": [option(RATED, rated)] },
        { "question": HOURS, "number": hours },
        { "question": CHANGE, "text": text },
    ])
}

/// Sends answers with a session.
pub(crate) async fn respond(site: &Site, module: &str, session: &str, answers: Value) -> Answer {
    let path = format!("/activity_survey/surveys/{module}/responses");
    site.post(session, &path, json!({ "answers": answers })).await
}

/// Reads something of a survey with a session.
pub(crate) async fn read(site: &Site, module: &str, session: &str, what: &str) -> Value {
    let path = format!("/activity_survey/surveys/{module}{what}");
    site.get(session, &path).await.ok().body
}

/// The status and the code of an answer.
pub(crate) fn refused(answer: &Answer) -> (u16, &str) {
    (answer.status.as_u16(), answer.code())
}

/// The fields of an answer that is not valid, each with its rule.
pub(crate) fn problems(answer: &Answer) -> Vec<(String, String)> {
    let fields = answer.body["fields"].as_array().unwrap();
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let mut problems: Vec<_> = fields
        .iter()
        .map(|field| (text(&field["field"]), text(&field["rule"])))
        .collect();
    problems.sort();
    problems
}
