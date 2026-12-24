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

//! Plugins installed on a running campus: who may bring them, what is taken and what is not, what changes when one is
//! granted, upgraded, disabled and removed, how a second process learns of it, and what the campus answers them.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::http::{Method, StatusCode};
use kampus_access::{Access, Acting, Actor};
use kampus_common::PageRequest;
use kampus_files::Files;
use kampus_identity::{MemoryCourier, SecretKey};
use kampus_module::{JobRun, Module, Modules, PrivacyRun};
use kampus_plugin_host::Manifest;
use kampus_plugin_host::package::{PublisherKey, generate_key, pack};
use kampus_plugin_host::platform::Origin;
use kampus_plugins::{Kind, Plugins};
use kampus_server::wiring::ports::Ports;
use kampus_server::wiring::services::{Parts, Services};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::guest::{Guest, LOCAL, WIDGET, call};
use crate::site::{Answer, Site, site};

/// Where plugins are managed.
const PLUGINS: &str = "/api/v1/plugins";

/// The plugin of these tests.
const REGISTER: &str = "/api/v1/plugins/installations/local_register";

/// A register of who attends, as its first version declares it.
const MANIFEST: &str = r#"
[plugin]
id = "org.example.register"
type = "local"
name = "register"
version = "1.0.0"
publisher = "org.example"
sdk = "^1.0"
license = "MIT"
summary = "A register."

[capabilities]
storage = "Keeps who attended."
events = "Tells when a register is closed."
jobs = "Closes the registers each night."
files = "Keeps the lists it prints."
"read:courses" = "Shows the name of the course."
"read:people" = "Shows who attended."

[[permissions]]
name = "register.view"
kind = "read"
risks = ["personal_data"]
lowest = "course"
roles = ["teacher"]

[[settings]]
name = "days"
type = "integer"
min = 1
max = 30
default = 7
levels = ["campus", "course"]

[[events]]
name = "closed"
summary = "A register was closed."
fields = ["by"]
audited = true

[[jobs]]
name = "close"
summary = "Closes the registers."
schedule = "0 3 * * *"

[[pages]]
name = "index"

[[migrations]]
name = "entries"
[[migrations.tables]]
name = "entry"
key = ["id"]
columns = [
    { name = "id", type = "uuid" },
    { name = "person", type = "account" },
    { name = "seen_by", type = "account", optional = true },
]
"#;

/// What its second version adds.
const SECOND: &str = r#"
[[migrations]]
name = "notes"
[[migrations.tables]]
name = "note"
key = ["id"]
columns = [
    { name = "id", type = "uuid" },
    { name = "text", type = "text" },
]
"#;

/// The manifest with something in another way, and more after it.
fn manifest(changes: &[(&str, &str)], more: &str) -> String {
    let text = changes
        .iter()
        .fold(MANIFEST.to_owned(), |text, (from, to)| text.replace(from, to));
    format!("{text}{more}")
}

/// A package of a manifest, whose jobs do something.
fn package(manifest: &str, run: &str, key: Option<&PublisherKey>) -> Vec<u8> {
    let guest = Guest {
        run,
        ..Guest::default()
    };
    packed(manifest, &guest, key)
}

/// A package of a manifest with what its component does.
pub(crate) fn packed(manifest: &str, guest: &Guest<'_>, key: Option<&PublisherKey>) -> Vec<u8> {
    let world = if manifest.contains(r#"type = "widget""#) {
        WIDGET
    } else {
        LOCAL
    };
    let component = guest.component(world);
    let own = Manifest::parse(manifest).unwrap().component();
    let files: BTreeMap<String, Vec<u8>> = [
        ("kampus-plugin.toml".to_owned(), manifest.as_bytes().to_vec()),
        ("component.wasm".to_owned(), component),
        (
            "strings/en.json".to_owned(),
            json!({
                format!("{own}.name"): "Register",
                format!("{own}.hello"): "Hello, {name}",
                format!("{own}.choice.mode.short"): "Short",
            })
            .to_string()
            .into_bytes(),
        ),
        (
            "strings/es.json".to_owned(),
            json!({ format!("{own}.name"): "Registro", format!("{own}.choice.mode.short"): "Breve" })
                .to_string()
                .into_bytes(),
        ),
    ]
    .into();
    pack(&files, key).unwrap()
}

/// Everything the manifest of these tests asks for.
fn asked() -> Value {
    json!([
        "events",
        "files",
        "jobs",
        "read:courses",
        "read:people",
        "storage"
    ])
}

impl Site {
    /// Sends a request about plugins.
    async fn plugins(&self, who: Option<&str>, method: Method, path: &str, body: Option<Value>) -> Answer {
        self.call(method, path, who, &[], body).await
    }

    /// Sends a package.
    async fn send_package(&self, who: &str, package: Vec<u8>) -> Answer {
        self.send_bytes(Method::POST, &format!("{PLUGINS}/packages"), who, package)
            .await
    }

    /// Trusts a new key as that of `org.example`.
    pub(crate) async fn trusted_key(&self, admin: &str) -> PublisherKey {
        let key = PublisherKey::read(&generate_key().unwrap()).unwrap();
        let body = json!({ "name": "org.example", "key": key.public() });
        let path = format!("{PLUGINS}/publishers");
        let added = self.plugins(Some(admin), Method::POST, &path, Some(body)).await;
        assert_eq!(added.status, StatusCode::CREATED, "{}", added.body);
        key
    }

    /// Sends a package and grants what it asks for.
    pub(crate) async fn installed(&self, admin: &str, package: Vec<u8>) -> Answer {
        let taken = self.send_package(admin, package).await;
        assert_eq!(taken.status, StatusCode::CREATED, "{}", taken.body);
        self.granted(admin, &taken).await
    }

    /// Grants what the version that waits asks for.
    async fn granted(&self, admin: &str, taken: &Answer) -> Answer {
        let next = &taken.body["next"];
        let capabilities: Vec<&Value> = next["asks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| &a["capability"])
            .collect();
        let path = format!(
            "{PLUGINS}/installations/{}/grant",
            taken.body["component"].as_str().unwrap()
        );
        let body = json!({ "digest": next["digest"], "capabilities": capabilities });
        self.plugins(Some(admin), Method::PUT, &path, Some(body)).await
    }

    /// One value the database answers.
    async fn count(&self, sql: String) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(self.db.pool())
            .await
            .unwrap()
    }

    /// Changes the component that is kept, as whoever writes in the database could.
    async fn change_package(&self) {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "update {}.package set component = substring(component for length(component) - 1)",
            self.db.prefix().schema_name("plugins")
        )))
        .execute(self.db.pool())
        .await
        .unwrap();
    }

    /// Whether the plugin has a table.
    async fn has_table(&self, table: &str) -> bool {
        self.count(format!(
            "select count(*) from pg_tables where schemaname = '{}' and tablename = '{table}'",
            self.db.prefix().schema_name("local_register")
        ))
        .await
            == 1
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one installation read from top to bottom")]
async fn a_plugin_is_installed_once_its_publisher_is_trusted_and_what_it_asks_for_is_granted() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = PublisherKey::read(&generate_key().unwrap()).unwrap();
    let signed = package(MANIFEST, "", Some(&key));

    let unknown = site.send_package(&admin, signed.clone()).await;
    assert_eq!(unknown.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(unknown.code(), "plugins.publisher_unknown");
    let unsigned = site.send_package(&admin, package(MANIFEST, "", None)).await;
    assert_eq!(unsigned.code(), "plugins.unsigned");

    let publishers = format!("{PLUGINS}/publishers");
    let body = json!({ "name": "org.example", "key": key.public() });
    let added = site
        .plugins(Some(&admin), Method::POST, &publishers, Some(body.clone()))
        .await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.body);
    let again = site
        .plugins(Some(&admin), Method::POST, &publishers, Some(body))
        .await;
    assert_eq!(again.status, StatusCode::CONFLICT);

    let taken = site.send_package(&admin, signed).await;
    assert_eq!(taken.status, StatusCode::CREATED, "{}", taken.body);
    assert_eq!(taken.body["state"], "waiting");
    assert_eq!(taken.body["name"], json!({ "en": "Register", "es": "Registro" }));
    let asks = taken.body["next"]["asks"].as_array().unwrap();
    assert_eq!(asks[0]["capability"], "read:people");
    assert_eq!(asks[0]["risk"], "high");
    assert_eq!(asks[0]["because"], "Shows who attended.");
    assert_eq!(taken.body["next"]["tables"], json!(["entry"]));
    assert!(!site.has_table("entry").await);

    let grant = format!("{REGISTER}/grant");
    let digest = &taken.body["next"]["digest"];
    for body in [
        json!({ "digest": digest, "capabilities": ["storage"] }),
        json!({ "digest": "00", "capabilities": asked() }),
    ] {
        let refused = site.plugins(Some(&admin), Method::PUT, &grant, Some(body)).await;
        assert_eq!(refused.status, StatusCode::CONFLICT);
        assert_eq!(refused.code(), "plugins.package_changed");
    }
    let installed = site.granted(&admin, &taken).await;
    assert_eq!(installed.status, StatusCode::OK, "{}", installed.body);
    assert_eq!(installed.body["state"], "enabled");
    assert_eq!(installed.body["next"], Value::Null);
    assert_eq!(installed.body["signed"], true);
    assert_eq!(installed.body["settings"], true);
    assert!(site.has_table("entry").await);

    let access: Access = site.context.service().unwrap();
    let actor = kampus_access::Actor::Principal(site.whoami(&admin).await.parse().unwrap());
    assert!(
        access
            .check(&actor, "local_register.register.view", site.campus)
            .await
            .unwrap()
            .allowed
    );
    let twice = site.granted(&admin, &taken).await;
    assert_eq!(twice.status, StatusCode::NOT_FOUND);
    site.drop().await;
}

impl Site {
    /// The account of a session.
    pub(crate) async fn whoami(&self, session: &str) -> String {
        let me = self
            .call(Method::GET, "/api/v1/identity/me", Some(session), &[], None)
            .await;
        me.body["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{}", me.body))
            .to_owned()
    }
}

#[tokio::test]
async fn only_whoever_manages_plugins_reaches_them() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, learner) = site.learner(&admin, "lea@example.org").await;
    let body = json!({ "digest": "00", "capabilities": [] });
    let publisher = format!("{PLUGINS}/publishers/{}", Uuid::now_v7());
    for (method, path, body) in [
        (Method::GET, format!("{PLUGINS}/installations"), None),
        (Method::GET, REGISTER.to_owned(), None),
        (Method::GET, format!("{REGISTER}/failures"), None),
        (Method::PUT, format!("{REGISTER}/grant"), Some(body)),
        (Method::DELETE, format!("{REGISTER}/waiting"), None),
        (Method::PUT, format!("{REGISTER}/enabled"), None),
        (Method::DELETE, format!("{REGISTER}/enabled"), None),
        (Method::DELETE, format!("{REGISTER}?confirm=local_register"), None),
        (Method::GET, format!("{PLUGINS}/publishers"), None),
        (
            Method::POST,
            format!("{PLUGINS}/publishers"),
            Some(json!({ "name": "org.example", "key": "AAAA" })),
        ),
        (Method::DELETE, publisher, None),
    ] {
        let refused = site
            .plugins(Some(&learner), method.clone(), &path, body.clone())
            .await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{method} {path}");
        let nobody = site.plugins(None, method.clone(), &path, body.clone()).await;
        assert!(
            matches!(nobody.status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN),
            "{method} {path}: {}",
            nobody.status
        );
        if !(path.ends_with("/installations") || method == Method::GET && path.ends_with("/publishers")) {
            let answer = site.plugins(Some(&admin), method.clone(), &path, body).await;
            let expected = if method == Method::POST {
                StatusCode::UNPROCESSABLE_ENTITY
            } else {
                StatusCode::NOT_FOUND
            };
            assert_eq!(answer.status, expected, "{method} {path}: {}", answer.body);
        }
    }
    let sent = site.send_package(&learner, b"a package".to_vec()).await;
    assert_eq!(sent.status, StatusCode::FORBIDDEN);
    let broken = site.send_package(&admin, b"a package".to_vec()).await;
    assert_eq!(broken.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(broken.code(), "plugins.package_invalid");
    site.drop().await;
}

#[tokio::test]
async fn what_brings_code_or_takes_data_away_needs_a_recent_sign_in() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let taken = site.send_package(&admin, package(MANIFEST, "", Some(&key))).await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.session set strong_auth_at = now() - interval '1 day'",
        site.db.prefix().schema_name("identity")
    )))
    .execute(site.db.pool())
    .await
    .unwrap();

    let publishers = format!("{PLUGINS}/publishers");
    let other = json!({ "name": "org.example", "key": PublisherKey::read(&generate_key().unwrap()).unwrap().public() });
    let trusting = site
        .plugins(Some(&admin), Method::POST, &publishers, Some(other))
        .await;
    let granting = site.granted(&admin, &taken).await;
    let path = format!("{REGISTER}?confirm=local_register");
    let removing = site.plugins(Some(&admin), Method::DELETE, &path, None).await;
    for refused in [trusting, granting, removing] {
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.body);
        assert_eq!(refused.code(), "access.step_up_required");
    }
    let read = site.plugins(Some(&admin), Method::GET, REGISTER, None).await;
    assert_eq!(read.body["state"], "waiting", "what it reads needs none");

    let again = site.session("admin").await;
    let installed = site.granted(&again, &taken).await;
    assert_eq!(installed.status, StatusCode::OK, "{}", installed.body);
    site.drop().await;
}

#[tokio::test]
async fn native_and_installed_plugins_are_one_list() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    let (mut found, mut after) = (Vec::new(), String::new());
    loop {
        let path = format!("{PLUGINS}/installations?limit=3{after}");
        let page = site.plugins(Some(&admin), Method::GET, &path, None).await;
        assert_eq!(page.status, StatusCode::OK, "{}", page.body);
        found.extend(page.body["items"].as_array().unwrap().clone());
        match page.body["next"].as_str() {
            Some(next) => after = format!("&after={next}"),
            None => break,
        }
    }
    let names: Vec<&str> = found.iter().map(|p| p["component"].as_str().unwrap()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(names, sorted);
    let symbol = |name: &str| &found.iter().find(|p| p["component"] == name).unwrap()["symbol"];
    for (name, icon) in [
        ("activity_folder", "folder"),
        ("widget_welcome", "home"),
        ("outline_sections", "view_agenda"),
    ] {
        assert_eq!(symbol(name), icon);
    }
    assert_eq!(
        symbol("local_register"),
        &Value::Null,
        "it brings its own drawing"
    );
    let kind = |name: &str| {
        let at = names.iter().position(|n| *n == name).unwrap();
        (&found[at]["kind"], &found[at]["type"], &found[at]["state"])
    };
    assert_eq!(
        kind("local_register"),
        (&json!("installed"), &json!("local"), &json!("enabled"))
    );
    assert_eq!(
        kind("widget_text"),
        (&json!("native"), &json!("widget"), &json!("enabled"))
    );
    let native = format!("{PLUGINS}/installations/widget_text");
    let shown = site.plugins(Some(&admin), Method::GET, &native, None).await;
    assert_eq!(shown.body["kind"], "native");
    let disabled = site
        .plugins(Some(&admin), Method::DELETE, &format!("{native}/enabled"), None)
        .await;
    assert_eq!(disabled.status, StatusCode::NOT_FOUND);
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one upgrade read from top to bottom")]
async fn a_new_version_takes_its_place_with_its_tables_and_anything_else_is_refused() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    let first = ("version = \"1.0.0\"", "version = \"1.1.0\"");

    for (changes, more, code) in [
        (vec![], "", "plugins.version_older"),
        (
            vec![("version = \"1.0.0\"", "version = \"0.9.0\"")],
            "",
            "plugins.version_older",
        ),
        (
            vec![first, ("name = \"seen_by\"", "name = \"checked_by\"")],
            "",
            "plugins.migration_changed",
        ),
        (
            vec![
                first,
                ("id = \"org.example.register\"", "id = \"org.example.other\""),
            ],
            "",
            "plugins.name_taken",
        ),
    ] {
        let refused = site
            .send_package(&admin, package(&manifest(&changes, more), "", Some(&key)))
            .await;
        assert_eq!(refused.code(), code, "{}", refused.body);
    }
    let taken = site
        .send_package(&admin, package(&manifest(&[first], SECOND), "", Some(&key)))
        .await;
    assert_eq!(taken.status, StatusCode::CREATED, "{}", taken.body);
    assert_eq!(taken.body["version"], "1.0.0");
    assert_eq!(taken.body["waiting"], "1.1.0");
    assert_eq!(taken.body["next"]["tables"], json!(["note"]));
    assert_eq!(taken.body["next"]["asks"][0]["granted"], true);

    let turned_down = site
        .plugins(Some(&admin), Method::DELETE, &format!("{REGISTER}/waiting"), None)
        .await;
    assert_eq!(turned_down.status, StatusCode::NO_CONTENT);
    let upgraded = site
        .installed(&admin, package(&manifest(&[first], SECOND), "", Some(&key)))
        .await;
    assert_eq!(upgraded.body["version"], "1.1.0", "{}", upgraded.body);
    assert_eq!(upgraded.body["tables"], json!(["entry", "note"]));
    assert!(site.has_table("note").await);

    site.drop().await;
}

#[tokio::test]
async fn a_plugin_cannot_take_the_place_of_another_publisher_nor_lose_its_signature() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    let allow = format!("/api/v1/settings/scopes/{}/plugins.allow_unsigned", site.campus);
    let allowed = site
        .call(
            Method::PUT,
            &allow,
            Some(&admin),
            &[("if-match", "\"0\"")],
            Some(json!({ "value": true })),
        )
        .await;
    assert!(allowed.status.is_success(), "{} {}", allowed.status, allowed.body);
    let newer = ("version = \"1.0.0\"", "version = \"2.0.0\"");
    let unsigned = site
        .send_package(&admin, package(&manifest(&[newer], ""), "", None))
        .await;
    assert_eq!(unsigned.code(), "plugins.publisher_changed");
    let other = [
        newer,
        ("publisher = \"org.example\"", "publisher = \"com.example\""),
    ];
    let other = site
        .send_package(&admin, package(&manifest(&other, ""), "", None))
        .await;
    assert_eq!(other.code(), "plugins.publisher_changed");

    let fresh = [
        ("id = \"org.example.register\"", "id = \"org.example.diary\""),
        ("name = \"register\"", "name = \"diary\""),
    ];
    let own = site
        .installed(&admin, package(&manifest(&fresh, ""), "", None))
        .await;
    assert_eq!(own.body["signed"], false, "{}", own.body);
    let same = site
        .installed(&admin, package(&manifest(&fresh, ""), "", None))
        .await;
    assert_eq!(same.status, StatusCode::OK, "{}", same.body);
    site.drop().await;
}

#[tokio::test]
async fn nothing_changes_when_its_tables_cannot_be_made_or_its_publisher_is_trusted_no_more() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let taken = site.send_package(&admin, package(MANIFEST, "", Some(&key))).await;
    let schema = site.db.prefix().schema("local_register");
    for (statement, code) in [
        (
            format!("create schema {schema}"),
            Some("plugins.migration_failed"),
        ),
        (format!("drop schema {schema}"), None),
    ] {
        sqlx::raw_sql(sqlx::AssertSqlSafe(statement))
            .execute(site.db.pool())
            .await
            .unwrap();
        if let Some(code) = code {
            let refused = site.granted(&admin, &taken).await;
            assert_eq!(refused.status, StatusCode::CONFLICT);
            assert_eq!(refused.code(), code, "{}", refused.body);
            let shown = site.plugins(Some(&admin), Method::GET, REGISTER, None).await;
            assert_eq!(shown.body["state"], "waiting");
        }
    }
    let publishers = format!("{PLUGINS}/publishers");
    let trusted = site.plugins(Some(&admin), Method::GET, &publishers, None).await;
    let publisher = trusted.body[0]["id"].as_str().unwrap();
    let gone = site
        .plugins(
            Some(&admin),
            Method::DELETE,
            &format!("{publishers}/{publisher}"),
            None,
        )
        .await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    let refused = site.granted(&admin, &taken).await;
    assert_eq!(refused.code(), "plugins.publisher_unknown", "{}", refused.body);
    assert!(!site.has_table("entry").await);
    site.drop().await;
}

#[tokio::test]
async fn a_name_of_the_build_is_nobody_elses() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let widget = r#"
[plugin]
id = "org.example.text"
type = "widget"
name = "text"
version = "1.0.0"
publisher = "org.example"
sdk = "^1.0"
license = "MIT"
summary = "A text."

[[widget.sizes]]
page = "customise.dashboard"
min = [2, 1]
default = [4, 2]
max = [12, 6]
resize = "both"
"#;
    let refused = site.send_package(&admin, package(widget, "", Some(&key))).await;
    assert_eq!(refused.code(), "plugins.name_taken", "{}", refused.body);
    let nowhere = widget
        .replace("name = \"text\"", "name = \"clock\"")
        .replace("page = \"customise.dashboard\"", "page = \"nowhere\"");
    let refused = site.send_package(&admin, package(&nowhere, "", Some(&key))).await;
    assert_eq!(refused.code(), "plugins.manifest_invalid", "{}", refused.body);
    assert_eq!(refused.body["fields"][0]["field"], "widget.sizes[0].page");
    site.drop().await;
}

/// A plugin a later release could bring, with the name of the one of these tests.
static OURS: Module = Module {
    name: "local_register",
    summary: "A register of the campus",
    ..Module::EMPTY
};

/// The plugins of that release.
static RELEASE: &[&Module] = &[&OURS];

#[tokio::test]
async fn a_release_with_the_name_of_an_installed_plugin_takes_its_place_and_the_list_says_so() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    let context = site.context.clone().with(Modules::new(RELEASE));
    let later: Plugins = kampus_plugins::service::register(context)
        .unwrap()
        .service()
        .unwrap();
    assert!(!later.refresh().await.unwrap(), "it runs no more");
    let declared = kampus_plugins::declared(&site.db, RELEASE).await.unwrap();
    assert!(declared.is_empty(), "nor declares anything");

    let boss = Actor::Principal(site.whoami(&admin).await.parse().unwrap());
    let listed = later
        .plugins(&boss, &PageRequest::new(None, None).unwrap())
        .await
        .unwrap();
    assert_eq!(listed.items.len(), 1);
    assert_eq!(listed.items[0].kind, Kind::Native);
    assert_eq!(listed.items[0].problem.as_deref(), Some("plugins.name_taken"));
    let detail = later.plugin(&boss, "local_register").await.unwrap();
    assert_eq!(detail.plugin.kind, Kind::Native);
    assert_eq!(detail.tables, ["entry"]);
    let refused = later.enable(&boss, "local_register").await.unwrap_err();
    assert_eq!(refused.code(), "plugins.name_taken");

    later
        .remove(&Acting::new(boss), "local_register", "local_register")
        .await
        .unwrap();
    assert!(!site.has_table("entry").await);
    let detail = later.plugin(&boss, "local_register").await.unwrap();
    assert_eq!(detail.plugin.problem, None);
    site.drop().await;
}

#[tokio::test]
async fn every_process_learns_of_a_change_without_a_restart() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let files = tempfile::tempdir().unwrap();
    let ports = Ports::for_tests(files.path().to_str().unwrap()).await.unwrap();
    let other = Services::build(Parts::new(
        site.db.clone(),
        &ports,
        "http://kampus.test".to_owned(),
        SecretKey::generate().unwrap(),
        Arc::new(MemoryCourier::default()),
    ))
    .unwrap();
    let theirs: Plugins = other.context.service().unwrap();
    assert!(!theirs.refresh().await.unwrap());
    assert!(other.modules.find("local_register").is_none());

    site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    assert!(theirs.refresh().await.unwrap());
    assert!(theirs.loaded("local_register").unwrap().runs());
    assert_eq!(other.modules.find("local_register").unwrap().jobs.len(), 1);

    let stopped = site
        .plugins(Some(&admin), Method::DELETE, &format!("{REGISTER}/enabled"), None)
        .await;
    assert_eq!(stopped.body["state"], "disabled", "{}", stopped.body);
    assert_eq!(stopped.body["reason"], "administrator");
    assert!(theirs.refresh().await.unwrap());
    let module = other.modules.find("local_register").unwrap();
    assert!(module.jobs.is_empty());
    assert_eq!(module.settings.len(), 1);

    let started = site
        .plugins(Some(&admin), Method::PUT, &format!("{REGISTER}/enabled"), None)
        .await;
    assert_eq!(started.body["state"], "enabled");
    assert_eq!(started.body["problem"], Value::Null);
    site.change_package().await;
    for method in [Method::DELETE, Method::PUT] {
        site.plugins(Some(&admin), method, &format!("{REGISTER}/enabled"), None)
            .await;
    }
    let changed = site.plugins(Some(&admin), Method::GET, REGISTER, None).await;
    assert_eq!(
        changed.body["problem"], "plugins.package_changed",
        "{}",
        changed.body
    );
    assert!(theirs.refresh().await.unwrap());
    assert!(!theirs.loaded("local_register").unwrap().runs());
    let removed = site
        .plugins(
            Some(&admin),
            Method::DELETE,
            &format!("{REGISTER}?confirm=local_register"),
            None,
        )
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.body);
    assert!(theirs.refresh().await.unwrap());
    assert!(other.modules.find("local_register").is_none());
    assert!(!theirs.refresh().await.unwrap());
    site.drop().await;
}

#[tokio::test]
async fn a_plugin_is_removed_with_its_tables_once_it_is_confirmed_and_comes_back_empty() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    let unconfirmed = site
        .plugins(
            Some(&admin),
            Method::DELETE,
            &format!("{REGISTER}?confirm=register"),
            None,
        )
        .await;
    assert_eq!(unconfirmed.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(site.has_table("entry").await);
    let path = format!("{REGISTER}?confirm=local_register");
    let removed = site.plugins(Some(&admin), Method::DELETE, &path, None).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    assert!(!site.has_table("entry").await);
    let gone = site.plugins(Some(&admin), Method::GET, REGISTER, None).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);

    let waiting = site.send_package(&admin, package(MANIFEST, "", Some(&key))).await;
    assert_eq!(waiting.body["state"], "waiting", "{}", waiting.body);
    assert_eq!(waiting.body["installed_at"], Value::Null);
    let early = site
        .plugins(Some(&admin), Method::PUT, &format!("{REGISTER}/enabled"), None)
        .await;
    assert_eq!(early.code(), "plugins.not_granted");
    let turned_down = site
        .plugins(Some(&admin), Method::DELETE, &format!("{REGISTER}/waiting"), None)
        .await;
    assert_eq!(turned_down.status, StatusCode::NO_CONTENT);
    let taken = [
        ("id = \"org.example.register\"", "id = \"org.example.thief\""),
        ("version = \"1.0.0\"", "version = \"3.0.0\""),
    ];
    let thief = site
        .send_package(&admin, package(&manifest(&taken, ""), "", Some(&key)))
        .await;
    assert_eq!(
        thief.code(),
        "plugins.name_taken",
        "the name of one removed stays its own"
    );
    let back = site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    assert_eq!(back.body["state"], "enabled", "{}", back.body);
    assert!(site.has_table("entry").await);
    site.drop().await;
}

#[tokio::test]
async fn a_plugin_that_keeps_failing_is_disabled_and_whoever_manages_plugins_is_told() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, package(MANIFEST, "unreachable", Some(&key)))
        .await;
    for _ in 0..5 {
        let module = site.modules().find("local_register").unwrap();
        let error = (module.jobs[0].run)(JobRun {
            job: Uuid::now_v7(),
            code: "local_register.close",
            payload: &json!({}),
            services: &site.context,
        })
        .await
        .unwrap_err();
        assert_eq!(error.code(), "plugins.plugin_failed");
    }
    let shown = site.plugins(Some(&admin), Method::GET, REGISTER, None).await;
    assert_eq!(shown.body["state"], "disabled", "{}", shown.body);
    assert_eq!(shown.body["reason"], "failures");
    assert_eq!(shown.body["failures"], 5);
    assert!(site.modules().find("local_register").unwrap().jobs.is_empty());
    let page = site
        .plugins(
            Some(&admin),
            Method::GET,
            &format!("{REGISTER}/failures?limit=2"),
            None,
        )
        .await;
    assert_eq!(page.body["items"].as_array().unwrap().len(), 2);
    assert_eq!(page.body["items"][0]["kind"], "broken");
    assert_eq!(page.body["items"][0]["during"], "worker.run");
    assert!(page.body["next"].is_string());

    site.deliver_events().await;
    let inbox = site
        .call(Method::GET, "/api/v1/notify/inbox", Some(&admin), &[], None)
        .await;
    assert!(
        inbox.body.to_string().contains("plugins.disabled_by_failures"),
        "{}",
        inbox.body
    );
    let mended = ("version = \"1.0.0\"", "version = \"1.0.1\"");
    let again = site
        .installed(&admin, package(&manifest(&[mended], ""), "", Some(&key)))
        .await;
    assert_eq!(again.body["state"], "enabled", "a version that mends it runs");
    site.drop().await;
}

#[tokio::test]
async fn the_accounts_of_its_tables_are_exported_and_erased_without_the_plugin() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    let (lea, _) = site.learner(&admin, "lea@example.org").await;
    let (max, _) = site.learner(&admin, "max@example.org").await;
    let table = format!("{}.\"entry\"", site.db.prefix().schema("local_register"));
    for (person, seen_by) in [(&lea, &max), (&max, &lea)] {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "insert into {table} (id, person, seen_by) values (gen_random_uuid(), '{person}', '{seen_by}')"
        )))
        .execute(site.db.pool())
        .await
        .unwrap();
    }
    site.plugins(Some(&admin), Method::DELETE, &format!("{REGISTER}/enabled"), None)
        .await;
    let handler = site.modules().find("local_register").unwrap().privacy_handlers[0];
    let run = PrivacyRun {
        category: handler.code,
        account: lea.parse().unwrap(),
        services: &site.context,
        purge: false,
    };
    let exported = (handler.export)(run).await.unwrap();
    assert_eq!(exported["entry"].as_array().unwrap().len(), 2);
    let erased = (handler.erase)(run).await.unwrap();
    assert_eq!(
        erased,
        json!({ "deleted": { "entry": 1 }, "cleared": { "entry": 1 } })
    );
    let left = site
        .count(format!(
            "select count(*) from {table} where person = '{max}' and seen_by is null"
        ))
        .await;
    assert_eq!(left, 1);
    site.drop().await;
}

#[tokio::test]
#[allow(
    clippy::too_many_lines,
    reason = "everything the campus answers, one after another"
)]
async fn the_campus_answers_a_plugin_as_whoever_it_works_for_would_be_answered() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    site.installed(&admin, package(MANIFEST, "", Some(&key))).await;
    let (_, course) = site.open_course(&admin).await;
    let (lea, _) = site.learner(&admin, "lea@example.org").await;
    let (max, _) = site.learner(&admin, "max@example.org").await;
    site.enrol(&admin, &course, &lea, "learner").await;
    let course: Uuid = course.parse().unwrap();
    let (lea, max): (Uuid, Uuid) = (lea.parse().unwrap(), max.parse().unwrap());
    let boss: Uuid = site.whoami(&admin).await.parse().unwrap();

    let plugins: Plugins = site.context.service().unwrap();
    let campus = plugins.platform();
    let manifest = Arc::new(Manifest::parse(MANIFEST).unwrap());
    let origin = |account: Option<Uuid>, scope: Option<Uuid>| {
        let mut call = call();
        call.account = account;
        call.campus = Some(site.campus.as_uuid());
        call.scope = scope;
        Origin {
            schema: Arc::new(manifest.schema()),
            manifest: manifest.clone(),
            component: "local_register".into(),
            call: Arc::new(call),
        }
    };
    let as_lea = origin(Some(lea), None);
    let found = campus.course(&as_lea, course).await.unwrap();
    assert_eq!(found.title, "Physics I");
    let inside = |who| origin(Some(who), Some(found.scope));
    assert_eq!(campus.courses(&as_lea, None).await.unwrap(), vec![found.clone()]);
    assert_eq!(campus.courses(&as_lea, Some(course)).await.unwrap(), vec![]);
    assert_eq!(
        campus.courses(&origin(Some(max), None), None).await.unwrap(),
        vec![]
    );
    assert_eq!(campus.course_of(&as_lea, found.scope).await.unwrap().id, course);
    assert!(campus.course(&as_lea, Uuid::now_v7()).await.is_err());

    let view = "local_register.register.view";
    assert!(!campus.holds(&as_lea, view, found.scope).await.unwrap());
    assert!(campus.holds(&inside(boss), view, found.scope).await.unwrap());
    let nobody = Origin {
        call: Arc::new(call()),
        ..as_lea.clone()
    };
    assert!(!campus.holds(&nobody, view, found.scope).await.unwrap());
    assert!(campus.course(&nobody, course).await.is_err());
    assert_eq!(campus.names(&nobody, &[lea]).await.unwrap(), vec![]);

    let named = |people: Vec<kampus_plugin_host::platform::Person>| -> Vec<Uuid> {
        people.into_iter().map(|p| p.account).collect()
    };
    assert_eq!(
        named(campus.names(&as_lea, &[lea, max]).await.unwrap()),
        vec![lea]
    );
    assert_eq!(
        named(campus.names(&inside(lea), &[lea, max]).await.unwrap()),
        vec![lea]
    );
    assert_eq!(
        named(
            campus
                .names(&origin(Some(boss), None), &[max, lea])
                .await
                .unwrap()
        ),
        vec![max, lea]
    );
    assert!(campus.people(&as_lea, course, None).await.is_err());
    let people = campus.people(&inside(boss), course, None).await.unwrap();
    assert!(named(people).contains(&lea));

    assert_eq!(campus.setting(&as_lea, "days").await.unwrap(), json!(7));
    let values = BTreeMap::from([("name".to_owned(), "Lea".to_owned())]);
    assert_eq!(campus.text(&as_lea, "hello", &values).await, "Hello, Lea");
    assert_eq!(campus.text(&as_lea, "name", &values).await, "Registro");

    let file = campus
        .write_file(&inside(lea), "list.html", b"<html>".to_vec())
        .await
        .unwrap();
    assert_eq!(file.media_type, "application/octet-stream");
    assert_eq!(
        campus.files(&inside(boss), None).await.unwrap(),
        vec![file.clone()]
    );
    assert_eq!(campus.files(&as_lea, None).await.unwrap(), vec![]);
    assert!(campus.read_file(&as_lea, file.id, 100).await.is_err());
    let read = campus.read_file(&inside(boss), file.id, 100).await.unwrap();
    assert_eq!(read, b"<html>");
    assert!(campus.read_file(&inside(boss), file.id, 3).await.is_err());
    campus.remove_file(&inside(lea), file.id).await.unwrap();
    assert_eq!(campus.files(&inside(boss), None).await.unwrap(), vec![]);

    campus
        .write_file(&inside(boss), "lost.txt", b"nobody owns it".to_vec())
        .await
        .unwrap();
    let prefix = site.db.prefix();
    let (links, kept) = (prefix.schema_name("plugins"), prefix.schema_name("files"));
    for lost in [
        format!("delete from {links}.file"),
        format!("update {kept}.file set created_at = now() - interval '2 days'"),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(lost))
            .execute(site.db.pool())
            .await
            .unwrap();
    }
    let ownerless = format!("select count(*) from {kept}.file where area_code = 'plugins.files'");
    assert_eq!(site.count(ownerless.clone()).await, 1);
    site.context.service::<Files>().unwrap().purge().await.unwrap();
    assert_eq!(
        site.count(ownerless).await,
        0,
        "a file no plugin was given goes with the daily cleaning"
    );
    site.drop().await;
}
