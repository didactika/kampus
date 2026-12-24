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

//! Reminding those who did not answer: asked for once a day, and told to them only.

use kampus_access::{Actor, PrincipalId};
use kampus_activity_survey::Surveys;
use serde_json::json;
use uuid::Uuid;

use super::support::site::site;
use super::world::{learners, read, refused, respond, stayed, survey};

#[tokio::test]
async fn those_who_did_not_answer_are_told_once_for_each_reminder() {
    let site = site().await;
    let course = site.course("M1").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let module = survey(&site, &course, json!({})).await;
    respond(&site, &module, &people[0].session, stayed()).await.ok();
    let part = read(&site, &module, &site.admin, "/participation").await;
    assert_eq!(
        (&part["expected"], &part["answered"], &part["may_remind"]),
        (&json!(3), &json!(1), &json!(true))
    );

    let path = format!("/activity_survey/surveys/{module}/reminders");
    let learner = site.post(&people[1].session, &path, json!(null)).await;
    assert_eq!(refused(&learner), (403, "access.denied"));
    site.post(&site.admin, &path, json!(null)).await.ok();
    let again = site.post(&site.admin, &path, json!(null)).await;
    assert_eq!(refused(&again), (409, "activity_survey.reminded_already"));
    let part = read(&site, &module, &site.admin, "/participation").await;
    assert!(
        part["reminded_at"].is_string() && part["may_remind"] == false,
        "{part}"
    );

    let surveys = site.context.service::<Surveys>().unwrap();
    let reminder = Uuid::now_v7();
    let tell = async |who: &Actor| {
        let id = module.parse().unwrap();
        surveys
            .tell_missing(who, id, reminder, &site.context)
            .await
            .unwrap()
    };
    assert_eq!(tell(&site.administrator).await, 2);
    assert_eq!(
        tell(&site.administrator).await,
        0,
        "the same reminder tells nobody twice"
    );
    let ana = Actor::Principal(PrincipalId::from_uuid(people[0].id));
    assert_eq!(tell(&ana).await, 0, "who does not run the course tells nobody");
    let inbox = site.get(&people[1].session, "/notify/inbox").await.ok().body;
    let told = &inbox["notifications"][0];
    assert_eq!(told["type"], "activity_survey.reminder", "{inbox}");
    assert_eq!(
        (&told["payload"]["about"], &told["payload"]["module"]),
        (&json!("The visit"), &json!(module))
    );
    site.drop().await;
}

#[tokio::test]
async fn nobody_is_reminded_of_a_survey_that_is_closed() {
    let site = site().await;
    let course = site.course("M2").await;
    learners(&site, &course, &["ana"]).await;
    let module = survey(&site, &course, json!({ "closes_at": "2020-01-01T00:00:00Z" })).await;
    let path = format!("/activity_survey/surveys/{module}/reminders");
    let closed = site.post(&site.admin, &path, json!(null)).await;
    assert_eq!(refused(&closed), (409, "activity_survey.closed"));
    site.drop().await;
}
