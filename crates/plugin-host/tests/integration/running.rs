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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a plugin that behaves gets from the campus, and what it answers.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use kampus_plugin_host::engine::{CallError, Happened, Options, Page, Place, Tone, is_path_of_campus};
use kampus_plugin_host::harness::Harness;
use kampus_plugin_host::outbound::Answer;
use kampus_plugin_host::{Host, storage::Cell};
use kampus_view::View;
use serde_json::json;
use uuid::Uuid;

use crate::guest::{Guest, LOCAL, WIDGET, call};
use crate::prepared::{loaded, local_manifest, widget_manifest};

/// Leaves an answer with a message and a page to go to, and no view.
fn message(tone: u8, text: (u32, u32), go_to: (u32, u32)) -> String {
    format!(
        "(i32.store8 (i32.const 1024) (i32.const 0)) (i32.store8 (i32.const 1028) (i32.const 0))
         (i32.store8 (i32.const 1040) (i32.const 1)) (i32.store8 (i32.const 1044) (i32.const {tone}))
         (i32.store (i32.const 1048) (i32.const {})) (i32.store (i32.const 1052) (i32.const {}))
         (i32.store8 (i32.const 1056) (i32.const 1)) (i32.store (i32.const 1060) (i32.const {}))
         (i32.store (i32.const 1064) (i32.const {})) (i32.const 1024)",
        text.0, text.1, go_to.0, go_to.1
    )
}

/// Where the widget of the tests is.
fn place() -> Place {
    Place {
        page_kind: "customise.dashboard".to_owned(),
        width: 4,
        height: 2,
        settings: json!({ "title": "Three" }),
    }
}

#[tokio::test]
async fn a_widget_gets_its_settings_and_answers_a_view() {
    let render = "(i32.store8 (i32.const 1024) (i32.const 0)) (i32.store (i32.const 1028) (local.get 4))
                  (i32.store (i32.const 1032) (local.get 5)) (i32.const 1024)";
    let guest = Guest {
        render,
        ..Guest::default()
    };
    let (_, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), Options::default()).await;
    assert_eq!(plugin.component(), "widget_sample");
    assert_eq!(
        plugin.render_widget(call(), &place()).await.unwrap(),
        View::new().title("Three")
    );
    let page = Page {
        name: "index".to_owned(),
        path: String::new(),
        query: Vec::new(),
    };
    let no_pages = plugin.render_page(call(), &page).await;
    assert!(matches!(no_pages, Err(CallError::Failed(_))));
}

#[tokio::test]
async fn a_text_comes_in_the_words_of_the_plugin_with_its_values() {
    let imports = r#"(import "kampus:plugin/strings@1.0.0" "text"
        (func $text (param i32 i32 i32 i32 i32)))"#;
    let data = r#"(data (i32.const 16) "greeting")"#;
    let render = "(call $text (i32.const 16) (i32.const 8) (i32.const 0) (i32.const 0) (i32.const 1028))
                  (i32.store8 (i32.const 1024) (i32.const 0)) (i32.const 1024)";
    let guest = Guest {
        imports,
        data,
        render,
        ..Guest::default()
    };
    let (harness, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), Options::default()).await;
    harness.campus().strings = BTreeMap::from([("greeting".to_owned(), "{\"title\":\"Hola\"}".to_owned())]);
    assert_eq!(
        plugin.render_widget(call(), &place()).await.unwrap(),
        View::new().title("Hola")
    );
}

#[tokio::test]
async fn an_action_answers_a_message_and_a_page_of_the_campus() {
    let data = r#"(data (i32.const 16) "Saved") (data (i32.const 32) "/courses") (data (i32.const 48) "//example.org")"#;
    let good = message(1, (16, 5), (32, 8));
    let guest = Guest {
        data,
        act: &good,
        ..Guest::default()
    };
    let (_, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), Options::default()).await;
    let answer = plugin
        .act_widget(call(), &place(), "save", &json!({}))
        .await
        .unwrap();
    assert_eq!(answer.view, None);
    assert_eq!(answer.toast, Some((Tone::Success, "Saved".to_owned())));
    assert_eq!(answer.go_to.as_deref(), Some("/courses"));

    for wrong in [
        message(1, (16, 5), (48, 13)),
        message(1, (16, 0), (32, 8)),
        message(9, (16, 5), (32, 8)),
    ] {
        let guest = Guest {
            data,
            act: &wrong,
            ..Guest::default()
        };
        let (_, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), Options::default()).await;
        let answer = plugin.act_widget(call(), &place(), "save", &json!({})).await;
        assert!(matches!(answer, Err(CallError::Failed(_))), "{answer:?}");
    }
}

#[test]
fn only_a_path_of_the_campus_is_a_page_to_go_to() {
    for path in ["/", "/courses?view=all", "/local/register/index#top"] {
        assert!(is_path_of_campus(path), "{path}");
    }
    for path in [
        "",
        "courses",
        "//example.org",
        "/\\example.org",
        "https://example.org",
        "javascript:x()",
        "/a b",
        "/\n/x",
    ] {
        assert!(!is_path_of_campus(path), "{path}");
    }
}

#[tokio::test]
async fn a_request_reaches_the_host_declared() {
    let imports = r#"(import "kampus:plugin/http@1.0.0" "send"
        (func $send (param i32 i32 i32 i32 i32 i32 i32 i32 i32)))"#;
    let url = "https://api.example.org/today";
    let data = format!(r#"(data (i32.const 16) "GET") (data (i32.const 32) "{url}")"#);
    let render = format!(
        "(call $send (i32.const 16) (i32.const 3) (i32.const 32) (i32.const {}) (i32.const 0) (i32.const 0)
           (i32.const 0) (i32.const 0) (i32.const 2048))
         (if (i32.load8_u (i32.const 2048)) (then unreachable))
         (i32.store8 (i32.const 1024) (i32.const 0))
         (i32.store (i32.const 1028) (i32.load (i32.const 2064)))
         (i32.store (i32.const 1032) (i32.load (i32.const 2068))) (i32.const 1024)",
        url.len()
    );
    let guest = Guest {
        imports,
        data: &data,
        render: &render,
        ..Guest::default()
    };
    let manifest = local_manifest(r#"capabilities."http:api.example.org" = "Asks for the forecast.""#);
    let (harness, plugin) = loaded(manifest, guest.component(LOCAL), Options::default()).await;
    let answer = Answer {
        status: 200,
        headers: Vec::new(),
        body: b"{\"title\":\"Sun\"}".to_vec(),
    };
    harness.campus().internet = BTreeMap::from([(url.to_owned(), answer)]);
    let page = Page {
        name: "index".to_owned(),
        path: String::new(),
        query: Vec::new(),
    };
    assert_eq!(
        plugin.render_page(call(), &page).await.unwrap(),
        View::new().title("Sun")
    );
}

/// Local plugin that inserts a row, and tells an event and leaves a job with it.
const KEEPS: &str = r#"
    capabilities.storage = "Keeps notes."
    capabilities.events = "Tells of each note."
    capabilities.jobs = "Sends a summary."

    [[events]]
    name = "note_written"
    summary = "A note was written."
    fields = ["note"]

    [[jobs]]
    name = "summary"
    summary = "Sends the summary."

    [[migrations]]
    name = "notes"
    [[migrations.tables]]
    name = "note"
    columns = [{ name = "id", type = "uuid" }, { name = "text", type = "text" }]
    key = ["id"]
"#;

#[tokio::test]
async fn a_job_changes_tables_with_the_event_and_the_job_that_follow() {
    let imports = r#"(import "kampus:plugin/storage@1.0.0" "apply" (func $apply (param i32 i32 i32)))"#;
    let id = Uuid::now_v7().to_string();
    let data = format!(
        r#"(data (i32.const 16) "note") (data (i32.const 32) "id") (data (i32.const 48) "text")
           (data (i32.const 64) "{id}") (data (i32.const 112) "note_written") (data (i32.const 128) "{{}}")
           (data (i32.const 144) "summary")"#
    );
    let text = |at: u32, value: (u32, u32)| {
        format!(
            "(i32.store (i32.const {at}) (i32.const {})) (i32.store (i32.const {}) (i32.const {}))",
            value.0,
            at + 4,
            value.1
        )
    };
    let cells = [
        text(4096, (32, 2)),
        "(i32.store8 (i32.const 4104) (i32.const 1))".to_owned(),
        text(4112, (64, 36)),
        text(4120, (48, 4)),
        "(i32.store8 (i32.const 4128) (i32.const 1))".to_owned(),
        text(4136, (16, 4)),
    ]
    .concat();
    let changes = [
        "(i32.store8 (i32.const 8192) (i32.const 0))".to_owned(),
        text(8196, (16, 4)),
        text(8204, (4096, 2)),
        "(i32.store8 (i32.const 8224) (i32.const 4))".to_owned(),
        text(8228, (112, 12)),
        text(8248, (128, 2)),
        "(i32.store8 (i32.const 8256) (i32.const 5))".to_owned(),
        text(8260, (144, 7)),
        text(8268, (128, 2)),
    ]
    .concat();
    let run = format!(
        "{cells} {changes} (call $apply (i32.const 8192) (i32.const 3) (i32.const 2048)) (i32.const 2048)"
    );
    let guest = Guest {
        imports,
        data: &data,
        run: &run,
        ..Guest::default()
    };
    let (harness, plugin) = loaded(local_manifest(KEEPS), guest.component(LOCAL), Options::default()).await;
    plugin.run(call(), "summary", &json!({})).await.unwrap();
    {
        let campus = harness.campus();
        assert_eq!(campus.published[0].name, "note_written");
        assert_eq!(campus.enqueued[0].name, "summary");
        let schema = plugin.manifest().schema();
        assert_eq!(campus.tables.count(&schema.tables["note"], &[]), 1);
    }
    let again = plugin.run(call(), "summary", &json!({})).await;
    assert!(matches!(again, Err(CallError::Refused(e)) if e.code() == "db.unique_violation"));
    assert_eq!(
        harness.campus().published.len(),
        1,
        "nothing is told of what was not kept"
    );
    assert_eq!(
        Cell::Integer(1).to_wit(),
        kampus_plugin_host::wit::storage::Value::Integer(1)
    );
}

#[tokio::test]
async fn an_event_with_nothing_left_to_do_is_done_and_a_version_change_is_told() {
    let guest = Guest::default();
    let (_, plugin) = loaded(local_manifest(""), guest.component(LOCAL), Options::default()).await;
    let event = Happened {
        id: Uuid::now_v7(),
        code: "courses.course_created".to_owned(),
        actor: None,
        object: Some(Uuid::now_v7()),
        payload: json!({}),
        at: time::OffsetDateTime::now_utc(),
    };
    plugin.handle(call(), &event).await.unwrap();
    plugin.installed(call()).await.unwrap();
    plugin.upgraded(call(), "0.9.0").await.unwrap();
}

#[tokio::test]
async fn a_type_this_campus_does_not_run_says_so() {
    let text = toml(&["type = \"theme\"", "sdk = \"^1.0\""]);
    let error = kampus_plugin_host::Manifest::parse(&text).unwrap_err();
    assert_eq!(error.fields()[0].field, "plugin.type");
    assert_eq!(error.fields()[0].rule, "supported");
    let later = kampus_plugin_host::Manifest::parse(&toml(&["type = \"local\"", "sdk = \"^2.0\""])).unwrap();
    let host = Host::new(Arc::new(Harness::default()), Options::default()).unwrap();
    let error = host
        .load(later, Guest::default().component(LOCAL), BTreeSet::new())
        .await
        .unwrap_err();
    assert_eq!(error.code(), "plugins.sdk_unsupported");
}

/// A manifest with some lines of its first part.
fn toml(lines: &[&str]) -> String {
    format!(
        "[plugin]\nid = \"org.example.sample\"\nname = \"sample\"\nversion = \"1.0.0\"\npublisher = \"org.example\"
         license = \"MIT\"\nsummary = \"A sample.\"\n{}",
        lines.join("\n")
    )
}
