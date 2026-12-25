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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Discussions of groups: who reads each and who writes in it, with groups that work apart and with groups that see each
//! other.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::{Site, site};
use super::world::{
    answers, at, forum, learners, messages, of, read, refused, say, start, starts, texts, titles, unread,
};

/// Starts a discussion for some groups; answers their ids.
async fn for_groups(site: &Site, module: &str, session: &str, groups: &[&str]) -> Vec<String> {
    let first = json!({ "title": "For you", "body": "<p>Hello</p>", "groups": groups });
    let made = site.post(session, &at(module, "/discussions"), first).await.ok();
    let made = made.body.as_array().unwrap();
    made.iter().map(|id| id.as_str().unwrap().to_owned()).collect()
}

#[tokio::test]
async fn groups_apart_read_only_theirs_and_what_is_for_everybody() {
    let site = site().await;
    let course = site.course("G1").await;
    let [lea, tom, ana] = learners(&site, &course, ["lea", "tom", "ana"]).await;
    site.work_apart(&course).await;
    let red = site.group(&course, "Red", &[&lea]).await;
    let blue = site.group(&course, "Blue", &[&tom]).await;
    let module = forum(&site, &course, json!({})).await;
    let all = start(&site, &module, &site.admin, "Everybody").await;
    let made = for_groups(&site, &module, &site.admin, &[&red, &blue]).await;
    assert_eq!(made.len(), 2, "one each");
    assert_eq!(
        titles(&site, &module, &lea.session).await,
        ["For you", "Everybody"]
    );
    assert_eq!(titles(&site, &module, &ana.session).await, ["Everybody"]);
    assert_eq!(titles(&site, &module, &site.admin).await.len(), 3);
    let (of_red, of_blue) = (&made[0], &made[1]);
    let other = site.get(&lea.session, &of(of_blue, "/messages")).await;
    refused(&other, StatusCode::NOT_FOUND, "discussion_not_found");
    let other = answers(&site, of_blue, &lea.session, json!({ "body": "<p>x</p>" })).await;
    refused(&other, StatusCode::NOT_FOUND, "discussion_not_found");
    say(&site, of_red, &lea.session, ("Here", None)).await;
    let to_all = answers(&site, &all, &lea.session, json!({ "body": "<p>x</p>" })).await;
    refused(&to_all, StatusCode::FORBIDDEN, "other_group");
    assert_eq!(
        read(&site, &module, &lea.session).await["groups"][0]["name"],
        "Red"
    );
    let everybody = starts(&site, &module, &lea.session, "Mine").await;
    refused(&everybody, StatusCode::UNPROCESSABLE_ENTITY, "message_invalid");
    let first = json!({ "title": "Mine", "body": "<p>x</p>", "groups": [blue] });
    let not_theirs = site.post(&lea.session, &at(&module, "/discussions"), first).await;
    refused(&not_theirs, StatusCode::FORBIDDEN, "other_group");
    let none = starts(&site, &module, &ana.session, "Mine").await;
    refused(&none, StatusCode::FORBIDDEN, "no_group");
    for_groups(&site, &module, &lea.session, &[&red]).await;
    let query = format!("/discussions?group={red}");
    let of_red = site.get(&site.admin, &at(&module, &query)).await.ok().body;
    assert_eq!(of_red["total"], 2);
    let found = site
        .get(&tom.session, &at(&module, "/search?search=here"))
        .await
        .ok()
        .body;
    assert_eq!(found, json!([]), "what is of another group is not found");
    site.drop().await;
}

#[tokio::test]
async fn groups_that_see_each_other_read_all_and_write_in_theirs() {
    let site = site().await;
    let course = site.course("G2").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    site.setting_at(&site.admin, &course.scope, "courses.group_mode", json!("visible"))
        .await
        .ok();
    let red = site.group(&course, "Red", &[&lea]).await;
    site.group(&course, "Blue", &[&tom]).await;
    let module = forum(&site, &course, json!({})).await;
    let all = start(&site, &module, &site.admin, "Everybody").await;
    let of_red = for_groups(&site, &module, &lea.session, &[&red]).await.remove(0);
    assert_eq!(
        titles(&site, &module, &tom.session).await,
        ["For you", "Everybody"]
    );
    let page = messages(&site, &of_red, &tom.session, "").await;
    assert_eq!(
        (&page["discussion"]["may_answer"], &page["discussion"]["why_not"]),
        (&json!(false), &json!("activity_forum.other_group"))
    );
    let answer = answers(&site, &of_red, &tom.session, json!({ "body": "<p>x</p>" })).await;
    refused(&answer, StatusCode::FORBIDDEN, "other_group");
    say(&site, &all, &tom.session, ("Here", None)).await;
    site.drop().await;
}

#[tokio::test]
async fn a_discussion_of_a_group_that_is_gone_is_read_by_whoever_sees_every_group() {
    let site = site().await;
    let course = site.course("G3").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    site.work_apart(&course).await;
    let red = site.group(&course, "Red", &[&lea]).await;
    let blue = site.group(&course, "Blue", &[&lea]).await;
    let module = forum(&site, &course, json!({})).await;
    for_groups(&site, &module, &site.admin, &[&red, &blue]).await;
    site.delete_version(&site.admin, &format!("/courses/groups/{red}"), 1)
        .await
        .ok();
    assert_eq!(titles(&site, &module, &lea.session).await.len(), 1);
    assert_eq!(titles(&site, &module, &site.admin).await.len(), 2);
    site.drop().await;
}

#[tokio::test]
async fn a_forum_that_is_one_discussion_has_one_for_each_group() {
    let site = site().await;
    let course = site.course("G4").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    site.work_apart(&course).await;
    site.group(&course, "Red", &[&lea]).await;
    site.group(&course, "Blue", &[&tom]).await;
    let module = forum(&site, &course, json!({ "kind": "single" })).await;
    let all = read(&site, &module, &site.admin).await;
    assert_eq!(all["main"].as_array().unwrap().len(), 2);
    let main = |forum: &serde_json::Value| forum["main"][0]["discussion"].as_str().unwrap().to_owned();
    let red = read(&site, &module, &lea.session).await;
    let blue = read(&site, &module, &tom.session).await;
    assert_eq!(red["main"].as_array().unwrap().len(), 1);
    assert_ne!(main(&red), main(&blue));
    say(&site, &main(&red), &lea.session, ("Ours", None)).await;
    let page = messages(&site, &main(&blue), &tom.session, "").await;
    assert_eq!(texts(&page["items"], "body"), [""; 0]);
    let _ = unread;
    site.drop().await;
}
