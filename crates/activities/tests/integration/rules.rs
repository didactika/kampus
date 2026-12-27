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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! One test per behaviour of activities, against PostgreSQL and a local store: course modules added in
//! order with the settings their type keeps, who sees them, changes with versions, moves, the recycle bin
//! and its purge, materials with their files, copies, and external references.

use std::collections::BTreeMap;
use std::sync::Arc;

use bytes::Bytes;
use kampus_access::{Access, Actor, ScopeId, ScopeKind};
use kampus_activities::{
    Activities, ConditionNode, Conditions, Module, ModuleFields, ModuleState, Operator, Restricted,
};
use kampus_common::{AdapterSettings, ErrorKind, SystemClock};
use kampus_courses::{
    CampusMembers, CategoryFields, Course, CourseFields, CourseState, Courses, GroupFields, GroupVisibility,
    Place, Section, Visibility,
};
use kampus_db::references::ExternalReference;
use kampus_db::{Database, Prefix, Upgrader};
use kampus_files::Files;
use kampus_identity::{FixedPolicies, Identity, MemoryCourier, Notice, PasswordCost, SecretKey};
use kampus_module::ServiceContext;
use serde_json::json;

use crate::queries::counted;

/// The password of every account of these tests.
const PASSWORD: &str = "a-long-and-quiet-river";

/// The modules whose areas and types these tests use.
static MODULES: &[&kampus_module::Module] = &[
    &kampus_activities::MODULE,
    &crate::exceptions::QUIZ_MODULE,
    &crate::lifecycle::NOTEBOOK_MODULE,
];

/// A campus with a course of two sections, its administrator and a learner.
pub(crate) struct World {
    /// The service.
    pub(crate) activities: Activities,
    /// Courses.
    pub(crate) courses: Courses,
    /// Files.
    pub(crate) files: Files,
    /// The services, for the readers of files.
    pub(crate) services: ServiceContext,
    /// The database.
    pub(crate) db: Database,
    /// The course.
    pub(crate) course: Course,
    /// Its first section.
    pub(crate) first: Section,
    /// Its second section.
    pub(crate) second: Section,
    /// The administrator.
    pub(crate) admin: Actor,
    /// Someone who may only read.
    pub(crate) learner: Actor,
    /// Keeps the store.
    _store: tempfile::TempDir,
}

/// The fields of a page.
fn page(title: &str, text: &str) -> ModuleFields {
    ModuleFields {
        title: title.to_owned(),
        on_course_page: true,
        visibility: Visibility::Shown,
        settings: BTreeMap::from([("content".to_owned(), json!(text))]),
    }
}

/// The fields of a file material.
fn material(title: &str) -> ModuleFields {
    ModuleFields {
        title: title.to_owned(),
        on_course_page: true,
        visibility: Visibility::Shown,
        settings: BTreeMap::new(),
    }
}

/// Builds the world.
#[allow(clippy::too_many_lines, reason = "one installation written top to bottom")]
pub(crate) async fn world() -> World {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = uuid::Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("v{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    let modules = [
        &kampus_events::MODULE,
        &kampus_tasks::MODULE,
        &kampus_access::MODULE,
        &kampus_identity::MODULE,
        &kampus_settings::MODULE,
        &kampus_files::MODULE,
        &kampus_customise::MODULE,
        &kampus_courses::MODULE,
        &kampus_activities::MODULE,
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
    kampus_settings::Settings::new(db.clone(), access.clone())
        .sync_declarations(&modules)
        .await
        .unwrap();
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
    let activities =
        Activities::new(db.clone(), access.clone(), courses.clone(), files.clone()).with_modules(MODULES);
    activities.sync_declarations(MODULES).await.unwrap();
    let platform = access.create_platform().await.unwrap();
    let campus = access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    access.install_campus_roles(campus).await.unwrap();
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
    let admin = Actor::Principal(
        identity
            .install_administrator(campus, "admin@example.org", "admin", PASSWORD)
            .await
            .unwrap(),
    );
    let invited = identity
        .invite(&admin, campus, "lea@example.org", None)
        .await
        .unwrap();
    let Some(Notice::Invitation { token }) = courier.last_to("lea@example.org").map(|m| m.notice) else {
        panic!("an invitation was sent");
    };
    identity.accept_invitation(&token, PASSWORD).await.unwrap();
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
    let first = courses.sections(&admin, course.id).await.unwrap().remove(0);
    let second = courses
        .add_section(
            &admin,
            course.id,
            None,
            kampus_courses::SectionFields {
                title: Some("Unit 2".to_owned()),
                summary: None,
                visibility: Visibility::Shown,
            },
            Place::Last,
        )
        .await
        .unwrap();
    let learner_role = {
        let mut conn = db.pool().acquire().await.unwrap();
        access.campus_role_in(&mut conn, campus, "learner").await.unwrap()
    };
    access
        .grant_for_module("enrol", learner_role, course.scope, invited, None)
        .await
        .unwrap();
    let services = ServiceContext::default()
        .with(activities.clone())
        .with(crate::lifecycle::Diary::default());
    World {
        activities,
        courses,
        files,
        services,
        db,
        course,
        first,
        second,
        admin,
        learner: Actor::Principal(invited),
        _store: store,
    }
}

impl World {
    /// Drops the installation.
    pub(crate) async fn drop(self) {
        for module in [
            "activities",
            "files",
            "courses",
            "customise",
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

    /// Adds a page at the end of a section.
    pub(crate) async fn add_page(&self, section: &Section, title: &str) -> Module {
        self.activities
            .create_module(
                &self.admin,
                section.id,
                "activities.page",
                page(title, "words"),
                Place::Last,
                &kampus_module::ServiceContext::default(),
            )
            .await
            .unwrap()
    }

    /// The titles of the course modules a person sees in a section.
    async fn titles(&self, who: &Actor, section: &Section) -> Vec<String> {
        self.activities
            .modules(who, section.id)
            .await
            .unwrap()
            .into_iter()
            .map(|m| m.title)
            .collect()
    }

    /// Uploads a file into the materials area.
    async fn upload(&self, content: &'static [u8]) -> kampus_files::File {
        self.upload_into("activities.material", content).await
    }

    /// Uploads a file into an area, as the administrator.
    pub(crate) async fn upload_into(&self, area: &str, content: &'static [u8]) -> kampus_files::File {
        let size = i64::try_from(content.len()).unwrap();
        let campus = self.course.campus;
        let upload = self
            .files
            .open_upload(&self.admin, (area, campus), "notes.txt", size, None)
            .await
            .unwrap();
        self.files
            .send_upload(&self.admin, upload.id, Bytes::from_static(content))
            .await
            .unwrap();
        self.files.complete_upload(&self.admin, upload.id).await.unwrap()
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn course_modules_are_added_in_order_with_the_settings_their_type_keeps() {
    let w = world().await;
    let a = w.add_page(&w.first, "A").await;
    let c = w.add_page(&w.first, "C").await;
    let b = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            "activities.page",
            page("B", "x"),
            Place::After(a.id),
            &w.services,
        )
        .await
        .unwrap();
    let top = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            "activities.page",
            page("Top", "x"),
            Place::First,
            &w.services,
        )
        .await
        .unwrap();
    assert_eq!(w.titles(&w.admin, &w.first).await, ["Top", "A", "B", "C"]);
    assert_eq!(b.settings["content"], json!("x"));
    assert_eq!(
        (c.type_code.as_str(), top.state),
        ("activities.page", ModuleState::Active)
    );
    let empty = w
        .activities
        .create_module(
            &w.admin,
            w.second.id,
            "activities.page",
            material("Empty"),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    assert_eq!(
        empty.settings["content"],
        json!(""),
        "defaults fill what is left out"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_course_module_is_refused_with_wrong_settings_an_unknown_type_or_no_permission() {
    let w = world().await;
    let mut wrong = page("Wrong", "x");
    wrong.settings.insert("content".to_owned(), json!(5));
    wrong.settings.insert("colour".to_owned(), json!("red"));
    let invalid = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            "activities.page",
            wrong,
            Place::Last,
            &w.services,
        )
        .await
        .unwrap_err();
    assert_eq!(invalid.code(), "activities.module_invalid");
    assert_eq!(invalid.fields().len(), 2);
    let blank = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            "activities.page",
            page(" ", "x"),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap_err();
    assert_eq!(blank.code(), "activities.module_invalid");
    let unknown = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            "activities.quiz",
            page("Q", "x"),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap_err();
    assert_eq!(unknown.code(), "activities.type_unknown");
    let denied = w
        .activities
        .create_module(
            &w.learner,
            w.first.id,
            "activities.page",
            page("Mine", "x"),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    assert_eq!(
        w.activities.types().await.unwrap().len(),
        4,
        "the two of activities and those of these tests"
    );
    w.drop().await;
}

#[tokio::test]
async fn rich_text_of_a_course_module_is_sanitised_as_it_is_stored() {
    let w = world().await;
    let unsafe_page = w
        .activities
        .create_module(
            &w.admin,
            w.second.id,
            "activities.page",
            page(
                "Unsafe",
                "<p onclick=\"x()\">Read <strong>this</strong></p><script>x()</script>",
            ),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    assert_eq!(
        unsafe_page.settings["content"],
        json!("<p>Read <strong>this</strong></p>")
    );
    w.drop().await;
}

#[tokio::test]
async fn a_hidden_course_module_is_seen_only_by_those_who_see_hidden_content() {
    let w = world().await;
    let shown = w.add_page(&w.first, "Shown").await;
    let mut hidden = page("Hidden", "x");
    hidden.visibility = Visibility::Hidden;
    let secret = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            "activities.page",
            hidden,
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    assert_eq!(w.titles(&w.learner, &w.first).await, ["Shown"]);
    assert_eq!(w.titles(&w.admin, &w.first).await, ["Shown", "Hidden"]);
    assert_eq!(
        w.activities
            .module(&w.learner, secret.id)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound
    );
    w.activities.module(&w.learner, shown.id).await.unwrap();
    let mut hide_section = kampus_courses::SectionFields {
        title: Some("Unit 2".to_owned()),
        summary: None,
        visibility: Visibility::Hidden,
    };
    w.courses
        .update_section(&w.admin, w.second.id, hide_section.clone(), None)
        .await
        .unwrap();
    let inside = w.add_page(&w.second, "Inside").await;
    assert_eq!(
        w.activities
            .module(&w.learner, inside.id)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound
    );
    hide_section.visibility = Visibility::Shown;
    w.drop().await;
}

#[tokio::test]
async fn a_course_module_changes_on_its_version_and_moves_with_its_scope() {
    let w = world().await;
    let a = w.add_page(&w.first, "A").await;
    let b = w.add_page(&w.first, "B").await;
    let changed = w
        .activities
        .update_module(&w.admin, a.id, page("A2", "new"), Some(a.version), &w.services)
        .await
        .unwrap();
    assert_eq!((changed.title.as_str(), changed.version), ("A2", a.version + 1));
    let stale = w
        .activities
        .update_module(&w.admin, a.id, page("A3", "x"), Some(a.version), &w.services)
        .await
        .unwrap_err();
    assert_eq!(stale.kind(), ErrorKind::PreconditionFailed);
    let moved = w
        .activities
        .move_module(&w.admin, b.id, w.second.id, Place::Last)
        .await
        .unwrap();
    assert_eq!(moved.section, w.second.id);
    assert_eq!(w.titles(&w.admin, &w.first).await, ["A2"]);
    assert_eq!(w.titles(&w.admin, &w.second).await, ["B"]);
    let mut conn = w.db.pool().acquire().await.unwrap();
    let access = Access::new(w.db.clone(), Arc::new(SystemClock));
    let path = access.path(&mut conn, moved.scope).await.unwrap();
    assert!(
        path.iter().any(|s| s.id == w.second.scope),
        "its scope moved under the new section"
    );
    assert!(!path.iter().any(|s| s.id == w.first.scope));
    drop(conn);
    let other = w
        .courses
        .create_course(
            &w.admin,
            w.course.category,
            CourseFields {
                short_name: "CHE101".to_owned(),
                full_name: "Chemistry".to_owned(),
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
    let foreign = w.courses.sections(&w.admin, other.id).await.unwrap().remove(0);
    let refused = w
        .activities
        .move_module(&w.admin, a.id, foreign.id, Place::Last)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "activities.section_of_another_course");
    let denied = w
        .activities
        .update_module(&w.learner, a.id, page("X", "x"), None, &w.services)
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    w.drop().await;
}

#[tokio::test]
async fn a_deleted_course_module_waits_in_the_bin_and_comes_back_or_is_purged() {
    let w = world().await;
    let a = w.add_page(&w.first, "A").await;
    let b = w.add_page(&w.first, "B").await;
    w.activities.delete_module(&w.admin, a.id).await.unwrap();
    assert_eq!(w.titles(&w.admin, &w.first).await, ["B"]);
    assert_eq!(
        w.activities.module(&w.admin, a.id).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    let bin = w.activities.bin(&w.admin, w.course.id).await.unwrap();
    assert_eq!(
        (bin.len(), bin[0].title.as_str(), bin[0].error.clone()),
        (1, "A", None)
    );
    assert_eq!(
        w.activities
            .delete_module(&w.admin, a.id)
            .await
            .unwrap_err()
            .code(),
        "activities.module_in_bin"
    );
    let restored = w.activities.restore_module(&w.admin, a.id).await.unwrap();
    assert_eq!(restored.sort_key, a.sort_key, "back in its place");
    assert_eq!(w.titles(&w.admin, &w.first).await, ["A", "B"]);
    assert_eq!(
        w.activities
            .restore_module(&w.admin, a.id)
            .await
            .unwrap_err()
            .code(),
        "activities.module_not_in_bin"
    );
    w.activities.delete_module(&w.admin, b.id).await.unwrap();
    let schema = w.db.prefix().schema("activities");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {schema}.bin_item set expires_at = now() - interval '1 hour'"
    )))
    .execute(w.db.pool())
    .await
    .unwrap();
    let purged = w.activities.purge(&w.services).await.unwrap();
    assert_eq!((purged.removed, purged.failed), (1, 0));
    assert_eq!(w.activities.bin(&w.admin, w.course.id).await.unwrap().len(), 0);
    let gone: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {schema}.course_module where id = $1"
    )))
    .bind(b.id.as_uuid())
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(gone, 0);
    w.activities.delete_module(&w.admin, a.id).await.unwrap();
    w.courses
        .delete_section(&w.admin, w.first.id, None)
        .await
        .unwrap();
    assert_eq!(
        w.activities
            .restore_module(&w.admin, a.id)
            .await
            .unwrap_err()
            .code(),
        "activities.section_gone"
    );
    w.activities
        .empty_from_bin(&w.admin, a.id, &w.services)
        .await
        .unwrap();
    assert_eq!(
        w.activities.bin(&w.admin, w.course.id).await.unwrap().len(),
        0,
        "removed for good before its time ends"
    );
    assert_eq!(
        w.activities
            .empty_from_bin(&w.admin, a.id, &w.services)
            .await
            .unwrap_err()
            .code(),
        "activities.not_in_bin"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_file_material_is_read_by_who_sees_it_and_copied_with_its_file() {
    let w = world().await;
    let file = w.upload(b"lecture notes").await;
    let notes = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            "activities.file",
            material("Notes"),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    let before = w.files.file(&w.learner, file.id, &w.services).await.unwrap_err();
    assert_eq!(
        before.kind(),
        ErrorKind::NotFound,
        "nobody but the uploader reads it before it is attached"
    );
    w.activities
        .set_module_file(&w.admin, notes.id, file.id)
        .await
        .unwrap();
    w.files.file(&w.learner, file.id, &w.services).await.unwrap();
    assert_eq!(
        w.activities.module_file(&w.learner, notes.id).await.unwrap(),
        Some(file.id)
    );
    let page_module = w.add_page(&w.first, "Page").await;
    let not_file = w
        .activities
        .set_module_file(&w.admin, page_module.id, file.id)
        .await
        .unwrap_err();
    assert_eq!(not_file.code(), "activities.not_a_file_material");
    let mut hidden = material("Notes");
    hidden.visibility = Visibility::Hidden;
    w.activities
        .update_module(&w.admin, notes.id, hidden, None, &w.services)
        .await
        .unwrap();
    assert_eq!(
        w.files
            .file(&w.learner, file.id, &w.services)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound,
        "hiding the material hides its file"
    );
    let copy = w
        .activities
        .copy_module(&w.admin, notes.id, w.second.id, Place::Last, &w.services)
        .await
        .unwrap();
    let copied = w
        .activities
        .module_file(&w.admin, copy.id)
        .await
        .unwrap()
        .unwrap();
    assert_ne!(copied, file.id);
    let schema = w.db.prefix().schema("files");
    let uses: i32 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select ref_count from {schema}.blob"
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(uses, 2, "the copy shares the content");
    w.activities.delete_module(&w.admin, copy.id).await.unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {}.bin_item set expires_at = now() - interval '1 hour'",
        w.db.prefix().schema("activities")
    )))
    .execute(w.db.pool())
    .await
    .unwrap();
    w.activities.purge(&w.services).await.unwrap();
    let left: i32 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select ref_count from {schema}.blob"
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(left, 1, "purging the copy releases its use of the content");
    w.drop().await;
}

#[tokio::test]
async fn course_modules_are_found_and_updated_by_the_identifier_a_system_gives_them() {
    let w = world().await;
    let sis = |id: &str| ExternalReference::new("sis", id).unwrap();
    let (created, was_created) = w
        .activities
        .upsert_module_by_reference(
            &w.admin,
            w.first.id,
            "activities.page",
            &sis("M-1"),
            page("Intro", "a"),
            &w.services,
        )
        .await
        .unwrap();
    assert!(was_created);
    let (again, was_created) = w
        .activities
        .upsert_module_by_reference(
            &w.admin,
            w.first.id,
            "activities.page",
            &sis("M-1"),
            page("Intro v2", "b"),
            &w.services,
        )
        .await
        .unwrap();
    assert_eq!(
        (again.id, again.title.as_str(), was_created),
        (created.id, "Intro v2", false)
    );
    let campus: ScopeId = w.course.campus;
    assert_eq!(
        w.activities
            .module_by_reference(campus, &sis("M-1"))
            .await
            .unwrap(),
        Some(created.id)
    );
    let other = w.add_page(&w.first, "Other").await;
    let taken = w
        .activities
        .set_module_reference(&w.admin, other.id, &sis("M-1"))
        .await
        .unwrap_err();
    assert_eq!(taken.code(), "references.taken");
    w.activities
        .set_module_reference(&w.admin, other.id, &sis("M-2"))
        .await
        .unwrap();
    w.activities
        .remove_module_reference(&w.admin, other.id, "sis")
        .await
        .unwrap();
    assert_eq!(
        w.activities
            .module_external_references(&w.admin, other.id)
            .await
            .unwrap(),
        []
    );
    let denied = w
        .activities
        .set_module_reference(&w.learner, other.id, &sis("M-3"))
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    w.drop().await;
}

/// Conditions of one leaf.
pub(crate) fn when(kind: &str, params: serde_json::Value) -> Conditions {
    Conditions {
        show_when_unmet: true,
        tree: leaf(kind, params),
    }
}

/// A leaf of a tree of conditions.
fn leaf(kind: &str, params: serde_json::Value) -> ConditionNode {
    ConditionNode {
        operator: Operator::Leaf,
        children: Vec::new(),
        kind: Some(kind.to_owned()),
        params: Some(params),
        broken: false,
    }
}

/// The fields of a group everyone sees.
fn group(name: &str) -> GroupFields {
    GroupFields {
        name: name.to_owned(),
        code: None,
        description: None,
        section: None,
        visibility: GroupVisibility::Everyone,
    }
}

#[tokio::test]
async fn a_section_is_listed_with_the_same_queries_however_many_course_modules_it_has() {
    let w = world().await;
    let open = json!({ "opens_at": "2020-01-01T00:00:00Z" });
    let closed = json!({ "opens_at": "2090-01-01T00:00:00Z" });
    let list = async || {
        let listed = w
            .activities
            .available_modules(&w.learner, w.first.id, &w.services);
        let (listed, queries) = counted(listed).await;
        (listed.unwrap(), queries)
    };
    let add = async |title: &str, params: &serde_json::Value| {
        let page = w.add_page(&w.first, title).await;
        w.activities
            .set_conditions(
                &w.admin,
                Restricted::Module(page.id),
                Some(when("activities.date", params.clone())),
                &w.services,
            )
            .await
            .unwrap();
    };
    add("Open", &open).await;
    add("Closed", &closed).await;
    let (_, few) = list().await;
    for n in 0..10 {
        add(&format!("Open {n}"), &open).await;
        add(&format!("Closed {n}"), &closed).await;
    }
    let (listed, many) = list().await;
    assert_eq!(listed.iter().filter(|m| m.available).count(), 11);
    assert_eq!(listed.iter().filter(|m| m.settings.is_empty()).count(), 11);
    assert!(
        few > 0 && many == few,
        "{few} queries for two, {many} for twenty-two"
    );
    w.drop().await;
}

#[tokio::test]
async fn the_course_modules_of_a_course_are_read_at_once_in_its_order() {
    let w = world().await;
    let list = async || {
        let listed = w
            .activities
            .available_course_modules(&w.learner, w.course.id, &w.services);
        let (listed, queries) = counted(listed).await;
        (listed.unwrap(), queries)
    };
    let closed = json!({ "opens_at": "2090-01-01T00:00:00Z" });
    let page = w.add_page(&w.first, "Closed").await;
    w.activities
        .set_conditions(
            &w.admin,
            Restricted::Module(page.id),
            Some(when("activities.date", closed)),
            &w.services,
        )
        .await
        .unwrap();
    let (_, few) = list().await;
    let mut expected = vec!["Closed".to_owned()];
    for n in 0..3 {
        let fields = kampus_courses::SectionFields {
            title: Some(format!("Week {n}")),
            summary: None,
            visibility: Visibility::Shown,
        };
        let section = w
            .courses
            .add_section(&w.admin, w.course.id, None, fields, Place::Last)
            .await
            .unwrap();
        for name in ["Reading", "Exercise"] {
            let title = format!("{name} {n}");
            w.add_page(&section, &title).await;
            expected.push(title);
        }
    }
    let (listed, many) = list().await;
    let titles: Vec<&str> = listed.iter().map(|m| m.title.as_str()).collect();
    assert_eq!(titles, expected);
    assert!(!listed[0].available && listed[0].settings.is_empty());
    assert!(listed[1].available && !listed[1].settings.is_empty());
    assert_eq!(few, many, "more sections ask nothing more");
    w.drop().await;
}

#[tokio::test]
async fn a_condition_that_lost_its_group_opens_nothing_even_where_it_is_denied() {
    let w = world().await;
    let page = w.add_page(&w.first, "For the others").await;
    let lab = w
        .courses
        .create_group(&w.admin, w.course.id, group("Lab"))
        .await
        .unwrap();
    let outside_the_lab = Conditions {
        show_when_unmet: true,
        tree: ConditionNode {
            operator: Operator::Not,
            children: vec![leaf("activities.group", json!({ "group": lab.id }))],
            kind: None,
            params: None,
            broken: false,
        },
    };
    w.activities
        .set_conditions(
            &w.admin,
            Restricted::Module(page.id),
            Some(outside_the_lab),
            &w.services,
        )
        .await
        .unwrap();
    let open = async || {
        w.activities
            .availability(&w.learner, &page, &w.services)
            .await
            .unwrap()
            .available
    };
    assert!(open().await, "the learner is not in the group");
    w.courses.delete_group(&w.admin, lab.id, None).await.unwrap();
    assert!(!open().await, "the condition no longer says who it is for");
    w.drop().await;
}

#[tokio::test]
async fn course_modules_added_at_the_same_moment_get_a_place_each() {
    let w = world().await;
    let adding = (0..5).map(|n| {
        let title = format!("Page {n}");
        let (activities, admin, section) = (w.activities.clone(), w.admin, w.first.id);
        tokio::spawn(async move {
            activities
                .create_module(
                    &admin,
                    section,
                    "activities.page",
                    page(&title, "words"),
                    Place::Last,
                    &kampus_module::ServiceContext::default(),
                )
                .await
        })
    });
    for added in adding.collect::<Vec<_>>() {
        added.await.unwrap().unwrap();
    }
    assert_eq!(w.titles(&w.admin, &w.first).await.len(), 5);
    w.drop().await;
}

#[tokio::test]
async fn a_course_module_that_could_not_be_removed_says_why_and_is_tried_again() {
    let w = world().await;
    let page = w.add_page(&w.first, "Kept").await;
    let other = w.add_page(&w.first, "Free").await;
    for module in [page.id, other.id] {
        w.activities.delete_module(&w.admin, module).await.unwrap();
    }
    let schema = w.db.prefix().schema("activities");
    let run = async |statements: String| {
        sqlx::raw_sql(sqlx::AssertSqlSafe(statements))
            .execute(w.db.pool())
            .await
            .unwrap();
    };
    run(format!(
        "create table {schema}.holder (module uuid references {schema}.course_module (id));
         insert into {schema}.holder values ('{}');
         update {schema}.bin_item set expires_at = now() - interval '1 hour'",
        page.id
    ))
    .await;
    let purged = w.activities.purge(&w.services).await.unwrap();
    assert_eq!(
        (purged.removed, purged.failed),
        (1, 1),
        "the one that fails does not hold the other"
    );
    let bin = w.activities.bin(&w.admin, w.course.id).await.unwrap();
    assert_eq!(bin.len(), 1);
    assert_eq!(bin[0].module, page.id);
    assert_eq!(bin[0].error.as_deref(), Some("module.in_use"));
    let restored = w.activities.restore_module(&w.admin, page.id).await.unwrap();
    assert_eq!(w.titles(&w.admin, &w.first).await, ["Kept"]);
    w.activities.delete_module(&w.admin, restored.id).await.unwrap();
    assert_eq!(
        w.activities.bin(&w.admin, w.course.id).await.unwrap()[0].error,
        None,
        "deleted again, it starts anew"
    );
    run(format!(
        "drop table {schema}.holder; update {schema}.bin_item set expires_at = now() - interval '1 hour'"
    ))
    .await;
    let purged = w.activities.purge(&w.services).await.unwrap();
    assert_eq!((purged.removed, purged.failed), (1, 0));
    w.drop().await;
}
