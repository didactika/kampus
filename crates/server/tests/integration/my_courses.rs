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

//! The courses of a person through the server: which they are, where each is in time, the marks the person puts on them,
//! how far they have gone in each and the total they have, asked for many courses at once.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::site::{Site, site};

/// A moment long gone and one far ahead.
const LONG_AGO: &str = "2020-01-01T00:00:00Z";
/// See [`LONG_AGO`].
const FAR_AHEAD: &str = "2090-01-01T00:00:00Z";

impl Site {
    /// Creates a published course with a name and its dates in a new category, and enrols an account in it.
    async fn joined(
        &self,
        admin: &str,
        name: &str,
        dates: (Option<&str>, Option<&str>),
        account: &str,
    ) -> String {
        let code = name.to_lowercase().replace(' ', "_");
        let place = format!("/courses/campuses/{}/categories", self.campus);
        let category = self
            .done(
                admin,
                Method::POST,
                &place,
                Some(json!({ "name": name, "code": code })),
            )
            .await;
        let course = self
            .done(
                admin,
                Method::POST,
                &format!("/courses/categories/{}/courses", category["id"].as_str().unwrap()),
                Some(json!({
                    "short_name": code, "full_name": name, "starts_at": dates.0, "ends_at": dates.1,
                })),
            )
            .await;
        let id = course["id"].as_str().unwrap().to_owned();
        self.publish(admin, &id).await;
        self.enrol(admin, &id, account, "learner").await;
        id
    }

    /// The courses of a session, with a query.
    async fn mine(&self, session: &str, query: &str) -> Value {
        let path = format!("/courses/campuses/{}/my-courses?{query}", self.campus);
        self.done(session, Method::GET, &path, None).await
    }

    /// What a visitor reads.
    async fn visited(&self, path: &str) -> Value {
        let answer = self
            .call(Method::GET, &format!("/api/v1{path}"), None, &[], None)
            .await;
        assert!(answer.status.is_success(), "{path}: {}", answer.body);
        answer.body
    }

    /// Marks a course and answers the status.
    async fn marked(&self, session: Option<&str>, course: &str, mark: Value) -> StatusCode {
        let path = format!("/api/v1/courses/courses/{course}/my-mark");
        self.call(Method::PUT, &path, session, &[], Some(mark))
            .await
            .status
    }
}

/// The names of the courses of an answer, in order.
fn names(found: &Value) -> Vec<&str> {
    found["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["course"]["full_name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn a_person_lists_the_courses_they_take_part_in_by_where_each_is_in_time() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (lea, session) = site.learner(&admin, "lea@example.org").await;
    let (_, outsider) = site.learner(&admin, "max@example.org").await;
    site.joined(&admin, "Chemistry", (Some(LONG_AGO), None), &lea)
        .await;
    site.joined(
        &admin,
        "Biology",
        (Some(LONG_AGO), Some("2021-01-01T00:00:00Z")),
        &lea,
    )
    .await;
    site.joined(&admin, "Álgebra", (Some(FAR_AHEAD), None), &lea)
        .await;
    let closed = site.joined(&admin, "Drawing", (None, None), &lea).await;
    site.moved(&admin, &closed, "archived").await;

    let all = site.mine(&session, "locale=es").await;
    assert_eq!(names(&all), ["Álgebra", "Biology", "Chemistry", "Drawing"]);
    assert_eq!(
        all["counts"],
        json!({ "all": 4, "in_progress": 1, "future": 1, "past": 2, "starred": 0, "put_away": 0 })
    );
    assert_eq!(all["items"][0]["stage"], "future");
    assert_eq!(all["items"][0]["course"]["category"]["path"], json!(["Álgebra"]));
    assert_eq!(
        names(&site.mine(&session, "view=in_progress").await),
        ["Chemistry"]
    );
    assert_eq!(names(&site.mine(&session, "view=future").await), ["Álgebra"]);
    assert_eq!(
        names(&site.mine(&session, "view=past").await),
        ["Biology", "Drawing"]
    );
    assert_eq!(names(&site.mine(&session, "q=algebra").await), ["Álgebra"]);
    let newest = site.mine(&session, "sort=newest").await;
    assert_eq!(names(&newest)[0], "Álgebra");
    assert_eq!(names(&newest)[3], "Drawing", "one without a start is last");

    assert_eq!(names(&site.mine(&outsider, "").await), [""; 0]);
    let visitor = site
        .visited(&format!("/courses/campuses/{}/my-courses", site.campus))
        .await;
    assert_eq!(visitor["items"], json!([]), "a visitor takes part in none");
    assert_eq!(visitor["counts"]["all"], json!(0));
    site.drop().await;
}

#[tokio::test]
async fn the_courses_of_a_person_come_in_pages_that_neither_skip_nor_repeat() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (lea, session) = site.learner(&admin, "lea@example.org").await;
    for name in ["One", "Two", "Three", "Four", "Five"] {
        site.joined(&admin, name, (None, None), &lea).await;
    }
    for sort in ["name", "newest"] {
        let mut found: Vec<String> = Vec::new();
        let mut after = String::new();
        loop {
            let page = site.mine(&session, &format!("sort={sort}&limit=2{after}")).await;
            found.extend(names(&page).into_iter().map(str::to_owned));
            match page["next"].as_str() {
                Some(next) => after = format!("&after={next}"),
                None => break,
            }
        }
        assert_eq!(found.len(), 5, "{sort}: {found:?}");
        found.sort();
        found.dedup();
        assert_eq!(found.len(), 5, "{sort}: {found:?}");
    }
    for wrong in ["limit=0", "after=AAAA", "view=mine", "sort=code"] {
        let path = format!("/courses/campuses/{}/my-courses?{wrong}", site.campus);
        let status = site.reads(Some(&session), &path).await;
        assert!(status.is_client_error(), "{wrong}: {status}");
    }
    site.drop().await;
}

#[tokio::test]
async fn a_star_and_putting_away_are_of_each_person_and_only_on_their_courses() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (lea, session) = site.learner(&admin, "lea@example.org").await;
    let (max, other) = site.learner(&admin, "max@example.org").await;
    let kept = site.joined(&admin, "Kept", (None, None), &lea).await;
    let away = site.joined(&admin, "Away", (None, None), &lea).await;
    site.enrol(&admin, &away, &max, "learner").await;

    let star = json!({ "starred": true, "put_away": false });
    let hide = json!({ "starred": true, "put_away": true });
    assert_eq!(
        site.marked(Some(&session), &kept, star.clone()).await,
        StatusCode::OK
    );
    assert_eq!(site.marked(Some(&session), &away, hide).await, StatusCode::OK);
    let all = site.mine(&session, "").await;
    assert_eq!(names(&all), ["Kept"]);
    assert_eq!(all["items"][0]["mark"], star);
    assert_eq!(
        (
            &all["counts"]["all"],
            &all["counts"]["starred"],
            &all["counts"]["put_away"]
        ),
        (&json!(1), &json!(1), &json!(1)),
        "one put away counts nowhere else"
    );
    assert_eq!(names(&site.mine(&session, "view=starred").await), ["Kept"]);
    assert_eq!(names(&site.mine(&session, "view=put_away").await), ["Away"]);
    assert_eq!(
        names(&site.mine(&other, "").await),
        ["Away"],
        "nobody else sees it"
    );

    let none = json!({ "starred": false, "put_away": false });
    assert_eq!(
        site.marked(Some(&session), &away, none.clone()).await,
        StatusCode::OK
    );
    assert_eq!(names(&site.mine(&session, "").await), ["Away", "Kept"]);
    assert_eq!(
        site.marked(Some(&other), &kept, none.clone()).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        site.marked(None, &kept, none).await,
        StatusCode::NOT_FOUND,
        "a visitor takes part in none"
    );
    let broken = json!({ "starred": "yes" });
    assert_eq!(
        site.marked(Some(&session), &kept, broken).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    site.drop().await;
}

#[tokio::test]
async fn how_far_a_person_has_gone_and_their_total_come_for_many_courses_at_once() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (lea, session) = site.learner(&admin, "lea@example.org").await;
    let graded = site.joined(&admin, "Graded", (None, None), &lea).await;
    let bare = site.joined(&admin, "Bare", (None, None), &lea).await;
    let (_, foreign) = site.open_course(&admin).await;
    let sections = format!("/courses/courses/{graded}/sections");
    let section = site.done(&admin, Method::GET, &sections, None).await;
    let place = format!(
        "/activities/sections/{}/course-modules",
        section[0]["id"].as_str().unwrap()
    );
    let mut pages = Vec::new();
    for title in ["One", "Two", "Only read"] {
        let body = json!({ "type": "activities.page", "title": title, "settings": { "content": "Hello" } });
        let page = site.done(&admin, Method::POST, &place, Some(body)).await;
        let id = page["id"].as_str().unwrap().to_owned();
        if title != "Only read" {
            let rules = format!("/progress/course-modules/{id}/rules");
            site.done(&admin, Method::PUT, &rules, Some(json!({ "kinds": ["manual"] })))
                .await;
        }
        pages.push(id);
    }
    let mark = format!("/progress/course-modules/{}/mark", pages[0]);
    site.done(&session, Method::PUT, &mark, None).await;
    let items = format!("/records/courses/{graded}/records/items");
    let record = site
        .done(
            &admin,
            Method::POST,
            &items,
            Some(json!({ "title": "Talk", "max": 10 })),
        )
        .await;
    let record = record["id"].as_str().unwrap().to_owned();
    site.done(
        &admin,
        Method::PUT,
        &format!("/records/records/{record}/grades"),
        Some(json!({ "grades": [{ "account": lea, "raw": 7 }] })),
    )
    .await;
    let records = site.context.service::<kampus_records::Records>().unwrap();
    records.recalculate().await.unwrap();

    let asked = format!("course={graded}&course={foreign}&course={bare}");
    let advances = site
        .done(
            &session,
            Method::GET,
            &format!("/progress/my-courses?{asked}"),
            None,
        )
        .await;
    assert_eq!(
        advances,
        json!([
            { "course": graded, "done": 1, "total": 2, "completed": false },
            { "course": bare, "done": 0, "total": 0, "completed": false },
        ]),
        "a course the person is not in is left out"
    );
    let totals_path = format!("/records/my-courses?{asked}");
    let totals = site.done(&session, Method::GET, &totals_path, None).await;
    assert_eq!(
        totals.as_array().unwrap().len(),
        1,
        "one without grades has no total: {totals}"
    );
    assert_eq!(totals[0]["course"], json!(graded));
    assert_eq!(totals[0]["grade"]["final"], json!("7"));
    assert_eq!(totals[0]["display"]["kind"], "points");

    let hidden = format!("/records/records/{record}/grades/{lea}/hidden");
    site.done(&admin, Method::PUT, &hidden, Some(json!({ "until": FAR_AHEAD })))
        .await;
    let totals = site.done(&session, Method::GET, &totals_path, None).await;
    assert_eq!(
        totals[0]["grade"],
        Value::Null,
        "a total of something hidden is not told"
    );

    for area in ["progress", "records"] {
        let path = format!("/{area}/my-courses");
        assert_eq!(
            site.visited(&format!("{path}?{asked}")).await,
            json!([]),
            "a visitor has none"
        );
        for wrong in [
            String::new(),
            "?course=physics".to_owned(),
            format!("?{asked}{}", format!("&course={bare}").repeat(100)),
        ] {
            let status = site.reads(Some(&session), &format!("{path}{wrong}")).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{area} {}", wrong.len());
        }
    }
    site.drop().await;
}
