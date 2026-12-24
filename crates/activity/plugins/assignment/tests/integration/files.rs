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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Who reads the files of an assignment: nobody but their author and whoever looks at their work.

use axum::http::{Method, StatusCode};
use serde_json::json;

use super::support::site::site;
use super::world::{FEEDBACK, WORK, assignment, at, grade, learners, read, refused, save, send, work_of};

#[tokio::test]
async fn a_file_is_read_by_its_author_and_whoever_looks_at_their_work_and_by_nobody_else() {
    let site = site().await;
    let course = site.course("F1").await;
    let people = learners(&site, &course, &["ana", "bea"]).await;
    let (ana, bea) = (&people[0], &people[1]);
    let (tess, otto) = (site.person("tess").await, site.person("otto").await);
    site.enrol(&course, "teacher", &[&tess]).await;
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    let file = send(&site, &module, &ana.session, WORK, "summer.txt").await;
    let reads = async |file: &str, session: Option<&str>| {
        let path = format!("/files/files/{file}");
        let told = site.call(Method::GET, &path, session, None).await;
        let linked = site
            .call(Method::POST, &format!("{path}/url"), session, Some(json!({})))
            .await;
        assert_eq!(
            told.status.is_success(),
            linked.status.is_success(),
            "{told:?} {linked:?}"
        );
        linked.status.is_success()
    };
    save(&site, &module, &ana.session, 0, json!({ "files": [file] }))
        .await
        .ok();
    assert!(reads(&file, Some(&ana.session)).await, "its author");
    assert!(
        !reads(&file, Some(&tess.session)).await,
        "a draft is only its author's"
    );
    let handed = json!({ "files": [file], "hand_in": true });
    save(&site, &module, &ana.session, 1, handed).await.ok();
    assert!(reads(&file, Some(&tess.session)).await, "handed in");
    for session in [Some(bea.session.as_str()), Some(otto.session.as_str()), None] {
        assert!(!reads(&file, session).await, "by who has nothing to do with it");
        let links = json!({ "files": [file] });
        let linked = site
            .call(Method::POST, "/files/links", session, Some(links))
            .await;
        assert!(!linked.body.to_string().contains(&file), "{linked:?}");
    }
    let taken = save(&site, &module, &bea.session, 0, json!({ "files": [file] })).await;
    assert!(
        !taken.status.is_success(),
        "nobody hands in the file of another: {taken:?}"
    );

    let back = send(&site, &module, &tess.session, FEEDBACK, "notes.txt").await;
    let given = json!({ "value": "80", "files": [back] });
    grade(&site, &module, &tess.session, (ana, 0), given).await.ok();
    assert!(
        reads(&back, Some(&ana.session)).await,
        "what is given back to them"
    );
    assert!(!reads(&back, Some(&bea.session)).await);
    let mine = read(&site, &module, &ana.session).await;
    assert_eq!(mine["mine"]["grade"]["files"][0]["name"], "notes.txt");
    site.drop().await;
}

#[tokio::test]
async fn a_file_left_out_is_deleted_and_the_others_keep_their_order() {
    let site = site().await;
    let course = site.course("F2").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    let mut files = Vec::new();
    for name in ["a.txt", "b.txt", "c.txt"] {
        files.push(send(&site, &module, &lea.session, WORK, name).await);
    }
    save(&site, &module, &lea.session, 0, json!({ "files": files }))
        .await
        .ok();
    let fewer = json!({ "files": [files[2], files[0]] });
    let kept = save(&site, &module, &lea.session, 1, fewer).await.ok().body;
    let names: Vec<_> = kept["mine"]["work"]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["c.txt", "a.txt"]);
    let gone = site
        .get(&lea.session, &format!("/files/files/{}", files[1]))
        .await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
    site.drop().await;
}

#[tokio::test]
async fn in_separate_groups_a_teacher_reaches_only_the_work_of_their_own() {
    let site = site().await;
    let course = site.course("F3").await;
    let people = learners(&site, &course, &["ana", "bea"]).await;
    let tess = site.person("tess").await;
    site.enrol(&course, "non_editing_teacher", &[&tess]).await;
    site.role_value(
        &course,
        "non_editing_teacher",
        "courses.groups.access_all",
        "deny",
    )
    .await;
    site.work_apart(&course).await;
    site.group(&course, "Blue", &[&people[0], &tess]).await;
    let red = site.group(&course, "Red", &[&people[1]]).await;
    let module = assignment(&site, &course, json!({})).await;
    let mut files = Vec::new();
    for person in &people {
        let file = send(&site, &module, &person.session, WORK, "summer.txt").await;
        save(&site, &module, &person.session, 0, json!({ "files": [file] }))
            .await
            .ok();
        files.push(file);
    }
    work_of(&site, &module, &tess.session, &people[0]).await.ok();
    let other = work_of(&site, &module, &tess.session, &people[1]).await;
    refused(&other, StatusCode::NOT_FOUND, "person_unknown");
    let graded = grade(
        &site,
        &module,
        &tess.session,
        (&people[1], 0),
        json!({ "value": "1" }),
    )
    .await;
    refused(&graded, StatusCode::NOT_FOUND, "person_unknown");
    let path = format!("/files/files/{}", files[1]);
    assert_eq!(site.get(&tess.session, &path).await.status, StatusCode::NOT_FOUND);
    let listed = site
        .get(&tess.session, &at(&module, "/submissions"))
        .await
        .ok()
        .body;
    assert_eq!(
        listed["counts"],
        json!({ "expected": 1, "handed_in": 1, "to_grade": 1 })
    );
    let denied = site
        .get(&tess.session, &at(&module, &format!("/submissions?group={red}")))
        .await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    site.drop().await;
}

#[tokio::test]
async fn a_file_is_handed_in_or_given_back_once() {
    let site = site().await;
    let course = site.course("F4").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    let file = send(&site, &module, &lea.session, WORK, "summer.txt").await;
    let twice = json!({ "files": [file, file] });
    let new = save(&site, &module, &lea.session, 0, twice.clone()).await;
    refused(&new, StatusCode::UNPROCESSABLE_ENTITY, "file_repeated");
    let once = json!({ "files": [file], "hand_in": true });
    save(&site, &module, &lea.session, 0, json!({ "files": [file] }))
        .await
        .ok();
    let there = save(&site, &module, &lea.session, 1, twice).await;
    refused(&there, StatusCode::UNPROCESSABLE_ENTITY, "file_repeated");
    save(&site, &module, &lea.session, 1, once).await.ok();

    let back = send(&site, &module, &site.admin, FEEDBACK, "notes.txt").await;
    let twice = json!({ "files": [back, back] });
    let answer = grade(&site, &module, &site.admin, (&lea, 0), twice).await;
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "file_repeated");
    site.drop().await;
}

#[tokio::test]
async fn a_draft_kept_before_the_assignment_asked_for_less_is_saved_and_not_handed_in() {
    let site = site().await;
    let course = site.course("F5").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    let mut files = Vec::new();
    for name in ["a.txt", "b.txt", "c.txt", "d.pdf"] {
        files.push(send(&site, &module, &lea.session, WORK, name).await);
    }
    let session = lea.session.as_str();
    save(&site, &module, session, 0, json!({ "files": files[..2] }))
        .await
        .ok();
    let stricter = json!({ "settings": { "file_kinds": "pdf", "max_files": 1 } });
    site.change(&module, stricter).await.ok();

    let words = json!({ "text": "<p>The sea</p>", "files": files[..2] });
    save(&site, &module, session, 1, words).await.ok();
    for (work, code) in [
        (json!({ "files": files[..2], "hand_in": true }), "too_many_files"),
        (json!({ "files": files[..1], "hand_in": true }), "file_kind"),
        (json!({ "files": [files[0], files[3]] }), "too_many_files"),
        (json!({ "files": files[2..3] }), "file_kind"),
    ] {
        let answer = save(&site, &module, session, 2, work).await;
        refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, code);
    }
    let fine = json!({ "files": files[3..], "hand_in": true });
    save(&site, &module, session, 2, fine).await.ok();
    site.drop().await;
}
