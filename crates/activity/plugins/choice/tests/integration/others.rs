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

//! Who chose what for whoever looks at it: the list, choosing for others and the file.

use axum::http::{StatusCode, header};
use http_body_util::BodyExt;
use serde_json::json;

use super::support::site::site;
use super::world::{FRIDAY, MONDAY, TUESDAY, choice, choose, choose_for, learners, names, people, read};

#[tokio::test]
async fn the_people_of_a_choice_are_found_by_what_they_chose() {
    let site = site().await;
    let course = site.course("O1").await;
    let learners = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let module = choice(&site, &course, 0, json!({})).await;
    choose(&site, &module, &learners[0].session, &[MONDAY]).await.ok();
    choose(&site, &module, &learners[1].session, &[TUESDAY])
        .await
        .ok();
    let seen = async |query: &str| {
        let page = people(&site, &module, &site.admin, query).await;
        assert_eq!(
            (&page["expected"], &page["answered"]),
            (&json!(3), &json!(2)),
            "{query}"
        );
        names(&page).into_iter().map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(seen("").await, ["ana", "bea", "cris"]);
    assert_eq!(seen("?answered=true").await, ["ana", "bea"]);
    assert_eq!(seen("?answered=false").await, ["cris"]);
    assert_eq!(seen(&format!("?option={TUESDAY}")).await, ["bea"]);
    assert_eq!(seen("?search=cr").await, ["cris"]);
    let refused = site
        .get(
            &learners[0].session,
            &format!("/activity_choice/choices/{module}/people"),
        )
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    site.drop().await;
}

#[tokio::test]
async fn a_teacher_chooses_for_others_at_any_time_and_takes_it_away() {
    let site = site().await;
    let course = site.course("O2").await;
    let learners = learners(&site, &course, &["ana", "bea"]).await;
    let (tess, otto) = (site.person("tess").await, site.person("otto").await);
    site.enrol(&course, "teacher", &[&tess]).await;
    let more = json!({ "closes_at": "2020-01-01T00:00:00Z", "change": false });
    let module = choice(&site, &course, 0, more).await;
    let all: Vec<_> = learners.iter().collect();
    choose_for(&site, &module, &tess.session, &all, &[FRIDAY])
        .await
        .ok();
    let found = read(&site, &module, &learners[0].session).await;
    assert_eq!(
        (&found["mine"], &found["by_other"]),
        (&json!([FRIDAY]), &json!(true))
    );
    choose_for(&site, &module, &tess.session, &all[..1], &[])
        .await
        .ok();
    assert_eq!(
        read(&site, &module, &learners[0].session).await["mine"],
        json!([])
    );

    let mine = choose_for(&site, &module, &learners[0].session, &all[1..], &[MONDAY]).await;
    assert_eq!(mine.status, StatusCode::FORBIDDEN);
    for person in [&otto, &tess] {
        let refused = choose_for(&site, &module, &tess.session, &[person], &[MONDAY]).await;
        assert_eq!(
            (refused.status, refused.code()),
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                "activity_choice.person_cannot_answer"
            )
        );
    }
    let nobody = choose_for(&site, &module, &tess.session, &[], &[MONDAY]).await;
    assert_eq!(
        (nobody.status, nobody.code()),
        (StatusCode::UNPROCESSABLE_ENTITY, "activity_choice.people_invalid")
    );
    site.drop().await;
}

#[tokio::test]
async fn who_chose_what_is_taken_to_a_file() {
    let site = site().await;
    let course = site.course("O3").await;
    let learners = learners(&site, &course, &["ana", "bea"]).await;
    for (several, chosen, head, line) in [
        (false, &[MONDAY][..], "name,answered_at,option", ",Monday"),
        (
            true,
            &[MONDAY, FRIDAY][..],
            "name,answered_at,Monday,Tuesday,Friday",
            ",1,0,1",
        ),
    ] {
        let module = choice(&site, &course, 0, json!({ "several": several })).await;
        choose(&site, &module, &learners[1].session, chosen).await.ok();
        let path = format!("/activity_choice/choices/{module}/export");
        let answer = site.raw(&site.admin, &path).await;
        assert_eq!(answer.headers()[header::CONTENT_TYPE], "text/csv; charset=utf-8");
        let text = answer.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8(text.to_vec()).unwrap();
        let lines: Vec<&str> = text.trim_start_matches('\u{feff}').lines().collect();
        assert_eq!((lines.len(), lines[0]), (2, head));
        assert!(
            lines[1].starts_with("bea,") && lines[1].ends_with(line),
            "{lines:?}"
        );
        let refused = site.get(&learners[0].session, &path).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }
    site.drop().await;
}
