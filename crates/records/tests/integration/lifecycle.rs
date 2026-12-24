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
// @package   kampus-records
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! The grades a type declares: their records are added with the course module, follow it, go with its copy without any
//! grade, start again with it, and are taken out and brought in.

use kampus_activities::{Activities, Module, ModuleFields};
use kampus_courses::{Place, Visibility};
use kampus_module::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, GradeItemDeclaration, Identities, ServiceContext,
    ValueKind, feature,
};
use kampus_records::{GradeWrite, Record, RecordFields, RecordId};
use rust_decimal::Decimal;
use serde_json::json;

use crate::world::{World, who, world};

/// A setting with a number.
const fn number(key: &'static str, default: i64) -> ActivitySetting {
    ActivitySetting {
        key,
        kind: ValueKind::Decimal {
            min: 0,
            max: 100,
            default,
        },
    }
}

/// A module whose activities give two grades.
static ESSAYS: kampus_module::Module = kampus_module::Module {
    name: "essay",
    strings: &[
        ("en", r#"{ "essay.review.grade": "Review" }"#),
        ("es", r#"{ "essay.review.grade": "Revisión" }"#),
    ],
    activity_types: &[ActivityTypeDeclaration {
        code: "essay.essay",
        kind: ActivityKind::Activity,
        summary: "An essay that others review",
        icon: "edit",
        features: &[feature::COPY, feature::GRADING],
        settings: &[number("max", 10), number("pass", 5), number("review_max", 0)],
        grades: &[
            GradeItemDeclaration {
                number: 0,
                name: None,
                max: "max",
                pass: Some("pass"),
            },
            GradeItemDeclaration {
                number: 1,
                name: Some("essay.review.grade"),
                max: "review_max",
                pass: None,
            },
        ],
        ..ActivityTypeDeclaration::EMPTY
    }],
    ..kampus_module::Module::EMPTY
};

/// The modules of these tests.
static MODULES: &[&kampus_module::Module] = &[&kampus_activities::MODULE, &ESSAYS, &kampus_records::MODULE];

/// The activities with the essay, and the services its grades need.
async fn essays(w: &World) -> (Activities, ServiceContext) {
    let activities = w.activities.clone().with_modules(MODULES);
    activities.sync_declarations(MODULES).await.unwrap();
    let services = ServiceContext::default()
        .with(activities.clone())
        .with(w.records.clone());
    (activities, services)
}

/// The fields of an essay graded out of a maximum, with a grade for the review out of another.
fn essay(title: &str, max: i64, review: i64) -> ModuleFields {
    ModuleFields {
        title: title.to_owned(),
        on_course_page: true,
        visibility: Visibility::Shown,
        settings: std::collections::BTreeMap::from([
            ("max".to_owned(), json!(max)),
            ("review_max".to_owned(), json!(review)),
        ]),
    }
}

/// A grade for a learner.
fn grade(w: &World, raw: i64) -> GradeWrite {
    GradeWrite {
        account: who(&w.lea),
        raw: Some(Decimal::from(raw)),
        text: None,
        feedback: Some("Well argued".to_owned()),
    }
}

impl World {
    /// Adds an essay to the course.
    async fn essay(
        &self,
        (activities, services): &(Activities, ServiceContext),
        fields: ModuleFields,
    ) -> Module {
        let section = self
            .courses
            .sections(&self.admin, self.course.id)
            .await
            .unwrap()
            .remove(0);
        activities
            .create_module(
                &self.admin,
                section.id,
                "essay.essay",
                fields,
                Place::Last,
                services,
            )
            .await
            .unwrap()
    }

    /// Grades the learner on the first grade of an essay.
    async fn graded(&self, module: &Module, raw: i64) {
        let mut tx = self.db.begin().await.unwrap();
        self.records
            .submit_activity_grades_in(&mut tx, module.id, 0, &[grade(self, raw)])
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    /// The records of a course module, in the order of their numbers.
    async fn items(&self, module: &Module) -> Vec<Record> {
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select id from {}.record where course_module_id = $1 order by item_number",
            self.db.prefix().schema("records")
        )))
        .bind(module.id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .unwrap();
        let mut found = Vec::new();
        for id in ids {
            found.push(
                self.records
                    .record(&self.admin, RecordId::from_uuid(id))
                    .await
                    .unwrap(),
            );
        }
        found
    }

    /// The grade of the learner on a record.
    async fn mark(&self, record: &Record) -> Option<Decimal> {
        let shares = self
            .records
            .grade_shares(record.id, &[who(&self.lea)])
            .await
            .unwrap();
        shares.get(&who(&self.lea)).copied()
    }
}

#[tokio::test]
async fn the_records_of_a_course_module_follow_its_title_and_its_highest_grades() {
    let w = world().await;
    let site = essays(&w).await;
    let made = w.essay(&site, essay("Essay", 10, 0)).await;
    let items = w.items(&made).await;
    assert_eq!(items.len(), 1, "a grade out of nothing has no record");
    assert_eq!(
        (items[0].title.as_str(), items[0].max, items[0].pass_grade),
        ("Essay", Decimal::from(10), Some(Decimal::from(5)))
    );

    let (activities, services) = &site;
    let change = async |fields: ModuleFields| {
        activities
            .update_module(&w.admin, made.id, fields, None, services)
            .await
    };
    change(essay("Long essay", 20, 5)).await.unwrap();
    let items = w.items(&made).await;
    let told: Vec<(&str, Decimal)> = items.iter().map(|r| (r.title.as_str(), r.max)).collect();
    assert_eq!(
        told,
        [
            ("Long essay", Decimal::from(20)),
            ("Long essay (Review)", Decimal::from(5))
        ]
    );

    change(essay("Long essay", 20, 0)).await.unwrap();
    assert_eq!(w.items(&made).await.len(), 1, "a grade it no longer gives leaves");
    w.graded(&made, 15).await;
    let refused = change(essay("Long essay", 0, 0)).await.unwrap_err();
    assert_eq!(refused.code(), "records.record_has_grades");
    w.drop().await;
}

#[tokio::test]
async fn a_copy_has_the_records_without_grades_and_a_reset_leaves_them_so() {
    let w = world().await;
    let site = essays(&w).await;
    let (activities, services) = &site;
    let made = w.essay(&site, essay("Essay", 10, 0)).await;
    let record = w.items(&made).await.remove(0);
    let weighted = RecordFields {
        weight: Decimal::from(3),
        ..RecordFields::new("Essay", Decimal::from(10))
    };
    w.records
        .update_record(&w.admin, record.id, weighted, None)
        .await
        .unwrap();
    w.graded(&made, 7).await;
    let copy = activities
        .copy_module(&w.admin, made.id, made.section, Place::Last, services)
        .await
        .unwrap();
    let copied = w.items(&copy).await.remove(0);
    assert_eq!(copied.weight, Decimal::from(3), "what a teacher set goes with it");
    assert_eq!(w.mark(&copied).await, None);
    assert_eq!(w.mark(&record).await, Some(Decimal::from(70)));

    w.records
        .set_record_locked(&w.admin, record.id, true)
        .await
        .unwrap();
    let locked = activities
        .reset_module(&w.admin, made.id, services)
        .await
        .unwrap_err();
    assert_eq!(locked.code(), "records.locked");
    w.records
        .set_record_locked(&w.admin, record.id, false)
        .await
        .unwrap();
    activities
        .reset_module(&w.admin, made.id, services)
        .await
        .unwrap();
    assert_eq!(w.mark(&record).await, None);
    assert_eq!(w.items(&made).await[0].weight, Decimal::from(3));
    w.drop().await;
}

#[tokio::test]
async fn grades_come_back_with_the_people_who_are_here() {
    let w = world().await;
    let site = essays(&w).await;
    let (activities, services) = &site;
    let made = w.essay(&site, essay("Essay", 10, 0)).await;
    w.graded(&made, 7).await;
    let lea = who(&w.lea).as_uuid();
    for (people, known, expected) in [
        (true, true, Some(Decimal::from(70))),
        (true, false, None),
        (false, true, None),
    ] {
        let out = activities
            .export_module(&w.admin, made.id, services)
            .await
            .unwrap();
        let mut here = Identities::default();
        if known {
            here.insert(Identities::ACCOUNT, lea, lea);
        }
        let back = activities
            .import_module(&w.admin, (made.section, Place::Last), &out, &mut here, services)
            .await
            .unwrap();
        let mut after = None;
        while people {
            let part = activities
                .export_people(&w.admin, made.id, after.as_ref(), services)
                .await
                .unwrap();
            activities
                .import_people(&w.admin, back.id, &part, &mut here, services)
                .await
                .unwrap();
            after = part.next;
            if after.is_none() {
                break;
            }
        }
        let record = w.items(&back).await.remove(0);
        assert_eq!(w.mark(&record).await, expected, "{people} {known}");
    }
    w.drop().await;
}
