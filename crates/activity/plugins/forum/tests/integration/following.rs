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

//! Following: who is told of what is written in a forum, at once or in a summary of the day, and who is not.

use axum::http::StatusCode;
use kampus_activity_forum::Forums;
use kampus_module::PrivacyRun;
use serde_json::{Value, json};
use sqlx::Row;

use super::support::site::{Site, site};
use super::world::{
    answers, arranges, at, deletes, first, forum, learners, listed, of, read, reads, refused, say, sql, start,
};

/// Tells of a message, as its job does; answers how many people it reached.
async fn tell(site: &Site, message: &str) -> u64 {
    let forums = site.context.service::<Forums>().unwrap();
    forums
        .tell(message.parse().unwrap(), &site.context)
        .await
        .unwrap()
}

/// Tells of the message that starts a discussion.
async fn tell_first(site: &Site, discussion: &str) -> u64 {
    let message = first(site, discussion, &site.admin).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    tell(site, &message).await
}

/// What somebody was told, the latest first: the type, without that of the forum, and what it is about.
async fn told(site: &Site, session: &str) -> Vec<(String, String)> {
    let inbox = site.get(session, "/notify/inbox").await.ok().body;
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    inbox["notifications"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let kind = text(&one["type"]).replace("activity_forum.", "");
            (kind, text(&one["payload"]["about"]))
        })
        .collect()
}

/// Something somebody was told.
fn one(kind: &str, about: &str) -> (String, String) {
    (kind.to_owned(), about.to_owned())
}

/// Chooses how much of a forum somebody is told of.
async fn chooses(site: &Site, module: &str, session: &str, what: &str) {
    let path = at(module, "/following");
    let now = site.put(session, &path, json!({ "told": what })).await.ok().body;
    assert_eq!(now["told"], what);
}

/// Follows a discussion or stops hearing of it.
async fn follows(site: &Site, discussion: &str, session: &str, follows: bool) {
    let path = of(discussion, "/following");
    site.put(session, &path, json!({ "follows": follows })).await.ok();
}

/// Whether somebody follows the first discussion of a forum.
async fn is_following(site: &Site, module: &str, session: &str) -> bool {
    listed(site, module, session).await["items"][0]["follows"] == true
}

#[tokio::test]
async fn whoever_writes_in_a_discussion_is_told_of_what_comes_after() {
    let site = site().await;
    let course = site.course("F1").await;
    let [lea, tom, ana] = learners(&site, &course, ["lea", "tom", "ana"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    assert_eq!(
        tell_first(&site, &discussion).await,
        0,
        "each person chooses what they follow"
    );
    assert!(is_following(&site, &module, &lea.session).await);
    assert!(!is_following(&site, &module, &tom.session).await);

    let answer = say(&site, &discussion, &tom.session, ("In June", None)).await;
    assert_eq!(tell(&site, &answer).await, 1);
    assert_eq!(tell(&site, &answer).await, 0, "nobody is told twice of the same");
    assert_eq!(told(&site, &lea.session).await, [one("answer", "The exam")]);
    let inbox = site.get(&lea.session, "/notify/inbox").await.ok().body;
    let payload = &inbox["notifications"][0]["payload"];
    assert_eq!(
        (&payload["module"], &payload["asked"]),
        (
            &json!(module),
            &json!({ "discussion": discussion, "message": answer })
        )
    );
    assert!(
        !inbox.to_string().contains("In June"),
        "what was written is not told"
    );
    assert_eq!(told(&site, &tom.session).await, [], "nor who wrote it");
    assert_eq!(told(&site, &ana.session).await, []);

    let answer = say(&site, &discussion, &lea.session, ("Thanks", None)).await;
    reads(&site, &discussion, &tom.session).await;
    assert_eq!(tell(&site, &answer).await, 0, "who has read it is not told");

    let answer = say(&site, &discussion, &lea.session, ("Really", None)).await;
    deletes(&site, &answer, &lea.session).await.ok();
    assert_eq!(tell(&site, &answer).await, 0, "what was taken back is not told");

    follows(&site, &discussion, &tom.session, false).await;
    follows(&site, &discussion, &ana.session, true).await;
    assert!(!is_following(&site, &module, &tom.session).await);
    say(&site, &discussion, &tom.session, ("One more", None)).await;
    assert!(
        !is_following(&site, &module, &tom.session).await,
        "to write does not undo what they said"
    );
    let answer = say(&site, &discussion, &lea.session, ("Last", None)).await;
    assert_eq!(tell(&site, &answer).await, 1);
    assert_eq!(told(&site, &ana.session).await, [one("answer", "The exam")]);
    site.drop().await;
}

#[tokio::test]
async fn everybody_is_told_of_an_announcement_and_nobody_chooses_not_to() {
    let site = site().await;
    let course = site.course("F2").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let settings = json!({ "kind": "announcements", "answered_announcements": true });
    let module = forum(&site, &course, settings).await;
    let following = &read(&site, &module, &lea.session).await["following"];
    assert_eq!(
        *following,
        json!({ "told": "started", "always": true, "daily": false })
    );
    let less = site
        .put(
            &lea.session,
            &at(&module, "/following"),
            json!({ "told": "mine" }),
        )
        .await;
    refused(&less, StatusCode::CONFLICT, "always_told");
    chooses(&site, &module, &tom.session, "everything").await;

    let discussion = start(&site, &module, &site.admin, "No class on Friday").await;
    assert_eq!(tell_first(&site, &discussion).await, 2);
    let told_of = one("announcement", "No class on Friday");
    assert_eq!(told(&site, &lea.session).await, std::slice::from_ref(&told_of));
    let answer = say(&site, &discussion, &site.admin, ("Nor on Monday", None)).await;
    assert_eq!(tell(&site, &answer).await, 1, "answers reach whoever wants them");
    assert_eq!(told(&site, &lea.session).await.len(), 1);
    assert_eq!(
        told(&site, &tom.session).await,
        [one("answer", "No class on Friday"), told_of]
    );
    site.drop().await;
}

#[tokio::test]
async fn how_much_people_are_told_is_what_the_forum_says_until_they_choose() {
    let site = site().await;
    let course = site.course("F3").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    for (setting, of_the_first, of_the_second) in [("mine", 0, 0), ("started", 2, 0), ("everything", 2, 2)] {
        let module = forum(&site, &course, json!({ "following": setting })).await;
        assert_eq!(
            read(&site, &module, &lea.session).await["following"]["told"],
            setting
        );
        let discussion = start(&site, &module, &site.admin, setting).await;
        assert_eq!(tell_first(&site, &discussion).await, of_the_first, "{setting}");
        assert_eq!(
            is_following(&site, &module, &lea.session).await,
            setting == "everything"
        );
        let answer = say(&site, &discussion, &site.admin, ("More", None)).await;
        assert_eq!(tell(&site, &answer).await, of_the_second, "{setting}");
    }
    let module = forum(&site, &course, json!({ "following": "everything" })).await;
    chooses(&site, &module, &lea.session, "mine").await;
    let discussion = start(&site, &module, &site.admin, "Another").await;
    assert_eq!(tell_first(&site, &discussion).await, 1);
    follows(&site, &discussion, &tom.session, false).await;
    let answer = say(&site, &discussion, &site.admin, ("More", None)).await;
    assert_eq!(tell(&site, &answer).await, 0);
    site.drop().await;
}

#[tokio::test]
async fn nobody_is_told_of_what_they_would_not_find() {
    let site = site().await;
    let course = site.course("F4").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let stranger = site.person("sam").await;
    let module = forum(&site, &course, json!({ "following": "everything" })).await;
    let away = site
        .put(
            &stranger.session,
            &at(&module, "/following"),
            json!({ "told": "everything" }),
        )
        .await;
    assert_eq!(away.status, StatusCode::NOT_FOUND);
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let message = first(&site, &discussion, &lea.session).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    site.change(&module, json!({ "visibility": { "mode": "hidden" } }))
        .await
        .ok();
    assert_eq!(tell(&site, &message).await, 0, "it is hidden");
    site.change(&module, json!({ "visibility": { "mode": "shown" } }))
        .await
        .ok();
    site.role_value(&course, "learner", "courses.course.view", "forbid")
        .await;
    assert_eq!(tell(&site, &message).await, 0, "they do not enter the course");
    assert_eq!(told(&site, &tom.session).await, []);
    site.drop().await;
}

#[tokio::test]
async fn groups_apart_are_told_of_theirs_only() {
    let site = site().await;
    let course = site.course("F5").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let red = site.group(&course, "Red", &[&lea]).await;
    let module = forum(&site, &course, json!({ "following": "everything" })).await;
    chooses(&site, &module, &tom.session, "everything").await;
    site.setting_at(&site.admin, &course.scope, "courses.group_mode", json!("visible"))
        .await
        .ok();
    let first_of = async |title: &str| {
        let what = json!({ "title": title, "body": "<p>Hello</p>", "groups": [red] });
        let made = site.post(&site.admin, &at(&module, "/discussions"), what).await;
        made.ok().body[0].as_str().unwrap().to_owned()
    };
    let seen = first_of("For red").await;
    assert_eq!(
        tell_first(&site, &seen).await,
        2,
        "the group and whoever chose to be told of all"
    );
    site.work_apart(&course).await;
    let apart = first_of("Only for red").await;
    assert_eq!(tell_first(&site, &apart).await, 1);
    assert_eq!(told(&site, &tom.session).await, [one("discussion", "For red")]);
    site.drop().await;
}

#[tokio::test]
async fn answers_that_wait_for_theirs_are_not_told_nor_what_is_for_one_person() {
    let site = site().await;
    let course = site.course("F6").await;
    let [lea, tom, ana] = learners(&site, &course, ["lea", "tom", "ana"]).await;
    let settings = json!({ "kind": "questions", "following": "everything" });
    let module = forum(&site, &course, settings).await;
    let discussion = start(&site, &module, &site.admin, "Why is it blue?").await;
    assert_eq!(tell_first(&site, &discussion).await, 3);
    for person in [&tom, &ana] {
        follows(&site, &discussion, &person.session, true).await;
    }
    let answer = say(&site, &discussion, &lea.session, ("Rayleigh", None)).await;
    assert_eq!(
        tell(&site, &answer).await,
        1,
        "whoever asked: it would tell that somebody has answered"
    );
    assert_eq!(told(&site, &tom.session).await.len(), 1);
    let answer = say(&site, &discussion, &tom.session, ("The sea", None)).await;
    assert_eq!(
        tell(&site, &answer).await,
        2,
        "whoever asked and whoever answered"
    );
    assert_eq!(told(&site, &ana.session).await.len(), 1);

    let alone = json!({ "body": "<p>Look again</p>", "parent": answer, "private": true });
    let alone = answers(&site, &discussion, &site.admin, alone).await.ok().id();
    assert_eq!(tell(&site, &alone).await, 1);
    assert_eq!(told(&site, &tom.session).await.len(), 2);
    assert_eq!(told(&site, &lea.session).await.len(), 2);

    let events = site.db.prefix().schema("events");
    let says = |private: bool| {
        format!(
            "select type_code, payload->>'to' as whom from {events}.event
             where payload->>'message' = $1 and (payload->>'private')::boolean = {private}"
        )
    };
    for (message, private, whom) in [(&alone, true, Some(tom.id.to_string())), (&answer, false, None)] {
        let row = sqlx::query(sqlx::AssertSqlSafe(says(private)))
            .bind(message)
            .fetch_one(site.db.pool())
            .await
            .unwrap();
        assert_eq!(
            row.get::<String, _>("type_code"),
            "activity_forum.message_written"
        );
        assert_eq!(
            row.get::<Option<String>, _>("whom"),
            whom,
            "whoever listens knows"
        );
    }

    let last = say(&site, &discussion, &lea.session, ("Sure", None)).await;
    arranges(&site, &discussion, &site.admin, json!({ "closed": true }))
        .await
        .ok();
    assert_eq!(tell(&site, &last).await, 3, "nothing waits in a closed one");
    site.drop().await;
}

/// Sends the summaries of the day; answers how many people they reached.
async fn summarise(site: &Site) -> u64 {
    let forums = site.context.service::<Forums>().unwrap();
    forums.summarise(&site.context).await.unwrap()
}

#[tokio::test]
async fn whoever_takes_it_once_a_day_is_told_of_all_at_once() {
    let site = site().await;
    let course = site.course("F7").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({ "following": "everything" })).await;
    let daily = async |session: &str, daily: bool| {
        let path = "/activity_forum/following";
        site.put(session, path, json!({ "daily": daily })).await.ok();
    };
    daily(&lea.session, true).await;
    assert_eq!(
        read(&site, &module, &lea.session).await["following"]["daily"],
        true
    );
    let exam = start(&site, &module, &site.admin, "The exam").await;
    let trip = start(&site, &module, &site.admin, "The trip").await;
    let gone = start(&site, &module, &site.admin, "By mistake").await;
    for discussion in [&exam, &trip, &gone] {
        assert_eq!(tell_first(&site, discussion).await, 2);
    }
    let answer = say(&site, &exam, &tom.session, ("In June?", None)).await;
    assert_eq!(tell(&site, &answer).await, 2, "whoever started it is told too");
    assert_eq!(told(&site, &lea.session).await, [], "nothing until the day ends");
    assert_eq!(told(&site, &tom.session).await.len(), 3);
    reads(&site, &trip, &lea.session).await;
    let mistake = first(&site, &gone, &site.admin).await;
    deletes(&site, mistake["id"].as_str().unwrap(), &site.admin)
        .await
        .ok();

    assert_eq!(summarise(&site).await, 1);
    assert_eq!(summarise(&site).await, 0, "what was sent does not wait any more");
    let inbox = site.get(&lea.session, "/notify/inbox").await.ok().body;
    let told_of = &inbox["notifications"][0];
    let payload = &told_of["payload"];
    assert_eq!(
        (
            &told_of["type"],
            &payload["about"],
            &payload["list"],
            &payload["messages"]
        ),
        (
            &json!("activity_forum.summary"),
            &json!("The exam"),
            &json!("The exam · Course F7 (2)"),
            &json!(2)
        ),
        "without what they read nor what was deleted: {inbox}"
    );
    daily(&lea.session, false).await;
    let answer = say(&site, &exam, &tom.session, ("Thanks", None)).await;
    assert_eq!(tell(&site, &answer).await, 2);
    assert_eq!(told(&site, &lea.session).await[0], one("answer", "The exam"));
    site.drop().await;
}

#[tokio::test]
async fn people_are_told_once_whoever_wrote_it_can_still_take_it_back() {
    let site = site().await;
    let course = site.course("F8").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let waits = async || -> Vec<i64> {
        let job = format!("{}.\"job\"", site.db.prefix().schema("tasks"));
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select round(extract(epoch from available_at - now()) / 60)::bigint from {job}
             where type_code = 'activity_forum.tell' order by available_at"
        )))
        .fetch_all(site.db.pool())
        .await
        .unwrap()
    };
    start(&site, &module, &lea.session, "The exam").await;
    assert_eq!(waits().await, [5]);
    site.setting(&site.admin, "activity_forum.edit_minutes", json!(0))
        .await
        .ok();
    start(&site, &module, &lea.session, "The trip").await;
    assert_eq!(waits().await, [0, 5], "at once where nothing is taken back");
    site.drop().await;
}

#[tokio::test]
async fn what_somebody_follows_is_given_to_them_and_goes_with_them() {
    let site = site().await;
    let course = site.course("F9").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({ "following": "everything" })).await;
    let discussion = start(&site, &module, &tom.session, "The exam").await;
    chooses(&site, &module, &lea.session, "started").await;
    follows(&site, &discussion, &lea.session, true).await;
    let path = "/activity_forum/following";
    site.put(&lea.session, path, json!({ "daily": true })).await.ok();
    tell_first(&site, &discussion).await;
    let handler = kampus_activity_forum::MODULE.privacy_handlers[0];
    let run = || PrivacyRun {
        category: handler.code,
        account: lea.id,
        services: &site.context,
        purge: true,
    };
    let given = (handler.export)(run()).await.unwrap();
    assert_eq!(
        given["follows"],
        json!({
            "forums": [{ "module": module, "told": "started" }],
            "discussions": [{ "discussion": discussion, "follows": true }],
            "once_a_day": true,
        })
    );
    (handler.erase)(run()).await.unwrap();
    for table in ["following", "discussion_following", "person", "summary_item"] {
        sql(
            &site,
            table,
            &format!(
                "do $$ begin if exists (select 1 from {{}} where account_id = '{}') then raise 'kept'; end if; end $$",
                lea.id
            ),
        )
        .await;
    }
    site.drop().await;
}
