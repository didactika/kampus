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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A site of its own for each test: a fresh installation under its own prefix, with the services and the routes of the
//! server, and an administrator signed in. Everything is done through the routes, as the client does.

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use kampus_access::{Access, Actor, ScopeId, ScopeKind};
use kampus_activities::{Activities, ModuleFields};
use kampus_courses::{Place, Visibility};
use kampus_db::{Database, Prefix, Upgrader};
use kampus_events::{Dispatcher, Events};
use kampus_identity::{Identity, MemoryCourier, Notice, PasswordCost, SecretKey};
use kampus_module::{Module, ServiceContext};
use kampus_server::config::Tenancy;
use kampus_server::http::campus::Campuses;
use kampus_server::http::{Api, AppState, router};
use kampus_server::wiring::modules::{SCHEMAS, declare, sync_declarations};
use kampus_server::wiring::ports::Ports;
use kampus_server::wiring::registry::MODULES;
use kampus_server::wiring::services::{Parts, Services};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

/// The password of the people of these tests.
const PASSWORD: &str = "a-long-sentence-nobody-guesses";

/// A site with its administrator.
pub(crate) struct Site {
    /// Its routes.
    router: Router,
    /// Its database.
    pub(crate) db: Database,
    /// Its services.
    pub(crate) context: ServiceContext,
    /// Its campus.
    pub(crate) campus: ScopeId,
    /// Its administrator, for the services that no route offers.
    pub(crate) administrator: Actor,
    /// The session of the administrator.
    pub(crate) admin: String,
    /// The roles of the campus, by template.
    roles: std::collections::BTreeMap<&'static str, kampus_access::RoleId>,
    /// Identity, which invites people.
    identity: Identity,
    /// Their invitations.
    courier: Arc<MemoryCourier>,
    /// The plugins it has beside those of the build.
    added: Vec<&'static Module>,
    /// Keeps the files of the site while the test runs.
    _files: tempfile::TempDir,
}

/// Somebody of the campus, signed in.
#[derive(Debug, Clone)]
pub(crate) struct Person {
    /// Their account.
    pub(crate) id: Uuid,
    /// Their session.
    pub(crate) session: String,
}

/// A published course with one section.
#[derive(Debug, Clone)]
pub(crate) struct Course {
    /// The course.
    pub(crate) id: String,
    /// Its scope.
    pub(crate) scope: String,
    /// Its section.
    pub(crate) section: String,
}

/// An answer.
#[derive(Debug, Clone)]
pub(crate) struct Answer {
    /// Its status.
    pub(crate) status: StatusCode,
    /// Its headers.
    pub(crate) headers: HeaderMap,
    /// Its JSON, `null` when it is empty, or its text when it is not JSON.
    pub(crate) body: Value,
}

impl Answer {
    /// The code of its problem.
    pub(crate) fn code(&self) -> &str {
        self.body["code"].as_str().unwrap_or_default()
    }

    /// Itself, when it went well.
    ///
    /// # Panics
    ///
    /// When it did not.
    #[track_caller]
    pub(crate) fn ok(self) -> Self {
        assert!(self.status.is_success(), "{}: {}", self.status, self.body);
        self
    }

    /// The `id` of what it answers.
    #[track_caller]
    pub(crate) fn id(&self) -> String {
        self.body["id"].as_str().expect("an id").to_owned()
    }
}

/// Installs a site.
pub(crate) async fn site() -> Site {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("k{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    Upgrader::new(&db, &SCHEMAS, kampus_common::PLATFORM_VERSION)
        .apply(true)
        .await
        .unwrap();
    sync_declarations(&db).await.unwrap();
    let files = tempfile::tempdir().unwrap();
    let ports = Ports::for_tests(files.path().to_str().unwrap()).await.unwrap();
    let courier = Arc::new(MemoryCourier::default());
    let services = Services::build(Parts {
        password_cost: Some(PasswordCost {
            memory_kib: 64,
            iterations: 1,
            parallelism: 1,
        }),
        ..Parts::new(
            db.clone(),
            &ports,
            "http://kampus.test".to_owned(),
            SecretKey::generate().unwrap(),
            courier.clone(),
        )
    })
    .unwrap();
    let access: Access = services.access.clone();
    let platform = access.create_platform().await.unwrap();
    let campus = access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    let roles = access.install_campus_roles(campus).await.unwrap();
    let identity = services.identity.clone();
    let administrator = identity
        .install_administrator(campus, "admin@example.org", "admin", PASSWORD)
        .await
        .map(Actor::Principal)
        .unwrap();
    let context = services.context.clone();
    let campuses = Campuses::new(Tenancy::Single, access);
    let state = AppState {
        db: db.clone(),
        modules: SCHEMAS.as_slice(),
        ports,
        trusted_proxies: Arc::default(),
    };
    let mut site = Site {
        router: router(state, Some(&Api { services, campuses })),
        db,
        context,
        campus,
        administrator,
        admin: String::new(),
        roles,
        identity,
        courier,
        added: Vec::new(),
        _files: files,
    };
    site.admin = site.session("admin").await;
    site
}

impl Site {
    /// The site with a plugin that is not in the build: its tables, all it declares and its service, but not its
    /// routes. One that is in the build is there already.
    pub(crate) async fn with_plugin(mut self, plugin: &'static Module) -> Self {
        if MODULES.iter().any(|module| module.name == plugin.name) {
            return self;
        }
        self.added.push(plugin);
        let modules: &'static [&'static Module] = MODULES
            .iter()
            .chain(&self.added)
            .copied()
            .collect::<Vec<_>>()
            .leak();
        let schemas: Vec<_> = modules.iter().map(|m| m.schema()).collect();
        Upgrader::new(&self.db, &schemas, kampus_common::PLATFORM_VERSION)
            .apply(true)
            .await
            .unwrap();
        let activities = self
            .context
            .service::<Activities>()
            .unwrap()
            .with_modules(modules);
        declare(&self.db, modules).await.unwrap();
        self.context = self.context.with(activities);
        if let Some(services) = plugin.services {
            self.context = services(self.context).unwrap();
        }
        self
    }

    /// Sends a request to a path under `/api/v1`, with a session or without one.
    pub(crate) async fn call(
        &self,
        method: Method,
        path: &str,
        session: Option<&str>,
        body: Option<Value>,
    ) -> Answer {
        self.send(
            Request::builder().method(method).uri(format!("/api/v1{path}")),
            session,
            body,
        )
        .await
    }

    /// Reads a path with a session.
    pub(crate) async fn get(&self, session: &str, path: &str) -> Answer {
        self.call(Method::GET, path, Some(session), None).await
    }

    /// Posts to a path with a session.
    pub(crate) async fn post(&self, session: &str, path: &str, body: Value) -> Answer {
        self.call(Method::POST, path, Some(session), Some(body)).await
    }

    /// Replaces what is at a path with a session.
    pub(crate) async fn put(&self, session: &str, path: &str, body: Value) -> Answer {
        self.call(Method::PUT, path, Some(session), Some(body)).await
    }

    /// Replaces what is at a path of which a version was read.
    pub(crate) async fn put_version(
        &self,
        session: &str,
        path: &str,
        version: &Value,
        body: Value,
    ) -> Answer {
        let request =
            Request::put(format!("/api/v1{path}")).header(header::IF_MATCH, format!("\"{version}\""));
        self.send(request, Some(session), Some(body)).await
    }

    /// Deletes what is at a path of which a version was read.
    pub(crate) async fn delete_version(&self, session: &str, path: &str, version: u32) -> Answer {
        let request =
            Request::delete(format!("/api/v1{path}")).header(header::IF_MATCH, format!("\"{version}\""));
        self.send(request, Some(session), None).await
    }

    /// Sends a request already addressed.
    async fn send(
        &self,
        mut request: axum::http::request::Builder,
        session: Option<&str>,
        body: Option<Value>,
    ) -> Answer {
        if let Some(session) = session {
            request = request
                .header(header::COOKIE, format!("kampus_session={session}"))
                .header("x-kampus", "1");
        }
        let request = request
            .header(header::CONTENT_TYPE, "application/json")
            .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
            .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let (status, headers) = (response.status(), response.headers().clone());
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes)
                .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
        };
        Answer {
            status,
            headers,
            body,
        }
    }

    /// Reads a path with a session, without waiting for its content.
    pub(crate) async fn raw(&self, session: &str, path: &str) -> axum::response::Response {
        let request = Request::get(format!("/api/v1{path}"))
            .header(header::COOKIE, format!("kampus_session={session}"))
            .body(Body::empty())
            .unwrap();
        self.router.clone().oneshot(request).await.unwrap()
    }

    /// Sends a file to an area of a scope; answers its id.
    pub(crate) async fn upload(
        &self,
        session: &str,
        area: &str,
        scope: &str,
        name: &str,
        data: &[u8],
    ) -> String {
        let opened = self
            .post(
                session,
                "/files/uploads",
                json!({ "area": area, "scope": scope, "name": name, "size": data.len() }),
            )
            .await
            .ok()
            .id();
        let request = Request::put(format!("/api/v1/files/uploads/{opened}"))
            .header(header::COOKIE, format!("kampus_session={session}"))
            .header("x-kampus", "1")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .header(header::CONTENT_LENGTH, data.len())
            .body(Body::from(data.to_vec()))
            .unwrap();
        let sent = self.router.clone().oneshot(request).await.unwrap();
        assert!(
            sent.status().is_success(),
            "the content arrives: {}",
            sent.status()
        );
        self.call(
            Method::POST,
            &format!("/files/uploads/{opened}"),
            Some(session),
            None,
        )
        .await
        .ok()
        .id()
    }

    /// Signs somebody in, in another browser each time.
    pub(crate) async fn session(&self, name: &str) -> String {
        let body = json!({ "name": name, "password": PASSWORD });
        let answer = self
            .call(Method::POST, "/identity/auth/sign-in", None, Some(body))
            .await
            .ok();
        answer
            .headers
            .get_all(header::SET_COOKIE)
            .iter()
            .find_map(|v| {
                v.to_str()
                    .ok()?
                    .strip_prefix("kampus_session=")?
                    .split(';')
                    .next()
            })
            .expect("a session")
            .to_owned()
    }

    /// Somebody new of the campus, by the name they sign in with.
    pub(crate) async fn person(&self, name: &str) -> Person {
        let email = format!("{name}@example.org");
        self.identity
            .invite(&self.administrator, self.campus, &email, Some(name))
            .await
            .unwrap();
        let Some(Notice::Invitation { token }) = self.courier.last_to(&email).map(|m| m.notice) else {
            panic!("an invitation is sent")
        };
        let account = self.identity.accept_invitation(&token, PASSWORD).await.unwrap();
        Person {
            id: account.as_uuid(),
            session: self.session(name).await,
        }
    }

    /// A published course with one section, by its short name.
    pub(crate) async fn course(&self, name: &str) -> Course {
        let admin = &self.admin;
        let category = self
            .post(
                admin,
                &format!("/courses/campuses/{}/categories", self.campus),
                json!({ "name": format!("Category of {name}"), "code": format!("C-{name}") }),
            )
            .await
            .ok()
            .id();
        let created = self
            .post(
                admin,
                &format!("/courses/categories/{category}/courses"),
                json!({ "short_name": name, "full_name": format!("Course {name}") }),
            )
            .await
            .ok();
        let id = created.id();
        self.put_version(
            admin,
            &format!("/courses/courses/{id}/state"),
            &created.body["version"],
            json!({ "to": "published" }),
        )
        .await
        .ok();
        let sections = self
            .get(admin, &format!("/courses/courses/{id}/sections"))
            .await
            .ok();
        Course {
            scope: created.body["scope"].as_str().unwrap().to_owned(),
            section: sections.body[0]["id"].as_str().unwrap().to_owned(),
            id,
        }
    }

    /// Enrols people in a course with a role, by the code of its template, such as `learner` or `teacher`.
    pub(crate) async fn enrol(&self, course: &Course, role: &str, people: &[&Person]) {
        let instance = self
            .post(
                &self.admin,
                &format!("/enrol/courses/{}/enrolment-instances", course.id),
                json!({
                    "method": "manual",
                    "name": format!("Manual {}", Uuid::now_v7()),
                    "role": self.roles[role],
                }),
            )
            .await
            .ok()
            .id();
        let accounts: Vec<Uuid> = people.iter().map(|p| p.id).collect();
        self.post(
            &self.admin,
            &format!("/enrol/enrolment-instances/{instance}/enrolments"),
            json!({ "accounts": accounts }),
        )
        .await
        .ok();
    }

    /// Adds a course module to the section of a course, also of the type of a plugin that is not in the build; answers its
    /// identifier.
    pub(crate) async fn module(
        &self,
        course: &Course,
        type_code: &str,
        title: &str,
        settings: Value,
    ) -> Uuid {
        let activities: Activities = self.context.service().unwrap();
        let fields = ModuleFields {
            title: title.to_owned(),
            on_course_page: true,
            visibility: Visibility::Shown,
            settings: serde_json::from_value(settings).unwrap(),
        };
        let section = course.section.parse().unwrap();
        let added = activities
            .create_module(
                &self.administrator,
                section,
                type_code,
                fields,
                Place::Last,
                &self.context,
            )
            .await
            .unwrap();
        added.id.as_uuid()
    }

    /// Adds a course module of a type of the build to the section of a course, by its route; answers it as it was added.
    pub(crate) async fn add(&self, course: &Course, type_code: &str, title: &str, settings: Value) -> Answer {
        self.post(
            &self.admin,
            &format!("/activities/sections/{}/course-modules", course.section),
            json!({ "type": type_code, "title": title, "settings": settings }),
        )
        .await
    }

    /// Changes the settings of a course module, leaving those that are not given.
    pub(crate) async fn change(&self, module: &str, change: Value) -> Answer {
        let path = format!("/activities/course-modules/{module}");
        let read = self.get(&self.admin, &path).await.ok().body;
        let mut fields = json!({
            "title": read["title"],
            "on_course_page": read["on_course_page"],
            "visibility": read["visibility"],
            "settings": read["settings"],
        });
        for (key, value) in change.as_object().expect("the fields to change") {
            if key == "settings" {
                for (key, value) in value.as_object().expect("the settings to change") {
                    fields["settings"][key] = value.clone();
                }
            } else {
                fields[key] = value.clone();
            }
        }
        self.put_version(&self.admin, &path, &read["version"], fields)
            .await
    }

    /// Gives a setting a value for the campus, with a session.
    pub(crate) async fn setting(&self, session: &str, key: &str, value: Value) -> Answer {
        self.setting_at(session, &self.campus.to_string(), key, value)
            .await
    }

    /// Makes the groups of a course work apart.
    pub(crate) async fn work_apart(&self, course: &Course) {
        self.setting_at(
            &self.admin,
            &course.scope,
            "courses.group_mode",
            json!("separate"),
        )
        .await
        .ok();
    }

    /// Gives a role a value of a permission in a course: `allow`, `deny` or `forbid`.
    pub(crate) async fn role_value(&self, course: &Course, role: &str, permission: &str, value: &str) {
        let path = format!(
            "/access/scopes/{}/overrides/{}/{permission}",
            course.scope, self.roles[role]
        );
        self.put_version(&self.admin, &path, &json!(0), json!({ "value": value }))
            .await
            .ok();
    }

    /// Gives a setting a value for a scope, with a session.
    pub(crate) async fn setting_at(&self, session: &str, scope: &str, key: &str, value: Value) -> Answer {
        let path = format!("/settings/scopes/{scope}/{key}");
        let read = self.get(&self.admin, &path).await.ok().body;
        let version = read.get("version").filter(|v| v.is_number()).cloned();
        self.put_version(
            session,
            &path,
            &version.unwrap_or(json!(0)),
            json!({ "value": value }),
        )
        .await
    }

    /// Makes a session see a course as a role.
    pub(crate) async fn see_as(&self, session: &str, course: &Course, role: &str) {
        self.post(
            session,
            &format!("/access/scopes/{}/view-as", course.scope),
            json!({ "role": self.roles[role] }),
        )
        .await
        .ok();
    }

    /// Makes a group of a course with some people; answers its id.
    pub(crate) async fn group(&self, course: &Course, name: &str, people: &[&Person]) -> String {
        let group = self
            .post(
                &self.admin,
                &format!("/courses/courses/{}/groups", course.id),
                json!({ "name": name }),
            )
            .await
            .ok()
            .id();
        for person in people {
            self.post(
                &self.admin,
                &format!("/courses/groups/{group}/members"),
                json!({ "account": person.id }),
            )
            .await
            .ok();
        }
        group
    }

    /// Delivers the events published to their listeners until none is left that was never tried.
    pub(crate) async fn deliver_events(&self) {
        let dispatcher = Dispatcher::new(Events::new(self.db.clone()), MODULES, self.context.clone());
        let waiting = format!(
            "select exists (select 1 from {}.\"delivery\" where state = 'pending' and attempts = 0)",
            self.db.prefix().schema("events")
        );
        let limit = Instant::now() + Duration::from_secs(10);
        loop {
            while dispatcher.run_once().await.unwrap() {}
            let waiting: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(waiting.clone()))
                .fetch_one(self.db.pool())
                .await
                .unwrap();
            if !waiting || Instant::now() > limit {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// How many events of a type were published.
    pub(crate) async fn published(&self, code: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select count(*) from {}.\"event\" where type_code = $1",
            self.db.prefix().schema("events")
        )))
        .bind(code)
        .fetch_one(self.db.pool())
        .await
        .unwrap()
    }

    /// Removes the installation.
    pub(crate) async fn drop(self) {
        for name in MODULES.iter().chain(&self.added).map(|m| m.name).chain(["db"]) {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "drop schema if exists {} cascade",
                self.db.prefix().schema(name)
            )))
            .execute(self.db.pool())
            .await
            .unwrap();
        }
        self.db.close().await;
    }
}
