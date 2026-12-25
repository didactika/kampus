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

//! A survey keeps what every activity promises, with names and without them.

use serde_json::{Value, json};

use super::support::kit::{Subject, keeps_the_contract};
use super::support::site::{Answer, Site};
use super::world::{TYPE, ask, of_module, questions, respond};

/// A survey, with names or without.
fn subject(anonymous: bool) -> Subject {
    Subject {
        code: TYPE,
        settings: if anonymous {
            || json!({ "about": "<p>Tell us about the visit.</p>" })
        } else {
            || json!({ "about": "<p>Tell us about the visit.</p>", "anonymous": false })
        },
        prepare: Some(|site, module, session| Box::pin(prepare(site, module, session))),
        read: Some("/activity_survey/surveys/{module}"),
        take_part: Some(|site, module, session| Box::pin(answer(site, module, session))),
    }
}

/// Writes the questions, with something to read before them.
async fn prepare(site: &Site, module: &str, session: &str) -> Answer {
    let mut questions = questions();
    questions.insert(
        0,
        json!({ "id": "018f0000-0000-7000-8000-000000000060", "kind": "note", "content": "<p>It takes a minute.</p>" }),
    );
    let questions = of_module(module, &questions.into());
    ask(site, module, session, 1, questions.as_array().unwrap()).await
}

/// Answers it, with the last option of each question that has them: a copy has questions of its own.
async fn answer(site: &Site, module: &str, session: &str) -> Answer {
    let asked = site
        .get(session, &format!("/activity_survey/surveys/{module}"))
        .await;
    if !asked.status.is_success() {
        return asked;
    }
    let answers: Value = asked.body["questions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|question| question["depends"].is_null())
        .filter_map(|question| {
            let last = question["options"].as_array()?.last()?["id"].clone();
            Some(json!({ "question": question["id"], "options": [last] }))
        })
        .collect();
    respond(site, module, session, answers).await
}

#[tokio::test]
async fn a_survey_with_names_keeps_what_every_activity_promises() {
    keeps_the_contract(&subject(false)).await;
}

#[tokio::test]
async fn an_anonymous_survey_keeps_what_every_activity_promises() {
    keeps_the_contract(&subject(true)).await;
}
