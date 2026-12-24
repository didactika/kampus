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
// ------------------------------------------------------------------------------

//! Scales and letter sets: defined in a scope and available below it, versioned, used by records that grade
//! with items, and turned into letters for display.

use kampus_common::ErrorKind;
use kampus_db::Upgrader;
use kampus_records::{Band, GradeType, GradeWrite, RecordFields, ScaleFields, Source};
use rust_decimal::Decimal;

use crate::world::{INSTALLED, database, discard, scale_of, who, world};

/// A band from a percentage and a letter.
fn band(percent: i64, letter: &str) -> Band {
    Band {
        min_percent: Decimal::from(percent),
        letter: letter.to_owned(),
    }
}

#[tokio::test]
async fn a_scale_has_versions_and_the_nearest_definition_wins() {
    let w = world().await;
    let campus = w.course.campus;
    let first = w
        .records
        .define_scale(
            &w.admin,
            campus,
            scale_of("quality", &["Poor", "Fair", "Good", "Excellent"]),
        )
        .await
        .unwrap();
    assert_eq!(first.version, 1);
    let second = w
        .records
        .define_scale(
            &w.admin,
            campus,
            scale_of("quality", &["Poor", "Good", "Excellent"]),
        )
        .await
        .unwrap();
    assert_eq!(second.version, 2);
    let available = w.records.scales_of_course(&w.lea, w.course.id).await.unwrap();
    assert_eq!(available.len(), 1);
    assert_eq!(available[0].id, second.id, "only the latest version is offered");

    let own = w
        .records
        .define_scale(&w.admin, w.course.scope, scale_of("quality", &["No", "Yes"]))
        .await
        .unwrap();
    assert_eq!(own.version, 1, "versions count per scope");
    let available = w.records.scales_in(&w.admin, w.course.scope).await.unwrap();
    assert_eq!(available.len(), 1);
    assert_eq!(
        available[0].id, own.id,
        "the course definition hides the campus one"
    );
    assert_eq!(
        w.records.scales_in(&w.admin, campus).await.unwrap()[0].id,
        second.id
    );

    for bad in [&["Only"][..], &["a", "a"], &["a", ""]] {
        let invalid = w
            .records
            .define_scale(&w.admin, campus, scale_of("bad", bad))
            .await
            .unwrap_err();
        assert_eq!(invalid.code(), "records.scale_invalid");
    }
    let wrong_code = w
        .records
        .define_scale(&w.admin, campus, scale_of("Not Valid", &["a", "b"]))
        .await
        .unwrap_err();
    assert_eq!(wrong_code.kind(), ErrorKind::Validation);
    let denied = w
        .records
        .define_scale(&w.lea, campus, scale_of("mine", &["a", "b"]))
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    w.drop().await;
}

#[tokio::test]
async fn a_record_graded_with_a_scale_takes_its_items_as_range_and_keeps_its_version() {
    let w = world().await;
    let scale = w
        .records
        .define_scale(
            &w.admin,
            w.course.campus,
            scale_of("quality", &["Poor", "Fair", "Good", "Excellent"]),
        )
        .await
        .unwrap();
    let mut fields = RecordFields::new("Presentation", Decimal::from(100));
    fields.grade_type = GradeType::Scale;
    fields.scale = Some(scale.id);
    let record = w
        .records
        .define_record(&w.admin, w.course.id, None, fields)
        .await
        .unwrap();
    assert_eq!((record.min, record.max), (Decimal::ONE, Decimal::from(4)));
    assert_eq!(record.scale, Some(scale.id));

    let write = |raw: &str| GradeWrite {
        account: who(&w.lea),
        raw: Some(raw.parse().unwrap()),
        text: None,
        feedback: None,
    };
    let set = w
        .records
        .set_grades(&w.admin, record.id, vec![write("3")], Source::Teacher)
        .await
        .unwrap();
    assert_eq!(set[0].grade.final_value, Some(Decimal::from(3)));
    for raw in ["2.5", "5", "0"] {
        let invalid = w
            .records
            .set_grades(&w.admin, record.id, vec![write(raw)], Source::Teacher)
            .await
            .unwrap_err();
        assert_eq!(invalid.kind(), ErrorKind::Validation, "{raw} is not an item");
    }

    w.records
        .define_scale(&w.admin, w.course.campus, scale_of("quality", &["No", "Yes"]))
        .await
        .unwrap();
    let tree = w.records.tree(&w.lea, w.course.id).await.unwrap();
    assert_eq!(
        tree.scales
            .iter()
            .map(|s| (s.version, s.items.len()))
            .collect::<Vec<_>>(),
        [(1, 4)],
        "the records of the course come with the items they grade with"
    );
    let again = w.records.record(&w.admin, record.id).await.unwrap();
    assert_eq!(
        (again.scale, again.max),
        (Some(scale.id), Decimal::from(4)),
        "a new version changes nothing"
    );

    let mut plain = RecordFields::new("Plain", Decimal::TEN);
    plain.scale = Some(scale.id);
    assert_eq!(
        w.records
            .define_record(&w.admin, w.course.id, None, plain)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation,
        "only a scale record has a scale"
    );
    let mut missing = RecordFields::new("Missing", Decimal::TEN);
    missing.grade_type = GradeType::Scale;
    assert_eq!(
        w.records
            .define_record(&w.admin, w.course.id, None, missing)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    w.drop().await;
}

#[tokio::test]
async fn letters_follow_the_nearest_set_and_the_percentage_picks_the_band() {
    let w = world().await;
    assert_eq!(
        w.records
            .letter_for_course(w.course.id, Decimal::from(95))
            .await
            .unwrap(),
        None
    );
    let campus = w
        .records
        .define_letters(
            &w.admin,
            w.course.campus,
            vec![band(0, "F"), band(60, "D"), band(90, "A"), band(75, "B")],
        )
        .await
        .unwrap();
    assert_eq!(campus.bands[0].letter, "A", "from the highest percentage down");
    assert_eq!(
        w.records
            .letter_for_course(w.course.id, Decimal::from(95))
            .await
            .unwrap()
            .as_deref(),
        Some("A")
    );
    assert_eq!(
        w.records
            .letter_for_course(w.course.id, Decimal::from(80))
            .await
            .unwrap()
            .as_deref(),
        Some("B")
    );

    w.records
        .define_letters(&w.admin, w.course.scope, vec![band(0, "Fail"), band(50, "Pass")])
        .await
        .unwrap();
    assert_eq!(
        w.records
            .letter_for_course(w.course.id, Decimal::from(95))
            .await
            .unwrap()
            .as_deref(),
        Some("Pass"),
        "the course set hides the campus one"
    );
    let shown = w
        .records
        .letters_of_course(&w.lea, w.course.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(shown.scope, w.course.scope);
    let again = w
        .records
        .define_letters(&w.admin, w.course.scope, vec![band(0, "N"), band(70, "Y")])
        .await
        .unwrap();
    assert_eq!(again.version, 2);

    for bad in [
        vec![],
        vec![band(10, "A")],
        vec![band(0, "A"), band(0, "B")],
        vec![band(0, "A"), band(101, "B")],
    ] {
        let invalid = w
            .records
            .define_letters(&w.admin, w.course.scope, bad)
            .await
            .unwrap_err();
        assert_eq!(invalid.code(), "records.letters_invalid");
    }
    assert_eq!(
        w.records
            .define_letters(&w.lea, w.course.scope, vec![band(0, "A")])
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    w.drop().await;
}

#[tokio::test]
async fn a_scope_withdraws_its_scales_and_letters_and_those_above_apply_again() {
    let w = world().await;
    let (campus, course) = (w.course.campus, w.course.scope);
    for (scope, list) in [(campus, ["Poor", "Good"]), (course, ["No", "Yes"])] {
        w.records
            .define_scale(&w.admin, scope, scale_of("quality", &list))
            .await
            .unwrap();
        w.records
            .define_letters(&w.admin, scope, vec![band(0, list[0]), band(50, list[1])])
            .await
            .unwrap();
    }
    let offered = async || w.records.scales_of_course(&w.lea, w.course.id).await.unwrap();
    let own = offered().await.remove(0);
    let mut fields = RecordFields::new("Presentation", Decimal::TEN);
    fields.grade_type = GradeType::Scale;
    fields.scale = Some(own.id);
    w.records
        .define_record(&w.admin, w.course.id, None, fields)
        .await
        .unwrap();
    let denied = w
        .records
        .withdraw_scale(&w.lea, course, "quality")
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);

    w.records
        .withdraw_scale(&w.admin, course, "quality")
        .await
        .unwrap();
    assert_eq!(offered().await[0].scope, campus);
    let tree = w.records.tree(&w.lea, w.course.id).await.unwrap();
    assert_eq!(tree.scales, [own], "what was graded with it keeps it");
    assert_eq!(
        w.records
            .withdraw_scale(&w.admin, course, "quality")
            .await
            .unwrap_err()
            .code(),
        "records.scale_not_found"
    );
    let again = w
        .records
        .define_scale(&w.admin, course, scale_of("quality", &["Never", "Always"]))
        .await
        .unwrap();
    assert_eq!(again.version, 2);

    w.records.remove_letters(&w.admin, course).await.unwrap();
    let letters = w.records.letters_of_course(&w.lea, w.course.id).await.unwrap();
    assert_eq!(letters.unwrap().scope, campus);
    assert_eq!(
        w.records
            .remove_letters(&w.admin, course)
            .await
            .unwrap_err()
            .code(),
        "records.letters_not_found"
    );
    w.drop().await;
}

#[tokio::test]
async fn versions_defined_at_once_are_numbered_one_after_another() {
    let w = world().await;
    let define = |n: usize| {
        w.records.define_scale(
            &w.admin,
            w.course.scope,
            scale_of("quality", &["No", &format!("Yes {n}")]),
        )
    };
    let made = tokio::join!(define(1), define(2), define(3));
    let mut versions = [made.0.unwrap(), made.1.unwrap(), made.2.unwrap()].map(|s| s.version);
    versions.sort_unstable();
    assert_eq!(versions, [1, 2, 3]);
    w.drop().await;
}

/// A scale without a code, so the server gives it one.
fn new_scale(name: &str) -> ScaleFields {
    ScaleFields {
        code: None,
        ..scale_named(name)
    }
}

/// A scale of code `quality` with a name.
fn scale_named(name: &str) -> ScaleFields {
    ScaleFields {
        name: name.to_owned(),
        ..scale_of("quality", &["No", "Yes"])
    }
}

#[tokio::test]
async fn a_scale_is_read_by_its_name_and_a_new_one_gets_a_code_of_its_own() {
    let w = world().await;
    let (campus, course) = (w.course.campus, w.course.scope);
    let define = async |scope, fields| w.records.define_scale(&w.admin, scope, fields).await;
    let first = define(campus, new_scale("  Calidad de la exposición "))
        .await
        .unwrap();
    assert_eq!(first.name, "Calidad de la exposición");
    assert_eq!(first.code, "calidad_de_la_exposicion");
    assert_eq!(first.version, 1);

    let twin = define(course, new_scale("Calidad de la exposición"))
        .await
        .unwrap();
    assert_eq!(
        twin.code, "calidad_de_la_exposicion_2",
        "a new scale hides none of those above"
    );
    let renamed = ScaleFields {
        code: Some(first.code.clone()),
        ..scale_named("Aprovechamiento")
    };
    let renamed = define(campus, renamed).await.unwrap();
    assert_eq!((renamed.version, renamed.name.as_str()), (2, "Aprovechamiento"));
    let offered = w.records.scales_in(&w.admin, course).await.unwrap();
    assert_eq!(
        offered.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
        ["Aprovechamiento", "Calidad de la exposición"],
        "in the order of their names"
    );

    w.records
        .withdraw_scale(&w.admin, course, &twin.code)
        .await
        .unwrap();
    let after = define(course, new_scale("Calidad de la exposición"))
        .await
        .unwrap();
    assert_eq!(
        after.code, "calidad_de_la_exposicion_3",
        "the code of a withdrawn scale is not given again"
    );
    let long = "x".repeat(60);
    let codes = [
        define(course, new_scale(&long)).await.unwrap().code,
        define(course, new_scale(&long)).await.unwrap().code,
        define(course, new_scale("評価")).await.unwrap().code,
    ];
    assert_eq!(
        codes,
        [
            "x".repeat(40),
            format!("{}_2", "x".repeat(38)),
            "scale".to_owned()
        ]
    );

    for name in ["", "   ", &"x".repeat(61)] {
        let refused = define(course, new_scale(name)).await.unwrap_err();
        assert_eq!(refused.code(), "records.scale_invalid");
        assert_eq!(refused.fields()[0].field, "name", "{name}");
    }
    w.drop().await;
}

#[tokio::test]
async fn scales_from_before_names_read_by_their_code_in_words() {
    let db = database().await;
    let mut schemas: Vec<_> = INSTALLED.iter().map(|m| m.schema()).collect();
    let records = schemas.iter().position(|s| s.module == "records").unwrap();
    let every = schemas[records].steps;
    schemas[records].steps = &every[..7];
    Upgrader::new(&db, &schemas, "0.1.0").apply(true).await.unwrap();
    kampus_events::Events::new(db.clone())
        .sync_declarations(&INSTALLED)
        .await
        .unwrap();
    let access = kampus_access::Access::new(db.clone(), std::sync::Arc::new(kampus_common::SystemClock));
    let platform = access.create_platform().await.unwrap();
    let table = format!("{}.\"scale\"", db.prefix().schema("records"));
    for code in ["oral_quality", "_", "b2"] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "insert into {table} (id, scope_id, code, version, items) values ($1, $2, $3, 1, array['No', 'Yes'])"
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(platform.as_uuid())
        .bind(code)
        .execute(db.pool())
        .await
        .unwrap();
    }
    schemas[records].steps = every;
    Upgrader::new(&db, &schemas, "0.1.0").apply(false).await.unwrap();
    let names: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select name from {table} order by code collate \"C\""
    )))
    .fetch_all(db.pool())
    .await
    .unwrap();
    assert_eq!(names, ["_", "B2", "Oral quality"]);
    discard(db).await;
}
