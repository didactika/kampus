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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The reports of a course through the server: who opened what, who has not come in, who took part in an activity and
//! who completed the course, each with whom its reader may look at and without what they do not see.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::completion::run_queue;
use crate::reports::named;
use crate::site::{Site, site};

/// A course with a page, two assignments, one of them hidden, and three people who learn in it.
struct Taught {
    /// The site.
    site: Site,
    /// The session of the administrator.
    admin: String,
    /// The course.
    course: String,
    /// The scope of the course.
    scope: String,
    /// A page.
    page: String,
    /// An assignment.
    summer: String,
    /// An assignment only whoever teaches sees.
    hidden: String,
    /// Ana, Óscar and Zoë: their accounts and their sessions.
    people: [(String, String); 3],
}

impl Taught {
    /// The course and what is in it.
    async fn new() -> Self {
        let site = site().await;
        let admin = site.session("admin").await;
        let (_, course) = site.open_course(&admin).await;
        let ana = named(&site, &admin, &course, "one@example.org", "Ana Pérez").await;
        let oscar = named(&site, &admin, &course, "two@example.org", "Óscar Núñez").await;
        let zoe = named(&site, &admin, &course, "three@example.org", "Zoë Ana").await;
        let read = site
            .done(&admin, Method::GET, &format!("/courses/courses/{course}"), None)
            .await;
        let scope = read["scope"].as_str().unwrap().to_owned();
        let sections = format!("/courses/courses/{course}/sections");
        let sections = site.done(&admin, Method::GET, &sections, None).await;
        let place = format!(
            "/activities/sections/{}/course-modules",
            sections[0]["id"].as_str().unwrap()
        );
        let add = async |body: Value| {
            let made = site.done(&admin, Method::POST, &place, Some(body)).await;
            made["id"].as_str().unwrap().to_owned()
        };
        let page = json!({ "type": "activities.page", "title": "Read me", "settings": { "content": "x" } });
        let work = |title: &str, shown: &str| {
            json!({
                "type": "activity_assignment",
                "title": title,
                "visibility": { "mode": shown },
                "settings": { "hand_in": "text" },
            })
        };
        let page = add(page).await;
        let summer = add(work("My summer", "shown")).await;
        let hidden = add(work("The exam of June", "hidden")).await;
        Self {
            page,
            summer,
            hidden,
            people: [ana, oscar, zoe],
            site,
            admin,
            course,
            scope,
        }
    }

    /// Somebody opens a course module.
    async fn opens(&self, session: &str, module: &str) {
        let path = format!("/progress/course-modules/{module}/views");
        self.site.done(session, Method::POST, &path, None).await;
    }

    /// Takes a permission away from a role in the course.
    async fn denies(&self, role: kampus_access::RoleId, permission: &str) {
        let access: kampus_access::Access = self.site.context.service().unwrap();
        let boss = self.site.whoami(&self.admin).await.parse().unwrap();
        access
            .set_override(
                &kampus_access::Actor::Principal(boss),
                self.scope.parse().unwrap(),
                role,
                permission,
                Some(kampus_access::Value::Deny),
            )
            .await
            .unwrap();
    }

    /// Reads a report of the course.
    async fn read(&self, session: &str, code: &str, query: &str) -> Value {
        let path = format!("/reports/scopes/{}/reports/{code}?{query}", self.scope);
        self.site.done(session, Method::GET, &path, None).await
    }
}

/// What the first cell of each row says, and the other one asked for.
fn told(read: &Value, column: usize) -> Vec<(&str, &str)> {
    read["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let cell = &row[column];
            let said = ["title", "value", "name"]
                .iter()
                .find_map(|key| cell[key].as_str())
                .unwrap_or_else(|| cell["kind"].as_str().unwrap());
            (row[0]["name"].as_str().unwrap(), said)
        })
        .collect()
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn who_opened_what_is_told_to_whoever_teaches_without_what_they_do_not_see() {
    let t = Taught::new().await;
    let [(_, ana), (oscar_id, oscar), _] = &t.people;
    let visit = format!("/activities/courses/{}/visits", t.course);
    t.site.done(ana, Method::POST, &visit, None).await;
    t.opens(ana, &t.page).await;
    t.site.done(oscar, Method::POST, &visit, None).await;
    t.opens(&t.admin, &t.hidden).await;
    t.opens(&t.admin, &t.page).await;

    let offered = format!("/reports/scopes/{}/reports", t.scope);
    let offered = t.site.done(&t.admin, Method::GET, &offered, None).await;
    let codes: Vec<&str> = offered["reports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|report| report["code"].as_str().unwrap())
        .collect();
    assert_eq!(
        codes,
        [
            "activities.visits",
            "activities.absent",
            "progress.participation",
            "progress.completion"
        ]
    );

    let mut opened = told(&t.read(&t.admin, "activities.visits", "").await, 1)
        .into_iter()
        .map(|(who, what)| (who.to_owned(), what.to_owned()))
        .collect::<Vec<_>>();
    opened.retain(|(who, _)| who == "Ana Pérez" || who == "Óscar Núñez");
    assert_eq!(
        opened,
        [
            ("Óscar Núñez".to_owned(), "course".to_owned()),
            ("Ana Pérez".to_owned(), "Read me".to_owned()),
            ("Ana Pérez".to_owned(), "course".to_owned()),
        ],
        "the latest first"
    );
    let everything = t.read(&t.admin, "activities.visits", "").await.to_string();
    assert!(everything.contains("The exam of June"));
    let found = t.read(&t.admin, "activities.visits", "search=nunez").await;
    assert_eq!(told(&found, 1), [("Óscar Núñez", "course")]);
    let of_the_page = format!("activity={}", t.page);
    let of_the_page = t.read(&t.admin, "activities.visits", &of_the_page).await;
    assert_eq!(of_the_page["rows"].as_array().unwrap().len(), 2, "{of_the_page}");
    let before = t.read(&t.admin, "activities.visits", "to=2020-01-01").await;
    assert_eq!(before["rows"], json!([]));
    let first = t.read(&t.admin, "activities.visits", "limit=1").await;
    let next = first["next"].as_str().unwrap();
    let second = t
        .read(&t.admin, "activities.visits", &format!("limit=1&after={next}"))
        .await;
    assert_ne!(first["rows"], second["rows"]);

    let absent = t.read(&t.admin, "activities.absent", "days=1").await;
    assert_eq!(told(&absent, 1), [("Zoë Ana", "none_since")], "{absent}");
    assert_eq!(absent["total"], 1);
    let schema = t.site.db.prefix().schema("activities");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {schema}.last_visit set at = now() - interval '3 days' where account_id = '{oscar_id}'"
    )))
    .execute(t.site.db.pool())
    .await
    .unwrap();
    let absent = t.read(&t.admin, "activities.absent", "days=2").await;
    assert_eq!(
        told(&absent, 1),
        [("Óscar Núñez", "instant"), ("Zoë Ana", "none_since")]
    );
    let absent = t.read(&t.admin, "activities.absent", "days=4").await;
    assert_eq!(told(&absent, 1), [("Zoë Ana", "none_since")]);

    // Whoever teaches writes to those it tells of, who learn nothing of where it comes from.
    let messages = format!("/reports/scopes/{}/reports/activities.absent/messages", t.scope);
    let message = json!({ "choices": { "days": 4 }, "body": "<p>How are you?</p>" });
    let sent = t
        .site
        .done(&t.admin, Method::POST, &messages, Some(message.clone()))
        .await;
    assert_eq!(sent, json!({ "sent": 1, "left_out": 0 }));
    let read = async |session: &str| {
        let path = "/notify/conversations";
        t.site.done(session, Method::GET, path, None).await["items"].clone()
    };
    let (_, zoe) = &t.people[2];
    let mine = read(zoe).await;
    let path = format!(
        "/notify/conversations/{}/messages",
        mine[0]["id"].as_str().unwrap()
    );
    let mine = t.site.done(zoe, Method::GET, &path, None).await;
    assert_eq!(mine["items"][0]["body"], "<p>How are you?</p>");
    assert!(!mine.to_string().contains("absent"), "{mine}");
    assert_eq!(read(oscar).await, json!([]));
    for (session, path, status) in [
        (ana, &messages, StatusCode::FORBIDDEN),
        (
            &t.admin,
            &messages.replace("absent", "visits"),
            StatusCode::NOT_FOUND,
        ),
    ] {
        let path = format!("/api/v1{path}");
        let refused = t
            .site
            .call(Method::POST, &path, Some(session), &[], Some(message.clone()))
            .await;
        assert_eq!(refused.status, status, "{}", refused.body);
    }

    // Somebody who reads the visits and does not see what is hidden.
    let role = t.site.roles["non_editing_teacher"];
    let (helper, by_helper) = t.site.learner(&t.admin, "helper@example.org").await;
    t.site
        .enrol(&t.admin, &t.course, &helper, "non_editing_teacher")
        .await;
    let seen = t.read(&by_helper, "activities.visits", "").await.to_string();
    assert!(seen.contains("The exam of June"), "until it is taken away");
    t.denies(role, kampus_courses::permissions::HIDDEN_VIEW).await;
    let seen = t.read(&by_helper, "activities.visits", "").await.to_string();
    assert!(seen.contains("Read me"), "{seen}");
    assert!(!seen.contains("The exam of June"), "{seen}");

    let refused = format!("/api/v1/reports/scopes/{}/reports/activities.visits", t.scope);
    let refused = t.site.call(Method::GET, &refused, Some(ana), &[], None).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.body);
    t.site.drop().await;
}

#[tokio::test]
async fn taking_part_is_what_the_type_of_the_activity_says_and_not_that_it_was_opened() {
    let t = Taught::new().await;
    let [(_, ana), (_, oscar), _] = &t.people;
    t.opens(ana, &t.summer).await;
    t.opens(oscar, &t.summer).await;
    t.opens(oscar, &t.page).await;
    let work = format!("/api/v1/activity_assignment/assignments/{}/work", t.summer);
    let handed = t
        .site
        .call(
            Method::PUT,
            &work,
            Some(ana),
            &[("if-match", "\"0\"")],
            Some(json!({ "text": "<p>The sea.</p>", "hand_in": true })),
        )
        .await;
    assert!(handed.status.is_success(), "{}", handed.body);

    let of = |module: &str, more: &str| format!("activity={module}{more}");
    let read = async |query: String| t.read(&t.admin, "progress.participation", &query).await;
    let summer = read(of(&t.summer, "")).await;
    assert_eq!(
        told(&summer, 1),
        [
            ("Ana Pérez", "took_part"),
            ("Óscar Núñez", "opened"),
            ("Zoë Ana", "missing")
        ]
    );
    assert_eq!(
        told(&summer, 2),
        [
            ("Ana Pérez", "instant"),
            ("Óscar Núñez", "empty"),
            ("Zoë Ana", "empty")
        ]
    );
    let missing = read(of(&t.summer, "&show=missing")).await;
    assert_eq!(missing["total"], 2, "{missing}");
    let took = read(of(&t.summer, "&show=took_part")).await;
    assert_eq!(told(&took, 1), [("Ana Pérez", "took_part")]);

    // Somebody who reviews the work and does not read the visits of others learns nothing of them.
    let role = t.site.roles["non_editing_teacher"];
    let (helper, by_helper) = t.site.learner(&t.admin, "helper@example.org").await;
    t.site
        .enrol(&t.admin, &t.course, &helper, "non_editing_teacher")
        .await;
    t.denies(role, kampus_activities::permissions::VISITS_VIEW).await;
    let query = of(&t.summer, "");
    let summer = t.read(&by_helper, "progress.participation", &query).await;
    assert_eq!(
        told(&summer, 1),
        [
            ("Ana Pérez", "took_part"),
            ("Óscar Núñez", "missing"),
            ("Zoë Ana", "missing")
        ]
    );
    assert_eq!(
        told(&summer, 3),
        [
            ("Ana Pérez", "empty"),
            ("Óscar Núñez", "empty"),
            ("Zoë Ana", "empty")
        ]
    );

    let page = read(of(&t.page, "")).await;
    assert_eq!(
        told(&page, 1),
        [
            ("Ana Pérez", "missing"),
            ("Óscar Núñez", "opened"),
            ("Zoë Ana", "missing")
        ]
    );
    let took = read(of(&t.page, "&show=took_part")).await;
    assert_eq!(told(&took, 1), [("Óscar Núñez", "opened")]);

    let refused = |module: String| {
        format!(
            "/api/v1/reports/scopes/{}/reports/progress.participation{module}",
            t.scope
        )
    };
    let none = t
        .site
        .call(Method::GET, &refused(String::new()), Some(&t.admin), &[], None)
        .await;
    assert_eq!(none.code(), "reports.choice_invalid");
    let other = refused(format!("?activity={}", uuid::Uuid::nil()));
    let other = t.site.call(Method::GET, &other, Some(&t.admin), &[], None).await;
    assert_eq!(other.status, StatusCode::NOT_FOUND, "{}", other.body);
    t.site.drop().await;
}

#[tokio::test]
async fn where_everybody_stands_in_a_course_is_told_and_taken_to_a_file() {
    let t = Taught::new().await;
    let [(_, ana), ..] = &t.people;
    let rules = format!("/progress/course-modules/{}/rules", t.page);
    t.site
        .done(&t.admin, Method::PUT, &rules, Some(json!({ "kinds": ["view"] })))
        .await;
    let criteria = json!({ "criteria": [{ "kind": "activity", "module": t.page, "required": "done" }] });
    let set = format!("/progress/courses/{}/criteria", t.course);
    t.site.done(&t.admin, Method::PUT, &set, Some(criteria)).await;
    t.opens(ana, &t.page).await;
    run_queue(&t.site).await;

    let all = t.read(&t.admin, "progress.completion", "").await;
    assert_eq!(
        told(&all, 1),
        [
            ("Ana Pérez", "completed"),
            ("Óscar Núñez", "in_progress"),
            ("Zoë Ana", "in_progress")
        ]
    );
    assert_eq!(all["rows"][0][2], json!({ "kind": "share", "done": 1, "of": 1 }));
    assert_eq!(all["rows"][1][2], json!({ "kind": "share", "done": 0, "of": 1 }));
    let done = t.read(&t.admin, "progress.completion", "show=completed").await;
    assert_eq!(told(&done, 1), [("Ana Pérez", "completed")]);
    let rest = t.read(&t.admin, "progress.completion", "show=in_progress").await;
    assert_eq!(rest["total"], 2);

    let place = format!("/api/v1/reports/scopes/{}", t.scope);
    let asked = t
        .site
        .call(
            Method::POST,
            &format!("{place}/reports/progress.completion/exports"),
            Some(&t.admin),
            &[],
            Some(json!({ "show": "completed" })),
        )
        .await;
    assert_eq!(asked.status, StatusCode::ACCEPTED, "{}", asked.body);
    assert_eq!(asked.body["state"], "pending");
    let reports: kampus_reports::Reports = t.site.context.service().unwrap();
    assert_eq!(reports.run_exports(&t.site.context).await.unwrap(), 1);
    let mine = t
        .site
        .call(
            Method::GET,
            &format!("{place}/exports"),
            Some(&t.admin),
            &[],
            None,
        )
        .await;
    assert_eq!(mine.body[0]["state"], "completed", "{}", mine.body);
    let file = mine.body[0]["file"].as_str().unwrap();
    let url = format!("/api/v1/files/files/{file}/url");
    let url = t.site.call(Method::POST, &url, Some(&t.admin), &[], None).await;
    assert_eq!(url.status, StatusCode::OK, "{}", url.body);
    let refused = format!("/api/v1/files/files/{file}/url");
    let refused = t.site.call(Method::POST, &refused, Some(ana), &[], None).await;
    assert!(refused.status.is_client_error(), "{}", refused.body);
    t.site.drop().await;
}
