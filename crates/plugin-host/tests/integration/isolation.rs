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

//! What a plugin that misbehaves, by mistake or on purpose, gets: the end of its call, and nothing of the campus.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use kampus_common::{Error, ErrorKind};
use kampus_plugin_host::engine::{CallError, FailureKind, Options, Page, Place};
use kampus_plugin_host::harness::Harness;
use kampus_plugin_host::{Capability, Host, Limits, Manifest, Plugin};
use kampus_view::View;
use serde_json::json;

use crate::guest::{Guest, LOCAL, WIDGET, call};
use crate::prepared::{answers, loaded, local_manifest, widget_manifest};

/// Limits a test reaches soon.
const SHORT: Options = Options {
    at_once: 4,
    of_one: 4,
    page: Limits {
        fuel: 50_000_000,
        time: Duration::from_millis(600),
        calls: 20,
        ..Limits::PAGE
    },
    background: Limits {
        time: Duration::from_millis(600),
        calls: 20,
        ..Limits::BACKGROUND
    },
};

/// Where the widget of the tests is.
fn place() -> Place {
    Place {
        page_kind: "customise.dashboard".to_owned(),
        width: 4,
        height: 2,
        settings: json!({}),
    }
}

/// The page of the tests.
fn page() -> Page {
    Page {
        name: "index".to_owned(),
        path: String::new(),
        query: Vec::new(),
    }
}

/// Why a widget that renders so fails.
async fn failure_of(guest: &Guest<'_>, options: Options) -> FailureKind {
    let (_, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), options).await;
    match plugin.render_widget(call(), &place()).await {
        Err(CallError::Failed(failure)) => {
            assert_eq!(failure.during, "widget.render");
            failure.kind
        }
        other => panic!("a failure is expected, and not {other:?}"),
    }
}

/// What the campus answers a plugin, as the plugin passes it on.
async fn refusal_of(plugin: &Plugin) -> Error {
    match plugin.render_page(call(), &page()).await {
        Err(CallError::Refused(error)) => error,
        other => panic!("a refusal is expected, and not {other:?}"),
    }
}

/// The error of a component that is not loaded.
async fn not_loaded(manifest: Manifest, component: Vec<u8>, granted: BTreeSet<Capability>) -> Error {
    let host = Host::new(Arc::new(Harness::default()), Options::default()).unwrap();
    host.load(manifest, component, granted)
        .await
        .expect_err("it is not loaded")
}

#[tokio::test]
async fn an_endless_loop_ends_when_it_computed_enough() {
    let guest = Guest {
        render: "(loop $again (br $again)) unreachable",
        ..Guest::default()
    };
    assert_eq!(failure_of(&guest, SHORT).await, FailureKind::Computation);
}

#[tokio::test(flavor = "current_thread")]
async fn an_endless_loop_gives_way_to_others_and_ends_in_time() {
    let guest = Guest {
        run: "(loop $again (br $again)) unreachable",
        ..Guest::default()
    };
    let mut options = SHORT;
    options.background.fuel = u64::MAX;
    let (_, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), options).await;
    let started = Instant::now();
    let mut ticks = 0;
    let payload = json!({});
    let run = plugin.run(call(), "any", &payload);
    tokio::pin!(run);
    let ended = loop {
        tokio::select! {
            ended = &mut run => break ended,
            () = tokio::time::sleep(Duration::from_millis(20)) => ticks += 1,
        }
    };
    assert!(matches!(ended, Err(CallError::Failed(f)) if f.kind == FailureKind::Time));
    assert!(
        ticks > 5,
        "the only thread did other work {ticks} times meanwhile"
    );
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn copying_memory_for_ever_ends_in_time() {
    let copy = "(memory.copy (i32.const 0) (i32.const 32768) (i32.const 32768))";
    let run = format!("(loop $again {copy} {copy} {copy} {copy} (br $again)) unreachable");
    let guest = Guest {
        run: &run,
        ..Guest::default()
    };
    let (_, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), SHORT).await;
    let started = Instant::now();
    let ended = plugin.run(call(), "any", &json!({})).await;
    assert!(matches!(ended, Err(CallError::Failed(_))));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn a_plugin_that_takes_all_the_memory_gets_no_more_than_its_own() {
    let guest = Guest {
        render: "(loop $again (br_if $again (i32.ne (memory.grow (i32.const 16)) (i32.const -1)))) unreachable",
        ..Guest::default()
    };
    assert_eq!(failure_of(&guest, SHORT).await, FailureKind::Memory);
}

#[tokio::test]
async fn a_plugin_that_never_stops_calling_itself_breaks_alone() {
    let guest = Guest {
        data: "(func $deeper (param i32) (result i32) (i32.add (call $deeper (local.get 0)) (i32.const 1)))",
        render: "(call $deeper (i32.const 1))",
        ..Guest::default()
    };
    assert_eq!(failure_of(&guest, SHORT).await, FailureKind::Broken);
}

#[tokio::test]
async fn a_plugin_that_breaks_works_again_on_the_next_call() {
    let render = format!(
        "(if (i32.eq (local.get 2) (i32.const 1)) (then unreachable)) {}",
        answers(16, 2)
    );
    let guest = Guest {
        data: r#"(data (i32.const 16) "{}")"#,
        render: &render,
        ..Guest::default()
    };
    let (_, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), SHORT).await;
    let narrow = Place { width: 1, ..place() };
    for _ in 0..20 {
        let broken = plugin.render_widget(call(), &narrow).await;
        assert!(matches!(broken, Err(CallError::Failed(f)) if f.kind == FailureKind::Broken));
        assert_eq!(plugin.render_widget(call(), &place()).await.unwrap(), View::new());
    }
}

#[tokio::test]
async fn nothing_a_call_leaves_is_there_in_the_next_one() {
    let render = format!(
        "(global.set $times (i32.add (global.get $times) (i32.const 1)))
         (i32.store8 (i32.const 26) (i32.add (i32.load8_u (i32.const 26)) (global.get $times)))
         {}",
        answers(16, 13)
    );
    let guest = Guest {
        data: r#"(global $times (mut i32) (i32.const 0)) (data (i32.const 16) "{\"title\":\"0\"}")"#,
        render: &render,
        ..Guest::default()
    };
    let (_, plugin) = loaded(widget_manifest(""), guest.component(WIDGET), SHORT).await;
    for _ in 0..10 {
        assert_eq!(
            plugin.render_widget(call(), &place()).await.unwrap(),
            View::new().title("1")
        );
    }
}

#[tokio::test]
async fn an_answer_that_is_huge_false_or_outside_its_memory_is_a_failure() {
    let grown = format!(
        "(drop (memory.grow (i32.const 200))) {}",
        answers(65536, 1_000_000)
    );
    let past_all = format!(
        "(drop (memory.grow (i32.const 200))) {}",
        answers(65536, 12_000_000)
    );
    let outside = answers(4_000_000_000, 100);
    let not_json = answers(16, 4);
    for (render, kinds) in [
        (&grown, vec![FailureKind::Answer]),
        (&past_all, vec![FailureKind::Broken, FailureKind::Answer]),
        (&outside, vec![FailureKind::Broken]),
        (&not_json, vec![FailureKind::Answer]),
    ] {
        let guest = Guest {
            data: r#"(data (i32.const 16) "{{{{")"#,
            render,
            ..Guest::default()
        };
        let found = failure_of(
            &guest,
            Options {
                page: Limits::PAGE,
                ..SHORT
            },
        )
        .await;
        assert!(kinds.contains(&found), "{found:?} for {render}");
    }
}

#[tokio::test]
async fn a_plugin_that_never_stops_asking_is_ended() {
    let guest = Guest {
        imports: r#"(import "kampus:plugin/context@1.0.0" "new-id" (func $new (param i32)))"#,
        render: "(loop $again (call $new (i32.const 2048)) (br $again)) unreachable",
        ..Guest::default()
    };
    assert_eq!(failure_of(&guest, SHORT).await, FailureKind::Calls);
}

/// The import of a request to the internet.
const SEND: &str =
    r#"(import "kampus:plugin/http@1.0.0" "send" (func $send (param i32 i32 i32 i32 i32 i32 i32 i32 i32)))"#;

#[tokio::test]
async fn a_component_that_uses_what_it_was_not_granted_is_not_loaded() {
    let render = format!(
        "(call $send (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0)
           (i32.const 0) (i32.const 1024)) {}",
        answers(0, 0)
    );
    let guest = Guest {
        imports: SEND,
        render: &render,
        ..Guest::default()
    };
    let error = not_loaded(widget_manifest(""), guest.component(WIDGET), BTreeSet::new()).await;
    assert_eq!(error.code(), "plugins.capability_missing");
    assert_eq!(error.fields()[0].field, "capabilities.http");
}

/// A local plugin that asks the internet for an address, and answers what the campus answers.
fn asks_for(url: &str) -> Vec<u8> {
    let data = format!(r#"(data (i32.const 16) "GET") (data (i32.const 32) "{url}")"#);
    let render = format!(
        "(call $send (i32.const 16) (i32.const 3) (i32.const 32) (i32.const {}) (i32.const 0) (i32.const 0)
           (i32.const 0) (i32.const 0) (i32.const 2048)) (i32.const 2048)",
        url.len()
    );
    Guest {
        imports: SEND,
        data: &data,
        render: &render,
        ..Guest::default()
    }
    .component(LOCAL)
}

#[tokio::test]
async fn only_the_hosts_declared_are_reached_and_never_by_address() {
    let reason = r#"capabilities."http:api.example.org" = "Asks for the forecast.""#;
    for (url, code) in [
        ("https://other.example.org/", "http.host_refused"),
        ("https://api.example.org.other.example/", "http.host_refused"),
        ("https://127.0.0.1/", "http.invalid"),
        ("https://[::1]/", "http.invalid"),
        ("https://2130706433/", "http.invalid"),
        ("https://169.254.169.254/latest", "http.invalid"),
        ("http://api.example.org/", "http.invalid"),
        ("https://api.example.org:8443/", "http.invalid"),
        ("https://user:word@api.example.org/", "http.invalid"),
        ("file:///etc/passwd", "http.invalid"),
    ] {
        let (_, plugin) = loaded(local_manifest(reason), asks_for(url), SHORT).await;
        assert_eq!(refusal_of(&plugin).await.code(), code, "{url}");
    }
}

/// A local plugin that reads a table, and answers what the campus answers.
fn reads(table: &str) -> Vec<u8> {
    let imports = r#"(import "kampus:plugin/storage@1.0.0" "select"
        (func $select (param i32 i32 i32 i32 i32 i32 i32 i32 i32 i32 i32)))"#;
    let data = format!(r#"(data (i32.const 16) "{}")"#, table.replace('"', "\\\""));
    let render = format!(
        "(call $select (i32.const 16) (i32.const {}) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0)
           (i32.const 0) (i32.const 0) (i32.const 10) (i32.const 0) (i32.const 2048)) (i32.const 2048)",
        table.len()
    );
    Guest {
        imports,
        data: &data,
        render: &render,
        ..Guest::default()
    }
    .component(LOCAL)
}

#[tokio::test]
async fn what_only_shows_something_changes_nothing() {
    let reasons = r#"
        capabilities.storage = "Keeps notes."
        capabilities.events = "Tells of each note."
        capabilities.jobs = "Sends a summary."
        capabilities.files = "Keeps its lists."
        capabilities."http:api.example.org" = "Asks for the forecast."

        [[jobs]]
        name = "summary"
        summary = "Sends the summary."

        [[events]]
        name = "written"
        summary = "A note was written.""#;
    let nothing = "(i32.const 0) ";
    for (interface, function, taken, given) in [
        ("storage", "apply", 3, nothing.repeat(2)),
        (
            "events",
            "publish",
            8,
            format!("(i32.const 16) (i32.const 7) {}", nothing.repeat(5)),
        ),
        (
            "jobs",
            "enqueue",
            6,
            format!("(i32.const 24) (i32.const 7) {}", nothing.repeat(3)),
        ),
        (
            "files",
            "write",
            5,
            format!("(i32.const 24) (i32.const 7) {}", nothing.repeat(2)),
        ),
        ("files", "remove", 3, "(i32.const 32) (i32.const 36) ".to_owned()),
        (
            "http",
            "send",
            9,
            format!(
                "(i32.const 72) (i32.const 4) (i32.const 80) (i32.const 24) {}",
                nothing.repeat(4)
            ),
        ),
    ] {
        let imports = format!(
            r#"(import "kampus:plugin/{interface}@1.0.0" "{function}" (func $changes (param {})))"#,
            "i32 ".repeat(taken)
        );
        let aligned_answer = if function == "write" { 2052 } else { 2048 };
        let render = format!(
            "(call $changes {given} (i32.const 2048)) (i32.store8 (i32.const {aligned_answer}) (i32.load8_u (i32.const 2048)))
             (i32.const {aligned_answer})"
        );
        let guest = Guest {
            imports: &imports,
            data: r#"(data (i32.const 16) "written") (data (i32.const 24) "summary")
                (data (i32.const 32) "01900000-0000-7000-8000-000000000001") (data (i32.const 72) "POST")
                (data (i32.const 80) "https://api.example.org/")"#,
            render: &render,
            ..Guest::default()
        };
        let (harness, plugin) = loaded(local_manifest(reasons), guest.component(LOCAL), SHORT).await;
        let error = refusal_of(&plugin).await;
        assert_eq!(
            (error.kind(), error.code()),
            (ErrorKind::PermissionDenied, "plugins.showing_changes_nothing"),
            "{interface}.{function}"
        );
        let campus = harness.campus();
        assert!(campus.published.is_empty() && campus.enqueued.is_empty());
    }
}

#[tokio::test]
async fn only_its_own_tables_exist_for_a_plugin() {
    let reason = r#"capabilities.storage = "Keeps notes.""#;
    for table in [
        "account",
        "identity.account",
        "kmp_identity.account",
        r#"note"; select * from "kmp_identity"."account"#,
        "",
    ] {
        let (_, plugin) = loaded(local_manifest(reason), reads(table), SHORT).await;
        let error = refusal_of(&plugin).await;
        assert_eq!(
            (error.kind(), error.code()),
            (ErrorKind::NotFound, "storage.table_unknown"),
            "{table}"
        );
    }
}

#[tokio::test]
async fn a_component_that_is_damaged_or_is_something_else_is_not_loaded() {
    let guest = Guest {
        render: "unreachable",
        ..Guest::default()
    };
    let whole = guest.component(WIDGET);
    let mut changed = whole.clone();
    let middle = changed.len() / 2;
    changed[middle..middle + 40].fill(0xff);
    let other_world = Guest::default().component(LOCAL);
    let module = wat::parse_str("(module)").unwrap();
    let asks_more =
        wat::parse_str(r#"(component (import "wasi:cli/environment@0.2.0" (instance)))"#).unwrap();
    let a_later_contract =
        wat::parse_str(r#"(component (import "kampus:plugin/log@2.0.0" (instance)))"#).unwrap();
    let a_function = wat::parse_str(r#"(component (import "kampus" (func)))"#).unwrap();
    let too_large = [&whole[..8], &vec![0; 11 * 1024 * 1024]].concat();
    for (what, component) in [
        ("nothing", Vec::new()),
        ("a text", b"not a component at all".to_vec()),
        ("a plain module", module),
        ("half of it", whole[..whole.len() / 2].to_vec()),
        ("a damaged one", changed),
        ("one of another type", other_world),
        ("one that asks for the system", asks_more),
        ("one that asks for a later contract", a_later_contract),
        ("one that asks for a function", a_function),
        ("one that is too large", too_large),
    ] {
        let error = not_loaded(widget_manifest(""), component, BTreeSet::new()).await;
        assert_eq!(error.code(), "plugins.component_invalid", "{what}");
    }
}

#[tokio::test]
async fn a_component_that_takes_more_of_the_pool_than_one_may_is_not_loaded() {
    let inner = "(core module (memory 1)) (core instance (instantiate 0))";
    let twenty = format!("{inner} {}", "(core instance (instantiate 0))".repeat(19));
    let component = wat::parse_str(format!("(component {twenty})")).unwrap();
    let error = not_loaded(widget_manifest(""), component, BTreeSet::new()).await;
    assert_eq!(error.code(), "plugins.component_invalid");
    let vast = wat::parse_str("(component (core module $m (memory 5000)) (core instance (instantiate $m)))")
        .unwrap();
    let error = not_loaded(widget_manifest(""), vast, BTreeSet::new()).await;
    assert_eq!(error.code(), "plugins.component_invalid");
}

#[tokio::test]
async fn a_crowd_waits_its_turn_and_one_plugin_does_not_take_every_turn() {
    let guest = Guest {
        run: "(loop $again (br $again)) unreachable",
        ..Guest::default()
    };
    let mut options = SHORT;
    options.at_once = 3;
    options.of_one = 2;
    options.background.fuel = u64::MAX;
    options.background.time = Duration::from_secs(4);
    let harness = Arc::new(Harness::default());
    let host = Host::new(harness, options).unwrap();
    let component = guest.component(WIDGET);
    let greedy = host
        .load(widget_manifest(""), component.clone(), BTreeSet::new())
        .await
        .unwrap();
    let render = answers(16, 2);
    let quick = Guest {
        data: r#"(data (i32.const 16) "{}")"#,
        render: &render,
        ..Guest::default()
    };
    let other = host
        .load(widget_manifest(""), quick.component(WIDGET), BTreeSet::new())
        .await
        .unwrap();
    let payload = json!({});
    let ((), first, second, third, answered) = tokio::join!(
        async {},
        greedy.run(call(), "any", &payload),
        greedy.run(call(), "any", &payload),
        greedy.run(call(), "any", &payload),
        async {
            tokio::time::sleep(Duration::from_millis(200)).await;
            other.render_widget(call(), &place()).await
        },
    );
    let ends = [first, second, third];
    let busy = ends
        .iter()
        .filter(|e| matches!(e, Err(CallError::Refused(e)) if e.code() == "plugins.busy"));
    assert_eq!(busy.count(), 1, "{ends:?}");
    assert_eq!(answered.unwrap(), View::new());
}
