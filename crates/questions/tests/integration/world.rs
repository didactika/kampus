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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The installation the tests of the question bank run in: a campus with a category and two courses in it, its
//! administrator, a teacher of the first course and somebody who learns in it.

use std::sync::Arc;

use kampus_access::{Access, Actor, ScopeId, ScopeKind};
use kampus_common::{AdapterSettings, PageRequest, SystemClock};
use kampus_courses::{
    CampusMembers, Category, CategoryFields, Course, CourseFields, Courses, Place, Visibility,
};
use kampus_db::{Database, Prefix, Upgrader};
use kampus_files::{FileId, Files};
use kampus_identity::{FixedPolicies, Identity, MemoryCourier, Notice, PasswordCost, SecretKey};
use kampus_module::{Module, Modules, ServiceContext};
use kampus_questions::settings::files::CONTENT_AREA;
use kampus_questions::{NewQuestion, Question, QuestionFields, QuestionFilter, QuestionId, Questions};
use kampus_settings::Settings;
use serde_json::json;
use uuid::Uuid;

/// The password of every account of these tests.
const PASSWORD: &str = "a-long-and-quiet-river";

/// The modules of the campus, with two types of question.
static MODULES: &[&Module] = &[
    &kampus_events::MODULE,
    &kampus_tasks::MODULE,
    &kampus_access::MODULE,
    &kampus_identity::MODULE,
    &kampus_settings::MODULE,
    &kampus_files::MODULE,
    &kampus_customise::MODULE,
    &kampus_users::MODULE,
    &kampus_courses::MODULE,
    &kampus_activities::MODULE,
    &kampus_questions::MODULE,
    &kampus_question_multiple_choice::MODULE,
    &kampus_question_short_answer::MODULE,
];

/// A campus with a category and two courses, their people and the service.
pub(crate) struct World {
    /// The service.
    pub(crate) questions: Questions,
    /// Access.
    pub(crate) access: Access,
    /// Identity.
    identity: Identity,
    /// The notices identity sent.
    courier: Arc<MemoryCourier>,
    /// Files.
    pub(crate) files: Files,
    /// The services.
    pub(crate) services: ServiceContext,
    /// The database.
    pub(crate) db: Database,
    /// The campus.
    pub(crate) campus: ScopeId,
    /// The category of the courses.
    pub(crate) category: Category,
    /// The course.
    pub(crate) course: Course,
    /// Another course of the category.
    pub(crate) other: Course,
    /// The administrator.
    pub(crate) admin: Actor,
    /// A teacher of the course.
    pub(crate) teacher: Actor,
    /// Somebody who learns in the course.
    pub(crate) learner: Actor,
    /// Keeps the store.
    _store: tempfile::TempDir,
}

/// Builds the world.
#[allow(clippy::too_many_lines, reason = "one installation written top to bottom")]
pub(crate) async fn world() -> World {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("w{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    let modules = MODULES;
    let schemas: Vec<_> = modules.iter().map(|m| m.schema()).collect();
    Upgrader::new(&db, &schemas, "0.1.0").apply(true).await.unwrap();
    let clock = Arc::new(SystemClock);
    let access = Access::new(db.clone(), clock.clone());
    access.sync_modules(modules).await.unwrap();
    kampus_events::Events::new(db.clone())
        .sync_declarations(modules)
        .await
        .unwrap();
    kampus_tasks::Tasks::new(db.clone())
        .sync_declarations(modules, kampus_common::Clock::now(&SystemClock))
        .await
        .unwrap();
    let settings = Settings::new(db.clone(), access.clone());
    settings.sync_declarations(modules).await.unwrap();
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
    files.sync_declarations(modules).await.unwrap();
    let courses = Courses::new(db.clone(), access.clone(), clock.clone(), Arc::new(CampusMembers));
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
    let services = ServiceContext::default()
        .with(db.clone())
        .with(access.clone())
        .with(settings)
        .with(files.clone())
        .with(courses.clone())
        .with(identity.clone())
        .with(Modules::new(MODULES));
    let questions = Questions::new(&services).unwrap();
    let services = services.with(questions.clone());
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
    let fields = |short: &str, full: &str| CourseFields {
        short_name: short.to_owned(),
        full_name: full.to_owned(),
        code: None,
        summary: None,
        layout: None,
        language_code: None,
        starts_at: None,
        ends_at: None,
        visibility: Visibility::Shown,
    };
    let course = courses
        .create_course(&admin, category.id, fields("PHY101", "Physics I"), Place::Last)
        .await
        .unwrap();
    let other = courses
        .create_course(&admin, category.id, fields("PHY102", "Physics II"), Place::Last)
        .await
        .unwrap();
    let mut world = World {
        questions,
        access,
        identity,
        courier,
        files,
        services,
        db,
        campus,
        category,
        course,
        other,
        teacher: admin,
        learner: admin,
        admin,
        _store: store,
    };
    world.teacher = world.with_role("teacher").await;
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

    /// Drops the installation.
    pub(crate) async fn drop(self) {
        for module in [
            "questions",
            "activities",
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

/// A multiple choice whose first option is right, with some text.
pub(crate) fn choice(text: &str) -> QuestionFields {
    let option = |id: u128, text: &str, part: &str| json!({ "id": Uuid::from_u128(id), "text": text, "part": part, "feedback": "" });
    QuestionFields {
        name: String::new(),
        text: text.to_owned(),
        mark: "1".parse().unwrap(),
        feedback: String::new(),
        definition: json!({ "options": [option(1, "<p>Newton</p>", "1"), option(2, "<p>Kepler</p>", "0")] }),
        tags: Vec::new(),
        ready: true,
    }
}

impl World {
    /// Adds a multiple choice to a bank.
    pub(crate) async fn add(&self, scope: ScopeId, fields: QuestionFields, folder: Option<Uuid>) -> Question {
        let new = NewQuestion {
            kind: "question_multiple_choice".to_owned(),
            folder,
            question: fields,
        };
        self.questions
            .add_question(&self.admin, scope, new)
            .await
            .unwrap()
    }

    /// The names of the questions a filter finds, as somebody reads them.
    pub(crate) async fn names(&self, actor: &Actor, scope: ScopeId, filter: QuestionFilter) -> Vec<String> {
        let page = self
            .questions
            .questions(actor, scope, &filter, &PageRequest::default())
            .await;
        page.unwrap().items.into_iter().map(|q| q.name).collect()
    }

    /// Sends a file for the text of a question of a course.
    pub(crate) async fn upload(&self, actor: &Actor, scope: ScopeId, content: &'static [u8]) -> Uuid {
        let size = i64::try_from(content.len()).unwrap();
        let area = (CONTENT_AREA, scope);
        let upload = self
            .files
            .open_upload(actor, area, "orbit.txt", size, None)
            .await
            .unwrap();
        let content = bytes::Bytes::from_static(content);
        self.files.send_upload(actor, upload.id, content).await.unwrap();
        self.files
            .complete_upload(actor, upload.id)
            .await
            .unwrap()
            .id
            .as_uuid()
    }

    /// Whether somebody may read a file.
    pub(crate) async fn reads(&self, actor: &Actor, file: Uuid) -> bool {
        self.files
            .file(actor, FileId::from_uuid(file), &self.services)
            .await
            .is_ok()
    }

    /// The rows of a table of the module.
    pub(crate) async fn count(&self, table: &str) -> i64 {
        let schema = self.db.prefix().schema("questions");
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select count(*) from {schema}.{table}"
        )))
        .fetch_one(self.db.pool())
        .await
        .unwrap()
    }
}

impl World {
    /// Notes that an activity asks a question, without there being one: its row alone keeps the question.
    pub(crate) async fn asks(&self, question: QuestionId, activity: Uuid) {
        let mut tx = self.db.pool().begin().await.unwrap();
        let schema = self.db.prefix().schema("questions");
        for statement in [
            "set local session_replication_role = replica".to_owned(),
            format!(
                "insert into {schema}.question_use (question_id, course_module_id) values ('{question}', '{activity}')"
            ),
        ] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(statement))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        tx.commit().await.unwrap();
    }
}
