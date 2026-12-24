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

//! Who gets into a course through the server: seeing its card in the catalogue opens nothing of its content, taking part
//! does, and guests read it, and only read it, while a way in is open to them.

use std::collections::BTreeMap;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::site::{Site, site};

/// The reads of a course that are its card, open to whoever sees it in the catalogue.
const CARD: [&str; 4] = [
    "/courses/courses/{id}",
    "/courses/courses/{id}/fields",
    "/enrol/courses/{id}/door",
    "/progress/courses/{id}/prerequisites",
];

/// The days a calendar is read for.
const WINDOW: &str = "from=2030-03-01T00:00:00Z&to=2030-03-31T00:00:00Z";

/// A course with something of each module in it, not published yet, and a learner who takes part.
struct Course {
    /// The course.
    id: String,
    /// Its scope.
    scope: String,
    /// A section of it.
    section: String,
    /// A page in the section.
    page: String,
    /// The file of a material of the section.
    file: String,
    /// A grade record, with a grade of the learner.
    record: String,
    /// A group with the learner in it.
    group: String,
    /// The learner.
    learner: String,
    /// The session of the learner.
    session: String,
}

impl Site {
    /// Sends a request that must succeed and answers what it says.
    pub(crate) async fn done(&self, session: &str, method: Method, path: &str, body: Option<Value>) -> Value {
        let answer = self
            .call(method, &format!("/api/v1{path}"), Some(session), &[], body)
            .await;
        assert!(answer.status.is_success(), "{path}: {}", answer.body);
        answer.body
    }

    /// The status of a read, signed in or as a visitor.
    pub(crate) async fn reads(&self, session: Option<&str>, path: &str) -> StatusCode {
        self.call(Method::GET, &format!("/api/v1{path}"), session, &[], None)
            .await
            .status
    }

    /// Builds the course.
    async fn furnished(&self, admin: &str) -> Course {
        let (_, id) = self.course(admin).await;
        let (learner, session) = self.learner(admin, "lea@example.org").await;
        self.enrol(admin, &id, &learner, "learner").await;
        let post = async |path: String, body: Value| self.done(admin, Method::POST, &path, Some(body)).await;
        let text = |value: &Value| value["id"].as_str().unwrap().to_owned();
        let course = self
            .done(admin, Method::GET, &format!("/courses/courses/{id}"), None)
            .await;
        let scope = course["scope"].as_str().unwrap().to_owned();
        let sections = self
            .done(
                admin,
                Method::GET,
                &format!("/courses/courses/{id}/sections"),
                None,
            )
            .await;
        let section = text(&sections[0]);
        let place = format!("/activities/sections/{section}/course-modules");
        let page =
            json!({ "type": "activities.page", "title": "Welcome", "settings": { "content": "Hello" } });
        let page = text(&post(place.clone(), page).await);
        let material = json!({ "type": "activities.file", "title": "Syllabus" });
        let material = text(&post(place, material).await);
        let upload = json!({
            "area": "activities.material",
            "scope": self.campus.to_string(),
            "name": "syllabus.txt",
            "size": 8,
        });
        let upload = text(&post("/files/uploads".to_owned(), upload).await);
        let sent = format!("/api/v1/files/uploads/{upload}");
        self.send_bytes(Method::PUT, &sent, admin, b"syllabus").await;
        let file = text(
            &self
                .done(admin, Method::POST, &format!("/files/uploads/{upload}"), None)
                .await,
        );
        self.done(
            admin,
            Method::PUT,
            &format!("/activities/course-modules/{material}/file"),
            Some(json!({ "file": file })),
        )
        .await;
        let items = format!("/records/courses/{id}/records/items");
        let record = text(&post(items, json!({ "title": "Talk", "max": 10 })).await);
        self.done(
            admin,
            Method::PUT,
            &format!("/records/records/{record}/grades"),
            Some(json!({ "grades": [{ "account": learner, "raw": 7 }] })),
        )
        .await;
        let group = text(
            &post(
                format!("/courses/courses/{id}/groups"),
                json!({ "name": "Lab A" }),
            )
            .await,
        );
        let member = json!({ "account": learner });
        post(format!("/courses/groups/{group}/members"), member).await;
        Course {
            id,
            scope,
            section,
            page,
            file,
            record,
            group,
            learner,
            session,
        }
    }

    /// The reads the API declares about the content of a course, with what the course has in the place of each
    /// identifier: a new route is among them without anyone adding it here.
    async fn content_reads(&self, course: &Course) -> BTreeMap<String, String> {
        let served = self
            .call(Method::GET, "/api/v1/openapi.json", None, &[], None)
            .await;
        let known = [
            ("/courses/{id}", &course.id),
            ("/sections/{id}", &course.section),
            ("/course-modules/{id}", &course.page),
            ("/records/{id}", &course.record),
            ("/groups/{id}", &course.group),
            ("/scopes/{id}", &course.scope),
        ];
        let areas = [
            "courses",
            "activities",
            "records",
            "progress",
            "calendar",
            "enrol",
        ];
        let paths = served.body["paths"].as_object().unwrap();
        paths
            .iter()
            .filter(|(path, methods)| {
                let area = path.split('/').nth(1).unwrap_or_default();
                methods["get"].is_object() && areas.contains(&area) && !CARD.contains(&path.as_str())
            })
            .filter_map(|(path, _)| {
                let (place, id) = known.iter().find(|(place, _)| path.contains(place))?;
                let filled = path
                    .replace(place, &place.replace("{id}", id))
                    .replace("{account}", &course.learner);
                let filled = if filled.ends_with("/calendar") {
                    format!("{filled}?{WINDOW}")
                } else {
                    filled
                };
                (!filled.contains('{')).then(|| (path.clone(), filled))
            })
            .collect()
    }
}

/// Whether a read was refused: what is not there for the reader, what they may not do, or a sign-in asked for.
fn refused(status: StatusCode) -> bool {
    [
        StatusCode::NOT_FOUND,
        StatusCode::FORBIDDEN,
        StatusCode::UNAUTHORIZED,
    ]
    .contains(&status)
}

/// The reads of the content that everyone who takes part has, while learners see the course.
const TAKING_PART: [&str; 8] = [
    "/courses/courses/{id}/sections",
    "/courses/sections/{id}",
    "/activities/sections/{id}/course-modules",
    "/activities/course-modules/{id}",
    "/calendar/courses/{id}/calendar",
    "/records/courses/{id}/my-grades",
    "/progress/courses/{id}/my-progress",
    "/progress/courses/{id}/abilities",
];

#[tokio::test]
async fn the_content_of_a_course_is_read_by_whoever_enters_it_and_by_nobody_else_in_every_state() {
    let site = site().await;
    let admin = site.session("admin").await;
    let course = site.furnished(&admin).await;
    let (teacher_id, teacher) = site.learner(&admin, "tom@example.org").await;
    site.enrol(&admin, &course.id, &teacher_id, "teacher").await;
    let (_, outsider) = site.learner(&admin, "max@example.org").await;
    let reads = site.content_reads(&course).await;
    assert!(reads.len() > 30, "the reads come from the API: {}", reads.len());
    let card = format!("/courses/courses/{}", course.id);
    let link = format!("/api/v1/files/files/{}/url", course.file);
    let mut wrong: Vec<String> = Vec::new();
    for state in ["draft", "published", "archived"] {
        if state != "draft" {
            site.moved(&admin, &course.id, state).await;
        }
        let shown = state != "draft";
        for (route, path) in &reads {
            let empty = route.ends_with("/file");
            for (who, session) in [("an administrator", &admin), ("a teacher", &teacher)] {
                let status = site.reads(Some(session), path).await;
                if !(status.is_success() || status == StatusCode::NOT_FOUND && empty) {
                    wrong.push(format!(
                        "{route} leads {who} nowhere in a course {state}: {status}"
                    ));
                }
            }
            for (who, session) in [("another person", Some(outsider.as_str())), ("a visitor", None)] {
                let status = site.reads(session, path).await;
                if !refused(status) {
                    wrong.push(format!("{route} of a course {state} for {who}: {status}"));
                }
            }
            let status = site.reads(Some(&course.session), path).await;
            let expected = if shown {
                !TAKING_PART.contains(&route.as_str()) || status == StatusCode::OK
            } else {
                refused(status)
            };
            if !expected {
                wrong.push(format!("{route} of a course {state} for a learner: {status}"));
            }
        }
        for route in CARD {
            let path = route.replace("{id}", &course.id);
            for session in [&outsider, &course.session] {
                let status = site.reads(Some(session), &path).await;
                if shown {
                    assert_eq!(status, StatusCode::OK, "{route} of a course {state}");
                } else {
                    assert_eq!(status, StatusCode::NOT_FOUND, "{route} of a course {state}");
                }
            }
            let status = site.reads(None, &path).await;
            assert_eq!(
                status.is_success(),
                shown,
                "{route} of a course {state} for a visitor: {status}"
            );
        }
        if shown {
            assert_eq!(
                site.reads(None, &card).await,
                StatusCode::OK,
                "visitors see the catalogue"
            );
            for (session, enters) in [(&outsider, false), (&course.session, true), (&teacher, true)] {
                let seen = site.done(session, Method::GET, &card, None).await;
                assert_eq!((&seen["enters"], &seen["guest"]), (&json!(enters), &json!(false)));
            }
        }
        for (session, reads) in [
            (Some(teacher.as_str()), true),
            (Some(course.session.as_str()), shown),
            (Some(outsider.as_str()), false),
            (None, false),
        ] {
            let file = site
                .call(Method::POST, &link, session, &[("x-kampus", "1")], None)
                .await;
            assert_eq!(file.status.is_success(), reads, "{state}: {}", file.body);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    site.drop().await;
}

#[tokio::test]
async fn a_course_seen_as_a_role_is_read_as_that_role_reads_it() {
    let site = site().await;
    let admin = site.session("admin").await;
    let course = site.furnished(&admin).await;
    site.moved(&admin, &course.id, "published").await;
    let card = format!("/courses/courses/{}", course.id);
    let own = site.done(&admin, Method::GET, &card, None).await;
    let other = site
        .done(
            &admin,
            Method::POST,
            &format!(
                "/courses/categories/{}/courses",
                own["category"].as_str().unwrap()
            ),
            Some(json!({ "short_name": "PHY102", "full_name": "Physics II" })),
        )
        .await;
    let other = other["id"].as_str().unwrap();
    site.moved(&admin, other, "published").await;
    let reads = site.content_reads(&course).await;
    let view = format!("/access/scopes/{}/view-as", course.scope);
    let link = format!("/api/v1/files/files/{}/url", course.file);
    let mut wrong: Vec<String> = Vec::new();
    for (role, enters) in [("learner", true), ("guest", false)] {
        let started = site.see_as(&admin, &course.scope, role).await;
        assert_eq!(started.status, StatusCode::CREATED, "{}", started.body);
        let seen = site.done(&admin, Method::GET, &card, None).await;
        assert_eq!(
            (&seen["enters"], &seen["guest"]),
            (&json!(enters), &json!(false)),
            "{role}"
        );
        let place = format!("/courses/scopes/{}", course.scope);
        let place = site.done(&admin, Method::GET, &place, None).await;
        assert_eq!(
            (&place["seen"], &place["enters"]),
            (&json!(true), &json!(enters)),
            "{role}"
        );
        for (route, path) in &reads {
            let status = site.reads(Some(&admin), path).await;
            let expected = if !enters {
                refused(status)
            } else if route.contains("{account}") {
                refused(status) || site.get(&admin, path).await.body == json!([])
            } else {
                refused(status) == refused(site.reads(Some(&course.session), path).await)
            };
            if !expected {
                wrong.push(format!("{route} seen as {role}: {status}"));
            }
        }
        let file = site
            .call(Method::POST, &link, Some(&admin), &[("x-kampus", "1")], None)
            .await;
        assert_eq!(file.status.is_success(), enters, "{role}: {}", file.body);
        let elsewhere = format!("/courses/courses/{other}");
        let elsewhere = site.done(&admin, Method::GET, &elsewhere, None).await;
        assert_eq!(elsewhere["enters"], false, "{role} only of the course seen");
        site.done(&admin, Method::DELETE, &view, None).await;
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn guests_read_a_course_open_to_them_and_leave_nothing_in_it() {
    let site = site().await;
    let admin = site.session("admin").await;
    let course = site.furnished(&admin).await;
    site.publish(&admin, &course.id).await;
    let (outsider_id, outsider) = site.learner(&admin, "max@example.org").await;
    let card = format!("/courses/courses/{}", course.id);
    let sections = format!("{card}/sections");
    let modules = format!("/activities/sections/{}/course-modules", course.section);
    let content = [
        sections.clone(),
        modules.clone(),
        format!("/activities/course-modules/{}", course.page),
        format!("/calendar/courses/{}/calendar?{WINDOW}", course.id),
    ];
    let link = format!("/api/v1/files/files/{}/url", course.file);
    let way = site
        .done(
            &admin,
            Method::POST,
            &format!("/enrol/courses/{}/enrolment-instances", course.id),
            Some(json!({ "method": "guest", "name": "Open day" })),
        )
        .await;
    assert!(
        way["role"].is_string(),
        "guests come in with the role of guests: {way}"
    );
    let door = format!("/api/v1/enrol/courses/{}/door", course.id);
    let at_the_door = async |session: Option<&str>| {
        let door = site.call(Method::GET, &door, session, &[], None).await;
        assert_eq!(door.status, StatusCode::OK, "{}", door.body);
        door.body
    };
    let told = at_the_door(Some(&outsider)).await;
    assert_eq!(told["guest"]["name"], "Open day");
    assert_eq!(told["guest"]["state"], "open");
    assert_eq!(told["guest"]["needs_account"], false);
    let told = at_the_door(None).await;
    assert_eq!(
        told["guest"]["needs_account"], true,
        "a visitor is told to sign in: {told}"
    );
    let told = at_the_door(Some(&course.session)).await;
    assert_eq!(
        told["guest"],
        Value::Null,
        "who takes part needs no way in: {told}"
    );
    let seen = site.done(&outsider, Method::GET, &card, None).await;
    assert_eq!((&seen["enters"], &seen["guest"]), (&json!(true), &json!(true)));
    for path in &content {
        assert_eq!(site.reads(Some(&outsider), path).await, StatusCode::OK, "{path}");
        assert_ne!(
            site.reads(None, path).await,
            StatusCode::OK,
            "a visitor needs the campus to allow it: {path}"
        );
    }
    let file = site.call(Method::POST, &link, Some(&outsider), &[], None).await;
    assert_eq!(file.status, StatusCode::OK, "{}", file.body);
    for path in [
        format!("{card}/groups"),
        format!("/courses/groups/{}/members", course.group),
        format!("/records/courses/{}/my-grades", course.id),
        format!("/progress/courses/{}/my-progress", course.id),
        format!("/enrol/courses/{}/participants", course.id),
    ] {
        assert_ne!(site.reads(Some(&outsider), &path).await, StatusCode::OK, "{path}");
    }
    let view = format!("/api/v1/progress/course-modules/{}/views", course.page);
    let opened = site.call(Method::POST, &view, Some(&outsider), &[], None).await;
    assert_eq!(opened.status, StatusCode::OK, "{}", opened.body);
    assert_eq!(opened.body["state"], "not_started", "{}", opened.body);
    let done = format!("/api/v1/progress/course-modules/{}/mark", course.page);
    let marked = site.call(Method::PUT, &done, Some(&outsider), &[], None).await;
    assert!(marked.status.is_client_error(), "{}", marked.body);
    let people = site
        .done(
            &admin,
            Method::GET,
            &format!("/enrol/courses/{}/participants", course.id),
            None,
        )
        .await;
    assert!(
        !people.to_string().contains(&outsider_id),
        "a guest is on no list"
    );

    let allowed = format!(
        "/api/v1/access/scopes/{}/overrides/{}/courses.guest.view",
        site.campus, site.roles["guest"]
    );
    let opened = site
        .call(
            Method::PUT,
            &allowed,
            Some(&admin),
            &[("if-match", "\"0\"")],
            Some(json!({ "value": "allow" })),
        )
        .await;
    assert_eq!(opened.status, StatusCode::NO_CONTENT, "{}", opened.body);
    for path in &content {
        assert_eq!(site.reads(None, path).await, StatusCode::OK, "{path}");
    }
    assert_eq!(at_the_door(None).await["guest"]["needs_account"], false);
    let file = site
        .call(Method::POST, &link, None, &[("x-kampus", "1")], None)
        .await;
    assert_eq!(file.status, StatusCode::OK, "{}", file.body);

    let instance = format!(
        "/api/v1/enrol/enrolment-instances/{}",
        way["id"].as_str().unwrap()
    );
    let version = format!("\"{}\"", way["version"]);
    let shut = site
        .call(
            Method::PUT,
            &instance,
            Some(&admin),
            &[("if-match", &version)],
            Some(json!({ "name": "Open day", "enabled": false })),
        )
        .await;
    assert_eq!(shut.status, StatusCode::OK, "{}", shut.body);
    assert_eq!(at_the_door(Some(&outsider)).await["guest"], Value::Null);
    for path in &content {
        for who in [Some(outsider.as_str()), None] {
            assert_ne!(site.reads(who, path).await, StatusCode::OK, "{path}");
        }
        assert_eq!(site.reads(Some(&course.session), path).await, StatusCode::OK);
    }
    site.drop().await;
}
