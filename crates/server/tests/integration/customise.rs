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

//! Customisation through the server: a campus renames the words of courses, adds a custom field that
//! courses fill in, and turns groups off in one course.

use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::site::site;

/// The head of the smallest picture.
pub(crate) const PIXEL: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x02\0\0\0";

#[tokio::test]
async fn a_campus_renames_terms_adds_course_fields_and_turns_groups_off() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let campus = site.campus.to_string();
    let renamed = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{campus}/terms/courses.course"),
            Some(&admin),
            &[],
            Some(json!({ "language": "es", "singular": "asignatura", "plural": "asignaturas" })),
        )
        .await;
    assert_eq!(renamed.status, StatusCode::OK, "{}", renamed.body);
    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let scope = read.body["scope"].as_str().unwrap().to_owned();
    let term = site
        .call(
            Method::GET,
            &format!("/api/v1/customise/scopes/{scope}/terms/courses.course?language=es"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(term.body["plural"], "asignaturas", "{}", term.body);

    let field = site
        .call(
            Method::POST,
            &format!("/api/v1/customise/scopes/{campus}/fields"),
            Some(&admin),
            &[],
            Some(
                json!({ "kind": "courses.course", "code": "credits", "name": "Credits", "type": "integer" }),
            ),
        )
        .await;
    assert_eq!(field.status, StatusCode::CREATED, "{}", field.body);
    let set = site
        .call(
            Method::PUT,
            &format!("/api/v1/courses/courses/{course}/fields/credits"),
            Some(&admin),
            &[],
            Some(json!({ "value": 6 })),
        )
        .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);
    let fields = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}/fields"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(fields.body[0]["value"], 6, "{}", fields.body);

    let off = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{scope}/flags/courses.groups"),
            Some(&admin),
            &[],
            Some(json!({ "enabled": false })),
        )
        .await;
    assert_eq!(off.status, StatusCode::OK, "{}", off.body);
    let group = site
        .call(
            Method::POST,
            &format!("/api/v1/courses/courses/{course}/groups"),
            Some(&admin),
            &[],
            Some(json!({ "name": "Red" })),
        )
        .await;
    assert_eq!(group.status, StatusCode::CONFLICT, "{}", group.body);
    assert_eq!(group.code(), "customise.feature_off");
    site.drop().await;
}

#[tokio::test]
async fn a_course_page_is_arranged_and_the_theme_reaches_the_client_as_css() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let scope = read.body["scope"].as_str().unwrap().to_owned();
    let layout = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{scope}/layouts/courses.course"),
            Some(&admin),
            &[],
            Some(json!({ "placements": [
                { "widget": "widget_course_content", "x": 0, "y": 0, "w": 8, "h": 10 },
                { "widget": "widget_course_summary", "x": 8, "y": 3, "w": 4, "h": 4 },
                { "widget": "widget_text", "x": 8, "y": 0, "w": 4, "h": 2, "settings": { "heading": "Office hours", "text": "<p>Tuesdays<script>x()</script></p>" } }
            ] })),
        )
        .await;
    assert_eq!(layout.status, StatusCode::OK, "{}", layout.body);
    assert_eq!(layout.body["placements"][0]["settings"]["collapsed"], false);
    assert_eq!(
        layout.body["placements"][1]["settings"]["text"], "<p>Tuesdays</p>",
        "rich text is kept sanitised"
    );

    let campus = site.campus.to_string();
    let menu = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{campus}/menus/customise.main"),
            Some(&admin),
            &[],
            Some(json!({ "items": [{ "label": "Courses", "target": "/courses" }] })),
        )
        .await;
    assert_eq!(menu.status, StatusCode::OK, "{}", menu.body);

    let theme = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{campus}/theme"),
            Some(&admin),
            &[],
            Some(json!({ "tokens": { "primary": "#1d4ed8" } })),
        )
        .await;
    assert_eq!(theme.status, StatusCode::OK, "{}", theme.body);
    let css = site
        .call(
            Method::GET,
            &format!("/api/v1/customise/scopes/{scope}/theme.css"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert!(
        css.body.as_str().unwrap().contains("--k-color-primary: #1d4ed8;"),
        "{}",
        css.body
    );
    let refused = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{campus}/theme"),
            Some(&admin),
            &[],
            Some(json!({ "tokens": { "primary": "#0f766e", "on_primary": "#134e4a" } })),
        )
        .await;
    assert_eq!(
        refused.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        refused.body
    );
    assert_eq!(refused.code(), "customise.theme_invalid");
    site.drop().await;
}

#[tokio::test]
async fn a_rule_adds_who_enrols_to_a_group() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let scope = read.body["scope"].as_str().unwrap().to_owned();
    let group = site
        .call(
            Method::POST,
            &format!("/api/v1/courses/courses/{course}/groups"),
            Some(&admin),
            &[],
            Some(json!({ "name": "Newcomers" })),
        )
        .await;
    assert_eq!(group.status, StatusCode::CREATED, "{}", group.body);
    let group = group.body["id"].as_str().unwrap().to_owned();
    let rule = site
        .call(
            Method::POST,
            &format!("/api/v1/customise/scopes/{scope}/rules"),
            Some(&admin),
            &[],
            Some(json!({
                "name": "Newcomers join their group",
                "trigger": "enrol.enrolment_created",
                "actions": [{ "action": "courses.add_to_group", "params": { "group": group } }],
            })),
        )
        .await;
    assert_eq!(rule.status, StatusCode::CREATED, "{}", rule.body);
    let rule = rule.body["id"].as_str().unwrap().to_owned();
    let instance = site
        .call(
            Method::POST,
            &format!("/api/v1/enrol/courses/{course}/enrolment-instances"),
            Some(&admin),
            &[],
            Some(json!({ "method": "self", "name": "Self", "role": site.roles["learner"] })),
        )
        .await;
    assert_eq!(instance.status, StatusCode::CREATED, "{}", instance.body);
    let instance = instance.body["id"].as_str().unwrap().to_owned();
    let (lea, session) = site.learner(&admin, "lea@example.org").await;
    let joined = site
        .call(
            Method::POST,
            &format!("/api/v1/enrol/enrolment-instances/{instance}/self"),
            Some(&session),
            &[],
            Some(json!({})),
        )
        .await;
    assert_eq!(joined.status, StatusCode::CREATED, "{}", joined.body);

    site.deliver_events().await;
    let members = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/groups/{group}/members"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert!(members.body.to_string().contains(&lea), "{}", members.body);
    let runs = site
        .call(
            Method::GET,
            &format!("/api/v1/customise/rules/{rule}/runs"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(runs.body[0]["outcome"], "succeeded", "{}", runs.body);
    site.drop().await;
}

#[tokio::test]
async fn a_campus_exports_its_customisation_and_a_course_imports_it_after_review() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let scope = read.body["scope"].as_str().unwrap().to_owned();
    let campus = site.campus.to_string();
    site.call(
        Method::PUT,
        &format!("/api/v1/customise/scopes/{campus}/terms/courses.section"),
        Some(&admin),
        &[],
        Some(json!({ "singular": "week", "plural": "weeks" })),
    )
    .await;
    let exported = site
        .call(
            Method::POST,
            &format!("/api/v1/customise/scopes/{campus}/packages"),
            Some(&admin),
            &[],
            Some(json!({ "kinds": ["terms", "theme"] })),
        )
        .await;
    assert_eq!(exported.status, StatusCode::OK, "{}", exported.body);
    assert_eq!(exported.body["package"]["terms"][0]["singular"], "week");
    let preview = site
        .call(
            Method::POST,
            &format!("/api/v1/customise/scopes/{scope}/imports"),
            Some(&admin),
            &[],
            Some(exported.body["package"].clone()),
        )
        .await;
    assert_eq!(preview.status, StatusCode::CREATED, "{}", preview.body);
    assert_eq!(preview.body["differences"][0]["key"], "courses.section/en");
    let id = preview.body["id"].as_str().unwrap().to_owned();
    let applied = site
        .call(
            Method::POST,
            &format!("/api/v1/customise/imports/{id}/apply"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(applied.status, StatusCode::OK, "{}", applied.body);
    let term = site
        .call(
            Method::GET,
            &format!("/api/v1/customise/scopes/{scope}/terms/courses.section"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(term.body["origin"]["scope"], scope.as_str());
    site.drop().await;
}

#[tokio::test]
async fn the_content_of_a_course_keeps_its_one_size() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let scope = read.body["scope"].as_str().unwrap().to_owned();
    let grown = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{scope}/layouts/courses.course"),
            Some(&admin),
            &[],
            Some(json!({ "placements": [
                { "widget": "widget_course_content", "x": 0, "y": 0, "w": 12, "h": 10 },
                { "widget": "widget_course_summary", "x": 0, "y": 10, "w": 4, "h": 4 }
            ] })),
        )
        .await;
    assert_eq!(
        grown.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "the content of a course keeps its one size"
    );
}

#[tokio::test]
async fn the_languages_of_the_site_are_read_by_anyone_and_the_default_is_installed() {
    let site = site().await;
    let read = site
        .call(Method::GET, "/api/v1/customise/languages", None, &[], None)
        .await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    assert_eq!(
        (read.body["installed"].clone(), read.body["default"].clone()),
        (json!(["en"]), json!("en"))
    );
    assert_eq!(read.body["time_zone"], json!(null), "nobody chose one");
    let settings = site.context.service::<kampus_settings::Settings>().unwrap();
    let platform = site
        .context
        .service::<kampus_access::Access>()
        .unwrap()
        .platform()
        .await
        .unwrap()
        .unwrap();
    settings
        .set_as_operator("customise.languages", platform, Some(json!("en, es, fr")), false)
        .await
        .unwrap();
    settings
        .set_as_operator("customise.languages", site.campus, Some(json!("en, es")), false)
        .await
        .unwrap();
    settings
        .set_as_operator(
            "customise.default_language",
            site.campus,
            Some(json!("es")),
            false,
        )
        .await
        .unwrap();
    settings
        .set_as_operator(
            "customise.time_zone",
            platform,
            Some(json!("Atlantic/Canary")),
            false,
        )
        .await
        .unwrap();
    let read = site
        .call(Method::GET, "/api/v1/customise/languages", None, &[], None)
        .await;
    assert_eq!(
        (read.body["installed"].clone(), read.body["default"].clone()),
        (json!(["en", "es"]), json!("es"))
    );
    assert_eq!(
        read.body["time_zone"], "Atlantic/Canary",
        "the one of the platform"
    );
    site.drop().await;
}

#[tokio::test]
async fn the_sizes_of_page_of_lists_are_read_by_anyone_and_only_sensible_ones_kept() {
    let site = site().await;
    let read = site
        .call(Method::GET, "/api/v1/customise/lists", None, &[], None)
        .await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    assert_eq!(read.body["sizes"], json!([12, 24, 48, 96]));
    let settings = site.context.service::<kampus_settings::Settings>().unwrap();
    settings
        .set_as_operator(
            "customise.page_sizes",
            site.campus,
            Some(json!("50, 10, ten, 0, 10, 9000")),
            false,
        )
        .await
        .unwrap();
    let read = site
        .call(Method::GET, "/api/v1/customise/lists", None, &[], None)
        .await;
    assert_eq!(
        read.body["sizes"],
        json!([10, 50]),
        "sorted, once each, between 1 and 500"
    );
    settings
        .set_as_operator("customise.page_sizes", site.campus, Some(json!("none")), false)
        .await
        .unwrap();
    let read = site
        .call(Method::GET, "/api/v1/customise/lists", None, &[], None)
        .await;
    assert_eq!(
        read.body["sizes"],
        json!([12, 24, 48, 96]),
        "the usual ones when none is sensible"
    );
    site.drop().await;
}

#[tokio::test]
async fn the_logo_of_a_campus_is_set_from_an_upload_read_by_anyone_and_taken_away() {
    let site = site().await;
    let admin = site.session("admin").await;
    let opened = site
        .call(
            Method::POST,
            "/api/v1/files/uploads",
            Some(&admin),
            &[],
            Some(json!({ "area": "customise.brand", "scope": site.campus.to_string(), "name": "logo.png", "size": PIXEL.len() })),
        )
        .await;
    assert_eq!(opened.status, StatusCode::CREATED, "{}", opened.body);
    let upload = opened.body["id"].as_str().unwrap().to_owned();
    let sent = site
        .send_bytes(
            Method::PUT,
            &format!("/api/v1/files/uploads/{upload}"),
            &admin,
            PIXEL,
        )
        .await;
    assert_eq!(sent.status, StatusCode::OK, "{}", sent.body);
    let file = site
        .call(
            Method::POST,
            &format!("/api/v1/files/uploads/{upload}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(file.status, StatusCode::CREATED, "{}", file.body);
    let brand = format!("/api/v1/customise/scopes/{}/brand", site.campus);
    let given = site
        .call(
            Method::PUT,
            &format!("{brand}/logo"),
            Some(&admin),
            &[],
            Some(json!({ "file": file.body["id"] })),
        )
        .await;
    assert_eq!(given.status, StatusCode::NO_CONTENT, "{}", given.body);
    let read = site.call(Method::GET, &brand, None, &[], None).await;
    assert_eq!(
        read.status,
        StatusCode::OK,
        "anyone reads the brand: {}",
        read.body
    );
    assert_eq!(read.body["name"], "Kampus");
    assert_eq!(read.body["assets"][0]["kind"], "logo");
    assert!(
        read.body["assets"][0]["url"]
            .as_str()
            .unwrap()
            .contains("/files/"),
        "{}",
        read.body
    );
    let gone = site
        .call(
            Method::PUT,
            &format!("{brand}/logo"),
            Some(&admin),
            &[],
            Some(json!({ "file": null })),
        )
        .await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    let read = site.call(Method::GET, &brand, None, &[], None).await;
    assert_eq!(read.body["assets"], json!([]));
    site.drop().await;
}

#[tokio::test]
async fn every_term_of_a_scope_is_read_in_a_language() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus.to_string();
    let terms = site
        .call(
            Method::GET,
            &format!("/api/v1/customise/scopes/{campus}/terms?language=es"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(terms.status, StatusCode::OK, "{}", terms.body);
    assert!(
        terms
            .body
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["code"] == "courses.course" && t["language"] == "es"),
        "{}",
        terms.body
    );

    site.drop().await;
}

#[tokio::test]
async fn the_vocabulary_of_rules_lists_the_events_of_the_build_with_their_fields() {
    let site = site().await;
    let admin = site.session("admin").await;
    let vocabulary = site
        .call(
            Method::GET,
            "/api/v1/customise/rule-vocabulary",
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(vocabulary.status, StatusCode::OK, "{}", vocabulary.body);
    let triggers = vocabulary.body["triggers"].as_array().unwrap();
    assert!(
        !triggers.is_empty() && triggers.iter().all(|t| t["fields"].is_array()),
        "{}",
        vocabulary.body
    );
    assert!(vocabulary.body["actions"].is_array());
    let kinds = site
        .call(
            Method::GET,
            "/api/v1/customise/field-kinds",
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert!(
        kinds
            .body
            .as_array()
            .unwrap()
            .iter()
            .any(|k| k["code"] == "courses.course"),
        "{}",
        kinds.body
    );
    site.drop().await;
}

#[tokio::test]
async fn the_page_of_a_hidden_course_is_read_only_by_who_sees_the_course() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (lea, learner) = site.learner(&admin, "lea@example.org").await;
    site.enrol(&admin, &course, &lea, "learner").await;
    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let path = format!(
        "/api/v1/customise/scopes/{}/layouts/courses.course",
        read.body["scope"].as_str().unwrap()
    );
    let shown = site.call(Method::GET, &path, Some(&learner), &[], None).await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.body);
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.course set visibility = 'hidden'",
        site.db.prefix().schema("courses")
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let hidden = site.call(Method::GET, &path, Some(&learner), &[], None).await;
    assert_eq!(hidden.status, StatusCode::NOT_FOUND, "{}", hidden.body);
    let arranged = site.call(Method::GET, &path, Some(&admin), &[], None).await;
    assert_eq!(arranged.status, StatusCode::OK, "{}", arranged.body);
    site.drop().await;
}

#[tokio::test]
async fn a_main_menu_left_as_it_came_is_taken_back_and_one_somebody_changed_stays() {
    let site = site().await;
    let admin = site.session("admin").await;
    let path = format!("/customise/scopes/{}/menus/customise.main", site.campus);
    let step = kampus_customise::db::steps::STEPS
        .iter()
        .find(|s| s.sequence == 15)
        .unwrap();
    let upgrade = step.changes.iter().find_map(|change| match change {
        kampus_db::schema::Change::Postgres { sql, .. } => {
            Some(sql.replace("{schema}", &site.db.prefix().schema("customise")))
        }
        _ => None,
    });
    let upgrade = upgrade.unwrap();
    let item = |label: &str, target: &str| json!({ "label": label, "target": target });
    let as_it_came = [
        item("Inicio", "/"),
        item("Cursos", "/courses"),
        item("Notificaciones", "/notifications"),
    ];
    let renamed = [
        item("Inicio", "/"),
        item("Asignaturas", "/courses"),
        item("Notificaciones", "/notifications"),
    ];
    let longer = [
        item("Home", "/"),
        item("Courses", "/courses"),
        item("Library", "https://example.org"),
    ];
    for (items, left) in [(&as_it_came, 0), (&renamed, 3), (&longer, 3)] {
        site.done(
            &admin,
            Method::PUT,
            &path,
            Some(json!({ "items": items, "locked": false })),
        )
        .await;
        sqlx::raw_sql(sqlx::AssertSqlSafe(upgrade.clone()))
            .execute(site.db.pool())
            .await
            .unwrap();
        let menu = site.done(&admin, Method::GET, &path, None).await;
        assert_eq!(menu["items"].as_array().unwrap().len(), left, "{menu}");
    }
    site.drop().await;
}
