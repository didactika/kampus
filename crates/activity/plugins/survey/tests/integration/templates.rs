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

//! Questions kept to be used again: where, by whom, and without the files of their notes.

use axum::http::Method;
use serde_json::json;

use super::support::site::site;
use super::world::{TYPE, learners, questions, read, refused, survey};

#[tokio::test]
async fn questions_are_kept_in_a_course_or_above_it_and_found_by_the_surveys_there() {
    let site = site().await;
    let course = site.course("T1").await;
    let elsewhere = site.course("T2").await;
    let people = learners(&site, &course, &["lea"]).await;
    let module = survey(&site, &course, json!({})).await;
    let path = format!("/activity_survey/surveys/{module}/templates");
    let kept = read(&site, &module, &site.admin, "/templates").await;
    let kinds: Vec<_> = kept["places"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["kind"].clone())
        .collect();
    assert_eq!(
        (kinds.first(), kinds.last()),
        (Some(&json!("course")), Some(&json!("campus")))
    );
    let place = |at: usize| kept["places"][at]["scope"].clone();

    let new = json!({ "name": " End of term ", "scope": place(0) });
    site.post(&site.admin, &path, new.clone()).await.ok();
    let twice = site.post(&site.admin, &path, new).await;
    assert_eq!(refused(&twice), (409, "activity_survey.template_exists"));
    let campus = json!({ "name": "Of everybody", "scope": place(kinds.len() - 1) });
    site.post(&site.admin, &path, campus).await.ok();
    for wrong in [
        json!({ "name": " ", "scope": place(0) }),
        json!({ "name": "x", "scope": elsewhere.scope }),
    ] {
        let answer = site.post(&site.admin, &path, wrong).await;
        assert_eq!(refused(&answer), (422, "activity_survey.template_invalid"));
    }
    let learner = site.get(&people[0].session, &path).await;
    assert_eq!(refused(&learner), (403, "access.denied"));

    let other = site.add(&elsewhere, TYPE, "Another", json!({})).await.ok().id();
    let there = read(&site, &other, &site.admin, "/templates").await;
    let names: Vec<_> = there["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].clone())
        .collect();
    assert_eq!(names, ["Of everybody"], "what a course keeps is its own");
    let here = read(&site, &module, &site.admin, "/templates").await;
    let own = here["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "End of term")
        .unwrap();
    assert_eq!((&own["questions"], &own["may_delete"]), (&json!(5), &json!(true)));
    let own = own["id"].as_str().unwrap();
    let hidden = site
        .get(
            &site.admin,
            &format!("/activity_survey/surveys/{other}/templates/{own}"),
        )
        .await;
    assert_eq!(refused(&hidden), (404, "activity_survey.template_not_found"));
    let used = read(&site, &module, &site.admin, &format!("/templates/{own}")).await;
    assert_eq!(used["questions"].as_array().unwrap().len(), questions().len());
    site.call(Method::DELETE, &format!("{path}/{own}"), Some(&site.admin), None)
        .await
        .ok();
    let gone = site.get(&site.admin, &format!("{path}/{own}")).await;
    assert_eq!(refused(&gone), (404, "activity_survey.template_not_found"));
    site.drop().await;
}
