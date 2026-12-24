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

//! What installed plugins show and what their actions answer: a widget at its place on a page, with the settings the
//! page keeps, and the pages of a local plugin, for whoever may see each.

use axum::http::{Method, StatusCode};
use kampus_plugins::Plugins;
use serde_json::{Value, json};

use crate::guest::{Guest, call};
use crate::plugins::packed;
use crate::site::{Answer, Site, site};

/// Where plugins show things.
const PLUGINS: &str = "/api/v1/plugins";

/// A widget with a title written in every language.
const WIDGET: &str = r#"
[plugin]
id = "org.example.board"
type = "widget"
name = "board"
version = "1.0.0"
publisher = "org.example"
sdk = "^1.0"
license = "MIT"
summary = "A board."

[[widget.sizes]]
page = "courses.course"
min = [2, 1]
default = [4, 2]
max = [12, 6]
resize = "both"

[[widget.settings]]
name = "title"
type = "text"
max = 100
default = "Untitled"
translatable = true
"#;

/// A local plugin with a page for anyone and another for whoever holds its permission.
const LOCAL: &str = r#"
[plugin]
id = "org.example.minutes"
type = "local"
name = "minutes"
version = "1.0.0"
publisher = "org.example"
sdk = "^1.0"
license = "MIT"
summary = "Minutes of meetings."

[capabilities]
files = "Keeps its images."

[[permissions]]
name = "all.view"
kind = "read"
risks = ["personal_data"]
lowest = "campus"
roles = []

[[pages]]
name = "index"

[[pages]]
name = "all"
permission = "all.view"
"#;

/// Answers a text it was given as the view: those are the numbers of its address and its length.
fn echoes(at: u8, length: u8) -> String {
    format!(
        "(i32.store8 (i32.const 1024) (i32.const 0)) (i32.store (i32.const 1028) (local.get {at}))
         (i32.store (i32.const 1032) (local.get {length})) (i32.const 1024)"
    )
}

/// Answers the input of an action as the view that takes the place of the one shown, with a message.
const ANSWERS_INPUT: &str =
    "(i32.store8 (i32.const 1024) (i32.const 0)) (i32.store8 (i32.const 1028) (i32.const 1))
     (i32.store (i32.const 1032) (local.get 8)) (i32.store (i32.const 1036) (local.get 9))
     (i32.store8 (i32.const 1040) (i32.const 1)) (i32.store8 (i32.const 1044) (i32.const 1))
     (i32.store (i32.const 1048) (i32.const 16)) (i32.store (i32.const 1052) (i32.const 5))
     (i32.store8 (i32.const 1056) (i32.const 0)) (i32.const 1024)";

/// What the components of these tests keep.
const DATA: &str = r#"(data (i32.const 16) "Saved") (data (i32.const 32) "{\"title\":\"Minutes\"}")"#;

impl Site {
    /// A course seen by who is in it, with the widget on its page: the scope of the course.
    async fn board(&self, admin: &str, course: &str, settings: Value) -> String {
        let read = self.get(admin, &format!("/courses/courses/{course}")).await;
        let scope = read.body["scope"].as_str().unwrap().to_owned();
        let path = format!("/api/v1/customise/scopes/{scope}/layouts/courses.course");
        let body = json!({ "placements": [
            { "widget": "widget_course_content", "x": 0, "y": 0, "w": 8, "h": 10 },
            { "widget": "widget_board", "x": 8, "y": 0, "w": 4, "h": 2, "settings": settings },
            { "widget": "widget_course_summary", "x": 8, "y": 2, "w": 4, "h": 4 }
        ] });
        let placed = self.call(Method::PUT, &path, Some(admin), &[], Some(body)).await;
        assert_eq!(placed.status, StatusCode::OK, "{}", placed.body);
        scope
    }

    /// What a page of the plugin shows.
    async fn minutes(&self, who: Option<&str>, page: &str) -> Answer {
        let path = format!("{PLUGINS}/pages/local_minutes/{page}");
        self.call(Method::GET, &path, who, &[], None).await
    }

    /// What the page of the plugin answers to an action that receives something.
    async fn minutes_act(&self, who: Option<&str>, input: Value) -> Answer {
        let path = format!("{PLUGINS}/pages/local_minutes/index/actions/show");
        let body = json!({ "address": { "path": "2027/january", "query": "order=name" }, "input": input });
        self.call(Method::POST, &path, who, &[], Some(body)).await
    }
}

/// The address of what the widget shows.
fn at(scope: &str, x: u8, language: &str) -> String {
    format!(
        "{PLUGINS}/widgets/widget_board/view?page=courses.course&scope={scope}&x={x}&y=0&language={language}"
    )
}

#[tokio::test]
async fn a_widget_shows_at_its_place_with_the_settings_of_the_page_and_to_whoever_sees_it() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let guest = Guest {
        render: &echoes(4, 5),
        act: ANSWERS_INPUT,
        data: DATA,
        ..Guest::default()
    };
    let installed = site.installed(&admin, packed(WIDGET, &guest, Some(&key))).await;
    assert_eq!(installed.status, StatusCode::OK, "{}", installed.body);
    let (_, course) = site.open_course(&admin).await;
    let scope = site
        .board(
            &admin,
            &course,
            json!({ "title": { "en": "Notes", "es": "Notas" } }),
        )
        .await;
    let (lea_id, lea) = site.learner(&admin, "lea@example.org").await;

    let outside = site
        .call(Method::GET, &at(&scope, 8, "es"), Some(&lea), &[], None)
        .await;
    assert_eq!(outside.status, StatusCode::NOT_FOUND, "{}", outside.body);
    site.enrol(&admin, &course, &lea_id, "learner").await;
    let shown = site
        .call(Method::GET, &at(&scope, 8, "es"), Some(&lea), &[], None)
        .await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.body);
    assert_eq!(shown.body["view"]["title"], "Notas");
    assert_eq!(shown.body["plugin"], "Registro");
    let other_language = site
        .call(Method::GET, &at(&scope, 8, "fr"), Some(&lea), &[], None)
        .await;
    assert_eq!(other_language.body["view"]["title"], "Notes");
    let elsewhere = site
        .call(Method::GET, &at(&scope, 7, "es"), Some(&lea), &[], None)
        .await;
    assert_eq!(elsewhere.status, StatusCode::NOT_FOUND);
    let visitor = site
        .call(Method::GET, &at(&scope, 8, "es"), None, &[], None)
        .await;
    assert_eq!(visitor.status, StatusCode::NOT_FOUND, "{}", visitor.body);
    let wrong = format!("{}&time_zone=%3Cb%3E", at(&scope, 8, "es"));
    let wrong = site.call(Method::GET, &wrong, Some(&lea), &[], None).await;
    assert_eq!(wrong.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(wrong.code(), "plugins.request_invalid");

    let action = format!("{PLUGINS}/widgets/widget_board/actions/save");
    let place = json!({ "page": "courses.course", "scope": scope, "x": 8, "y": 0, "language": "es" });
    let body = json!({ "place": place, "input": { "title": "Other" } });
    let acted = site
        .call(Method::POST, &action, Some(&lea), &[], Some(body))
        .await;
    assert_eq!(acted.status, StatusCode::OK, "{}", acted.body);
    assert_eq!(acted.body["shown"]["view"]["title"], "Other");
    assert_eq!(
        acted.body["message"],
        json!({ "tone": "success", "text": "Saved" })
    );
    let large = json!({ "place": place, "input": { "title": "a".repeat(300_000) } });
    let large = site
        .call(Method::POST, &action, Some(&lea), &[], Some(large))
        .await;
    assert_eq!(large.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", large.body);

    site.drop().await;
}

#[tokio::test]
async fn whoever_sees_as_another_role_looks_at_plugins_and_runs_none_of_their_actions() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let guest = Guest {
        render: &echoes(4, 5),
        act: ANSWERS_INPUT,
        data: DATA,
        ..Guest::default()
    };
    site.installed(&admin, packed(WIDGET, &guest, Some(&key))).await;
    site.installed(&admin, packed(LOCAL, &guest, Some(&key))).await;
    let (_, course) = site.open_course(&admin).await;
    let scope = site.board(&admin, &course, json!({})).await;
    let action = format!("{PLUGINS}/widgets/widget_board/actions/save");
    let place = json!({ "page": "courses.course", "scope": scope, "x": 8, "y": 0 });
    let body = json!({ "place": place, "input": { "title": "Other" } });

    let seen = site.see_as(&admin, &scope, "learner").await;
    assert_eq!(seen.status, StatusCode::CREATED);
    let shown = site
        .call(Method::GET, &at(&scope, 8, "en"), Some(&admin), &[], None)
        .await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.body);
    let of_a_widget = site
        .call(Method::POST, &action, Some(&admin), &[], Some(body.clone()))
        .await;
    let of_a_page = site.minutes_act(Some(&admin), json!({ "title": "Other" })).await;
    for refused in [of_a_widget, of_a_page] {
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.body);
        assert_eq!(refused.code(), "access.view_as_read_only");
    }

    let leaves = format!("/api/v1/access/scopes/{scope}/view-as");
    let left = site.call(Method::DELETE, &leaves, Some(&admin), &[], None).await;
    assert_eq!(left.status, StatusCode::NO_CONTENT, "{}", left.body);
    let acted = site
        .call(Method::POST, &action, Some(&admin), &[], Some(body))
        .await;
    assert_eq!(acted.status, StatusCode::OK, "{}", acted.body);
    site.drop().await;
}

#[tokio::test]
async fn a_page_opens_for_whoever_holds_its_permission_and_only_shows_the_images_of_its_plugin() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let guest = Guest {
        data: DATA,
        render: "(i32.store8 (i32.const 1024) (i32.const 0)) (i32.store (i32.const 1028) (i32.const 32))
                 (i32.store (i32.const 1032) (i32.const 19)) (i32.const 1024)",
        act: ANSWERS_INPUT,
        ..Guest::default()
    };
    site.installed(&admin, packed(LOCAL, &guest, Some(&key))).await;
    let (_, lea) = site.learner(&admin, "lea@example.org").await;

    let shown = site
        .minutes(Some(&lea), "index?path=2027&query=order%3Dname")
        .await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.body);
    assert_eq!(shown.body["view"]["title"], "Minutes");
    let refused = site.minutes(Some(&lea), "all").await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    assert_eq!(site.minutes(Some(&admin), "all").await.status, StatusCode::OK);
    assert_eq!(site.minutes(None, "index").await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        site.minutes(Some(&lea), "other").await.status,
        StatusCode::NOT_FOUND
    );
    let native = format!("{PLUGINS}/pages/widget_text/index");
    let native = site.call(Method::GET, &native, Some(&lea), &[], None).await;
    assert_eq!(native.status, StatusCode::NOT_FOUND);
    assert_eq!(
        site.minutes_act(None, json!({})).await.status,
        StatusCode::UNAUTHORIZED
    );

    let plugins: Plugins = site.context.service().unwrap();
    let campus = plugins.platform();
    let origin = |account: &str| {
        let manifest = std::sync::Arc::new(kampus_plugin_host::Manifest::parse(LOCAL).unwrap());
        let mut call = call();
        call.account = Some(account.parse().unwrap());
        call.campus = Some(site.campus.as_uuid());
        call.scope = Some(site.campus.as_uuid());
        kampus_plugin_host::platform::Origin {
            schema: std::sync::Arc::new(manifest.schema()),
            manifest,
            component: "local_minutes".into(),
            call: std::sync::Arc::new(call),
        }
    };
    let boss = origin(&site.whoami(&admin).await);
    let pixel = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89".to_vec();
    let image = campus.write_file(&boss, "photo.png", pixel).await.unwrap();
    let text = campus
        .write_file(&boss, "photo.txt", b"a text".to_vec())
        .await
        .unwrap();
    let stranger = uuid::Uuid::now_v7();
    let of = |id: &uuid::Uuid| json!({ "kind": "image", "file": id, "alt": "A photo" });
    let view = json!({ "body": [of(&image.id), of(&text.id), of(&stranger)] });
    let acted = site.minutes_act(Some(&lea), view).await;
    assert_eq!(acted.status, StatusCode::OK, "{}", acted.body);
    let images = acted.body["shown"]["images"].as_object().unwrap();
    assert_eq!(images.keys().collect::<Vec<_>>(), vec![&image.id.to_string()]);
    let link = images.values().next().unwrap().as_str().unwrap();
    let read = site.call(Method::GET, link, None, &[], None).await;
    assert_eq!(read.status, StatusCode::OK, "{link}");

    let markup = json!({ "body": [{ "kind": "html", "html": "<script>x()</script>" }] });
    let broken = site.minutes_act(Some(&lea), markup).await;
    assert_eq!(broken.status, StatusCode::SERVICE_UNAVAILABLE, "{}", broken.body);
    assert_eq!(broken.code(), "plugins.plugin_failed");
    site.drop().await;
}

#[tokio::test]
async fn whoever_is_signed_in_reads_the_names_of_installed_plugins_and_nothing_else_of_their_texts() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, packed(LOCAL, &Guest::default(), Some(&key)))
        .await;
    let path = format!("{PLUGINS}/names/es");
    let visitor = site.call(Method::GET, &path, None, &[], None).await;
    assert_eq!(visitor.status, StatusCode::UNAUTHORIZED);
    let names = site.call(Method::GET, &path, Some(&admin), &[], None).await;
    assert_eq!(
        names.body,
        json!({
            "texts": { "local_minutes.name": "Registro", "local_minutes.choice.mode.short": "Breve" },
            "icons": {},
        })
    );
    site.drop().await;
}
