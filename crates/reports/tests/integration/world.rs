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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The installation the tests of reports run in: a campus with a course, its administrator, somebody who learns in it,
//! and a module of a library that offers a report of the campus and another of the course.

use std::collections::BTreeMap;
use std::sync::Arc;

use kampus_access::{Access, Actor, PrincipalId, ScopeId, ScopeKind};
use kampus_activities::Activities;
use kampus_activities::permissions::VISITS_VIEW;
use kampus_common::{AdapterSettings, Cursor, Error, SystemClock, Timestamp};
use kampus_courses::{
    CampusMembers, CategoryFields, Course, CourseFields, CourseState, Courses, Place, Visibility,
};
use kampus_db::{Database, Prefix, Upgrader};
use kampus_files::Files;
use kampus_identity::http::HttpSettings;
use kampus_identity::permissions::ACCOUNT_READ;
use kampus_identity::{FixedPolicies, Identity, MemoryCourier, Notice, PasswordCost, SecretKey};
use kampus_module::{
    Module, Modules, ReportAsk, ReportCell, ReportColumn, ReportDeclaration, ReportFilter, ReportFuture,
    ReportHolds, ReportPage, ReportPlace, ServiceContext,
};
use kampus_reports::Reports;
use kampus_settings::Settings;
use kampus_users::Users;
use uuid::Uuid;

/// The password of every account of these tests.
const PASSWORD: &str = "a-long-and-quiet-river";

/// How many books were lent.
pub(crate) const LENT: usize = 450;

/// The library, whose rows are numbers and which tells with what it was asked.
static LIBRARY: Module = Module {
    name: "library",
    reports: &[
        ReportDeclaration {
            code: "library.lent",
            summary: "The books lent",
            icon: "history",
            place: ReportPlace::Campus,
            permission: ACCOUNT_READ,
            filters: &[
                ReportFilter::Search,
                ReportFilter::Period,
                ReportFilter::Days {
                    min: 1,
                    max: 30,
                    default: 7,
                },
                ReportFilter::Show {
                    values: &["late", "back"],
                },
            ],
            columns: &[
                ReportColumn::new("person", ReportHolds::Person),
                ReportColumn::new("title", ReportHolds::Text),
                ReportColumn::new("state", ReportHolds::Value),
                ReportColumn::new("size", ReportHolds::Bytes),
                ReportColumn::new("at", ReportHolds::Instant),
                ReportColumn::new("month", ReportHolds::Month),
                ReportColumn::new("read", ReportHolds::Share),
            ],
            writes_to: true,
            read: lent,
        },
        ReportDeclaration {
            code: "library.returned",
            summary: "The books that came back",
            icon: "history",
            place: ReportPlace::Campus,
            permission: ACCOUNT_READ,
            filters: &[ReportFilter::Period],
            columns: &[ReportColumn::new("title", ReportHolds::Text)],
            writes_to: false,
            read: returned,
        },
        ReportDeclaration {
            code: "library.readers",
            summary: "Who reads in a course",
            icon: "history",
            place: ReportPlace::Course,
            permission: VISITS_VIEW,
            filters: &[ReportFilter::Group, ReportFilter::Activity { required: true }],
            columns: &[ReportColumn::new("people", ReportHolds::Text)],
            writes_to: false,
            read: readers,
        },
        ReportDeclaration {
            code: "library.broken",
            summary: "One whose rows are not as it says",
            icon: "history",
            place: ReportPlace::Campus,
            permission: ACCOUNT_READ,
            filters: &[],
            columns: &[ReportColumn::new("people", ReportHolds::Text)],
            writes_to: false,
            read: broken,
        },
    ],
    strings: &[
        (
            "en",
            r#"{
              "library.report.lent": "Books lent",
              "library.report.lent.person": "Person",
              "library.report.lent.title": "Title",
              "library.report.lent.state": "State",
              "library.report.lent.state.late": "Late",
              "library.report.lent.size": "Size",
              "library.report.lent.at": "Lent",
              "library.report.lent.month": "Month",
              "library.report.lent.read": "Read"
            }"#,
        ),
        ("es", r#"{ "library.report.lent": "Libros prestados" }"#),
    ],
    ..Module::EMPTY
};

/// The modules whose reports and areas these tests use.
static MODULES: &[&Module] = &[&LIBRARY, &kampus_reports::MODULE];

/// The first instant of a book.
pub(crate) const FIRST: &str = "2026-03-01T23:30:00Z";

/// The books lent, by number, one of them with a title that a spreadsheet would take for a formula.
fn lent(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move {
        assert!(ask.people.is_none(), "a report of the campus tells of everybody");
        let from: usize = match ask.page.after() {
            Some(after) => std::str::from_utf8(after.as_bytes()).unwrap().parse().unwrap(),
            None => 0,
        };
        if ask.choices.search.as_deref() == Some("nothing is lent here") {
            return Err(Error::not_found("library.closed"));
        }
        let to = (from + ask.page.limit() as usize).min(LENT);
        let at = Timestamp::parse_rfc3339(FIRST).unwrap();
        Ok(ReportPage {
            rows: (from..to)
                .map(|book| {
                    vec![
                        ReportCell::person(Uuid::nil(), Some(&"Ana Pérez".to_owned())),
                        ReportCell::Text {
                            text: format!("=Book {book}"),
                        },
                        ReportCell::value("late"),
                        ReportCell::Bytes { bytes: 2_048 },
                        if book % 2 == 0 {
                            ReportCell::Instant { at }
                        } else {
                            ReportCell::NoneSince { since: at }
                        },
                        ReportCell::Day {
                            day: "2026-03-01".parse().unwrap(),
                        },
                        ReportCell::Share { done: 1, of: 3 },
                    ]
                })
                .collect(),
            next: (to < LENT).then(|| Cursor::from_bytes(to.to_string().into_bytes())),
            total: i64::try_from(LENT).ok(),
        })
    })
}

/// The books that came back, which are none.
fn returned(_: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move { Ok(ReportPage::default()) })
}

/// Whom the report was told it may tell of.
fn readers(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move {
        Ok(ReportPage {
            rows: vec![vec![ReportCell::Text {
                text: ask
                    .people
                    .map_or_else(|| "everybody".to_owned(), |people| people.len().to_string()),
            }]],
            ..ReportPage::default()
        })
    })
}

/// A row with a cell too many.
fn broken(_: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move {
        Ok(ReportPage {
            rows: vec![vec![ReportCell::Empty, ReportCell::Empty]],
            ..ReportPage::default()
        })
    })
}

/// A campus with a course, its administrator and somebody who learns in it.
pub(crate) struct World {
    /// The service.
    pub(crate) reports: Reports,
    /// Access.
    pub(crate) access: Access,
    /// Identity.
    identity: Identity,
    /// The notices identity sent.
    courier: Arc<MemoryCourier>,
    /// Courses.
    pub(crate) courses: Courses,
    /// Files.
    pub(crate) files: Files,
    /// The services.
    pub(crate) services: ServiceContext,
    /// The database.
    pub(crate) db: Database,
    /// The campus.
    pub(crate) campus: ScopeId,
    /// The course.
    pub(crate) course: Course,
    /// The administrator.
    pub(crate) admin: Actor,
    /// Somebody who learns in the course.
    pub(crate) learner: Actor,
    /// Keeps the store.
    _store: tempfile::TempDir,
}

/// The principal of an actor.
pub(crate) fn who(actor: &Actor) -> PrincipalId {
    match actor {
        Actor::Principal(p) | Actor::ViewAs(p, _) => p.to_owned(),
        Actor::Visitor(_) => panic!("a person"),
    }
}

/// Builds the world.
#[allow(clippy::too_many_lines, reason = "one installation written top to bottom")]
pub(crate) async fn world() -> World {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("w{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    let modules = [
        &kampus_events::MODULE,
        &kampus_tasks::MODULE,
        &kampus_access::MODULE,
        &kampus_identity::MODULE,
        &kampus_settings::MODULE,
        &kampus_files::MODULE,
        &kampus_customise::MODULE,
        &kampus_users::MODULE,
        &kampus_courses::MODULE,
        &kampus_enrol::MODULE,
        &kampus_activities::MODULE,
        &kampus_records::MODULE,
        &kampus_progress::MODULE,
        &kampus_notify::MODULE,
        &kampus_reports::MODULE,
    ];
    let schemas: Vec<_> = modules.iter().map(|m| m.schema()).collect();
    Upgrader::new(&db, &schemas, "0.1.0").apply(true).await.unwrap();
    let clock = Arc::new(SystemClock);
    let access = Access::new(db.clone(), clock.clone());
    access.sync_modules(&modules).await.unwrap();
    kampus_events::Events::new(db.clone())
        .sync_declarations(&modules)
        .await
        .unwrap();
    kampus_tasks::Tasks::new(db.clone())
        .sync_declarations(&modules, kampus_common::Clock::now(&SystemClock))
        .await
        .unwrap();
    let settings = Settings::new(db.clone(), access.clone());
    settings.sync_declarations(&modules).await.unwrap();
    let store = tempfile::tempdir().unwrap();
    let storage = kampus_storage::open(
        &[kampus_storage_opendal::ADAPTER],
        AdapterSettings {
            url: format!("file://{}", store.path().to_str().unwrap()),
            ..AdapterSettings::default()
        },
    )
    .await
    .unwrap();
    let files = Files::new(
        db.clone(),
        access.clone(),
        Some(storage),
        [3; 32],
        "http://kampus.test/api/v1".into(),
    )
    .with_modules(MODULES);
    files.sync_declarations(&modules).await.unwrap();
    let courses = Courses::new(db.clone(), access.clone(), clock.clone(), Arc::new(CampusMembers));
    let activities = Activities::new(db.clone(), access.clone(), courses.clone(), files.clone());
    let courier = Arc::new(MemoryCourier::default());
    let identity = Identity::new(
        db.clone(),
        access.clone(),
        clock,
        Arc::new(FixedPolicies::default()),
        courier.clone(),
        SecretKey::generate().unwrap(),
    )
    .with_password_cost(PasswordCost {
        memory_kib: 64,
        iterations: 1,
        parallelism: 1,
    });
    let notify = kampus_notify::Notify::new(db.clone());
    notify.sync_declarations(&modules).await.unwrap();
    let users = Users::new(db.clone(), access.clone(), identity.clone(), Vec::new());
    let services = ServiceContext::default()
        .with(db.clone())
        .with(access.clone())
        .with(settings)
        .with(files.clone())
        .with(courses.clone())
        .with(activities)
        .with(identity.clone())
        .with(users)
        .with(notify)
        .with(HttpSettings {
            site_url: "https://campus.example.org".to_owned(),
            api_url: "https://campus.example.org/api/v1".to_owned(),
            client_url: Some("https://campus.example.org/".to_owned()),
        })
        .with(Modules::new(MODULES));
    let reports = Reports::new(&services).unwrap();
    let services = services.with(reports.clone());
    let platform = access.create_platform().await.unwrap();
    let campus = access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    access.install_campus_roles(campus).await.unwrap();
    let admin = Actor::Principal(
        identity
            .install_administrator(campus, "admin@example.org", "admin", PASSWORD)
            .await
            .unwrap(),
    );
    let category = courses
        .create_category(
            &admin,
            campus,
            None,
            CategoryFields {
                name: "Science".to_owned(),
                code: None,
                description: None,
                visibility: Visibility::Shown,
            },
            Place::Last,
        )
        .await
        .unwrap();
    let course = courses
        .create_course(
            &admin,
            category.id,
            CourseFields {
                short_name: "PHY101".to_owned(),
                full_name: "Physics I".to_owned(),
                code: None,
                summary: None,
                layout: None,
                language_code: None,
                starts_at: None,
                ends_at: None,
                visibility: Visibility::Shown,
            },
            Place::Last,
        )
        .await
        .unwrap();
    let course = courses
        .transition_course(&admin, course.id, CourseState::Published, None)
        .await
        .unwrap();
    let mut world = World {
        reports,
        access,
        identity,
        courier,
        courses,
        files,
        services,
        db,
        campus,
        course,
        learner: admin,
        admin,
        _store: store,
    };
    world.learner = world.with_role("learner").await;
    world
}

impl World {
    /// Somebody with a role in the course.
    pub(crate) async fn with_role(&self, role: &str) -> Actor {
        self.somebody(role, self.course.scope).await
    }

    /// Somebody with an account and a role in a scope.
    pub(crate) async fn somebody(&self, role: &str, scope: ScopeId) -> Actor {
        let email = format!("{role}@example.org");
        let person = self
            .identity
            .invite(&self.admin, self.campus, &email, None)
            .await
            .unwrap();
        let Some(Notice::Invitation { token }) = self.courier.last_to(&email).map(|m| m.notice) else {
            panic!("an invitation was sent");
        };
        self.identity.accept_invitation(&token, PASSWORD).await.unwrap();
        self.access
            .grant_for_module("enrol", self.role(role).await, scope, person, None)
            .await
            .unwrap();
        Actor::Principal(person)
    }

    /// A role of the campus.
    pub(crate) async fn role(&self, code: &str) -> kampus_access::RoleId {
        let mut conn = self.db.pool().acquire().await.unwrap();
        self.access
            .campus_role_in(&mut conn, self.campus, code)
            .await
            .unwrap()
    }

    /// Sets a setting of the campus.
    pub(crate) async fn set(&self, key: &str, value: serde_json::Value) {
        self.services
            .service::<Settings>()
            .unwrap()
            .set(&self.admin, key, self.campus, value, false, None)
            .await
            .unwrap();
    }

    /// How many files that were asked for are kept, by their state.
    pub(crate) async fn kept(&self) -> BTreeMap<String, i64> {
        sqlx::query_as::<_, (String, i64)>(sqlx::AssertSqlSafe(format!(
            "select state, count(*) from {}.export group by state",
            self.db.prefix().schema("reports")
        )))
        .fetch_all(self.db.pool())
        .await
        .unwrap()
        .into_iter()
        .collect()
    }

    /// Drops the installation.
    pub(crate) async fn drop(self) {
        for module in [
            "reports",
            "notify",
            "progress",
            "records",
            "activities",
            "enrol",
            "courses",
            "users",
            "customise",
            "files",
            "settings",
            "identity",
            "access",
            "tasks",
            "events",
            "db",
        ] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "drop schema if exists {} cascade",
                self.db.prefix().schema(module)
            )))
            .execute(self.db.pool())
            .await
            .unwrap();
        }
        self.db.close().await;
    }
}
