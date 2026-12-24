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

//! What a change does to the grades people have already: a hidden grade stays hidden behind the formulas that read it,
//! new settings of a record are applied to its grades, what is locked stays, feedback is kept on its own, records move
//! between categories, and the recalculation never blocks who grades meanwhile.

use kampus_access::Actor;
use kampus_common::{ErrorKind, Timestamp};
use kampus_courses::Place;
use kampus_db::schema::Change;
use kampus_records::{CategoryFields, GradeType, GradeWrite, Method, Record, RecordFields, RecordId, Source};
use rust_decimal::Decimal;

use crate::world::{World, scale_of, who, world};

/// A manual record of the course with a maximum.
async fn item(w: &World, title: &str, max: i64) -> Record {
    let fields = RecordFields::new(title, Decimal::from(max));
    w.records
        .define_record(&w.admin, w.course.id, None, fields)
        .await
        .unwrap()
}

/// A grade for a person.
fn write(person: &Actor, raw: i64, feedback: Option<&str>) -> GradeWrite {
    GradeWrite {
        account: who(person),
        raw: Some(Decimal::from(raw)),
        text: None,
        feedback: feedback.map(str::to_owned),
    }
}

/// Gives a person a grade.
async fn grade(w: &World, record: RecordId, person: &Actor, raw: i64) {
    w.records
        .set_grades(&w.admin, record, vec![write(person, raw, None)], Source::Teacher)
        .await
        .unwrap();
}

/// Runs the queue until nothing is left.
async fn run_queue(w: &World) {
    while w.records.recalculate().await.unwrap().people > 0 {}
}

/// What a person has on a record, as someone sees it.
async fn seen(w: &World, viewer: &Actor, person: &Actor, record: RecordId) -> Option<Decimal> {
    w.records
        .grades_for(viewer, w.course.id, who(person))
        .await
        .unwrap()
        .into_iter()
        .find(|g| g.record == record)
        .and_then(|g| g.final_value)
}

/// The total of the course.
async fn course_total(w: &World) -> Record {
    let tree = w.records.tree(&w.admin, w.course.id).await.unwrap();
    let total = tree.records.into_iter().find(|r| r.category.is_none());
    total.unwrap()
}

#[tokio::test]
async fn a_hidden_grade_does_not_show_through_the_formulas_that_read_it() {
    let w = world().await;
    let exam = item(&w, "Exam", 10).await;
    let essay = item(&w, "Essay", 10).await;
    let mark = item(&w, "Mark", 10).await;
    let curved = item(&w, "Curved", 10).await;
    for (record, expression) in [
        (mark.id, format!("[[{}]]", exam.id)),
        (curved.id, format!("[[{}]] + 1", mark.id)),
    ] {
        w.records
            .set_formula(&w.admin, record, &expression)
            .await
            .unwrap();
    }
    for person in [&w.lea, &w.max] {
        grade(&w, exam.id, person, 7).await;
        grade(&w, essay.id, person, 9).await;
    }
    run_queue(&w).await;
    assert_eq!(seen(&w, &w.lea, &w.lea, mark.id).await, Some(Decimal::from(7)));

    let later = Timestamp::parse_rfc3339("2099-01-01T00:00:00Z").unwrap();
    w.records
        .set_grade_hidden(&w.admin, exam.id, who(&w.lea), Some(later))
        .await
        .unwrap();
    let total = course_total(&w).await.id;
    for record in [exam.id, mark.id, curved.id, total] {
        assert_eq!(seen(&w, &w.lea, &w.lea, record).await, None);
        assert!(seen(&w, &w.admin, &w.lea, record).await.is_some());
        assert!(
            seen(&w, &w.max, &w.max, record).await.is_some(),
            "his is not hidden"
        );
    }
    assert_eq!(seen(&w, &w.lea, &w.lea, essay.id).await, Some(Decimal::from(9)));

    let mut hidden = RecordFields::new("Exam", Decimal::TEN);
    hidden.hidden_until = Some(later);
    w.records
        .update_record(&w.admin, exam.id, hidden, None)
        .await
        .unwrap();
    assert_eq!(
        seen(&w, &w.max, &w.max, curved.id).await,
        None,
        "nor one computed from a hidden record"
    );
    w.drop().await;
}

#[tokio::test]
async fn new_settings_of_a_record_are_applied_to_the_grades_it_has() {
    let w = world().await;
    let quiz = item(&w, "Quiz", 10).await;
    grade(&w, quiz.id, &w.lea, 6).await;
    grade(&w, quiz.id, &w.max, 9).await;
    w.records
        .override_grade(&w.admin, quiz.id, who(&w.max), Decimal::from(4), None)
        .await
        .unwrap();
    let mut fields = RecordFields::new("Quiz", Decimal::from(8));
    fields.multiplier = Decimal::new(15, 1);
    w.records
        .update_record(&w.admin, quiz.id, fields.clone(), None)
        .await
        .unwrap();
    assert_eq!(
        seen(&w, &w.admin, &w.lea, quiz.id).await,
        Some(Decimal::from(8)),
        "nine, kept inside the new range"
    );
    assert_eq!(
        seen(&w, &w.admin, &w.max, quiz.id).await,
        Some(Decimal::from(4)),
        "an override stays"
    );
    run_queue(&w).await;
    let total = course_total(&w).await;
    assert_eq!(total.max, Decimal::from(8));
    assert_eq!(seen(&w, &w.admin, &w.lea, total.id).await, Some(Decimal::from(8)));

    fields.grade_type = GradeType::Text;
    let refused = w
        .records
        .update_record(&w.admin, quiz.id, fields, None)
        .await
        .unwrap_err();
    assert_eq!(
        refused.code(),
        "records.record_graded",
        "a number does not become a text"
    );
    w.drop().await;
}

#[tokio::test]
async fn an_activity_that_changes_its_range_changes_what_counts_of_its_grades() {
    let w = world().await;
    let page = w.page("Quiz").await;
    let declare = |max: i64| {
        let fields = RecordFields::new("Quiz", Decimal::from(max));
        w.records.declare_activity_record(page.id, 0, fields)
    };
    let quiz = declare(10).await.unwrap();
    grade(&w, quiz.id, &w.lea, 9).await;
    assert_eq!(
        declare(10).await.unwrap().version,
        quiz.version,
        "the same again changes nothing"
    );
    declare(5).await.unwrap();
    assert_eq!(seen(&w, &w.admin, &w.lea, quiz.id).await, Some(Decimal::from(5)));
    w.drop().await;
}

#[tokio::test]
async fn a_locked_total_stays_as_it_was() {
    let w = world().await;
    let quiz = item(&w, "Quiz", 10).await;
    let total = course_total(&w).await.id;
    grade(&w, quiz.id, &w.lea, 6).await;
    grade(&w, quiz.id, &w.max, 6).await;
    run_queue(&w).await;
    w.records
        .set_grade_locked(&w.admin, total, who(&w.lea), true)
        .await
        .unwrap();
    grade(&w, quiz.id, &w.lea, 9).await;
    grade(&w, quiz.id, &w.max, 9).await;
    run_queue(&w).await;
    assert_eq!(seen(&w, &w.admin, &w.lea, total).await, Some(Decimal::from(6)));
    assert_eq!(seen(&w, &w.admin, &w.max, total).await, Some(Decimal::from(9)));
    let excluded = w
        .records
        .set_grade_excluded(&w.admin, total, who(&w.lea), true)
        .await
        .unwrap_err();
    assert_eq!(excluded.code(), "records.locked");

    w.records
        .set_grade_locked(&w.admin, total, who(&w.lea), false)
        .await
        .unwrap();
    grade(&w, quiz.id, &w.lea, 8).await;
    run_queue(&w).await;
    assert_eq!(seen(&w, &w.admin, &w.lea, total).await, Some(Decimal::from(8)));
    w.drop().await;
}

#[tokio::test]
async fn what_a_teacher_says_later_about_the_same_grade_is_kept() {
    let w = world().await;
    let quiz = item(&w, "Quiz", 10).await;
    let say = async |feedback: Option<&str>| {
        let writes = vec![write(&w.lea, 6, feedback)];
        w.records
            .set_grades(&w.admin, quiz.id, writes, Source::Teacher)
            .await
            .unwrap()[0]
            .changed
    };
    assert!(say(None).await);
    assert!(say(Some("Check question 3")).await);
    assert!(!say(Some("Check question 3")).await, "said already");
    assert!(!say(None).await, "saying nothing takes nothing back");
    let detail = w
        .records
        .grade_detail(&w.lea, quiz.id, who(&w.lea))
        .await
        .unwrap();
    let said: Vec<Option<&str>> = detail.entries.iter().map(|e| e.feedback.as_deref()).collect();
    assert_eq!(said, [None, Some("Check question 3")]);
    w.drop().await;
}

/// Runs SQL on the entries of the grades.
async fn on_entries(w: &World, text: &str) {
    let schema = w.db.prefix().schema("records").clone();
    sqlx::raw_sql(sqlx::AssertSqlSafe(text.replace("{schema}", &schema)))
        .execute(w.db.pool())
        .await
        .unwrap();
}

/// What was said of the grade of a person, in its order.
async fn said(w: &World, record: RecordId) -> Vec<Option<String>> {
    let detail = w.records.grade_detail(&w.lea, record, who(&w.lea)).await.unwrap();
    detail.entries.into_iter().map(|e| e.feedback).collect()
}

#[tokio::test]
async fn the_last_word_on_a_grade_is_the_one_said_last_when_the_clock_is_set_back() {
    let w = world().await;
    let quiz = item(&w, "Quiz", 10).await;
    let say = async |feedback: &str| {
        let writes = vec![write(&w.lea, 6, Some(feedback))];
        let changes = w
            .records
            .set_grades(&w.admin, quiz.id, writes, Source::Teacher)
            .await
            .unwrap();
        changes[0].changed
    };
    assert!(say("Good").await);
    on_entries(
        &w,
        "update {schema}.\"entry\" set \"at\" = \"at\" + interval '1 hour'",
    )
    .await;
    assert!(say("Very good").await);
    assert!(!say("Very good").await, "said already, though it is dated before");
    assert!(say("Good").await, "said before, and not last");
    let words = |all: &[&str]| all.iter().map(|w| Some((*w).to_owned())).collect::<Vec<_>>();
    assert_eq!(said(&w, quiz.id).await, words(&["Good", "Very good", "Good"]));
    w.drop().await;
}

#[tokio::test]
async fn the_entries_there_were_keep_the_order_of_their_dates_after_the_upgrade() {
    let w = world().await;
    let quiz = item(&w, "Quiz", 10).await;
    let say = async |feedback: &str| {
        let writes = vec![write(&w.lea, 6, Some(feedback))];
        w.records
            .set_grades(&w.admin, quiz.id, writes, Source::Teacher)
            .await
            .unwrap();
    };
    say("Second").await;
    say("First").await;
    on_entries(
        &w,
        "alter table {schema}.\"entry\" drop column \"position\";
         update {schema}.\"entry\" set \"at\" = \"at\" - interval '1 day' where feedback = 'First'",
    )
    .await;
    let steps = kampus_records::MODULE.schema().steps;
    let step = steps.iter().find(|s| s.sequence == 9).unwrap();
    for change in step.changes {
        let Change::Postgres { sql, .. } = change else {
            panic!("only SQL");
        };
        on_entries(&w, sql).await;
    }
    say("Third").await;
    let words = |all: &[&str]| all.iter().map(|w| Some((*w).to_owned())).collect::<Vec<_>>();
    assert_eq!(said(&w, quiz.id).await, words(&["First", "Second", "Third"]));
    w.drop().await;
}

#[tokio::test]
async fn an_override_is_an_item_where_grades_are_items() {
    let w = world().await;
    let quality = scale_of("quality", &["Poor", "Good", "Excellent"]);
    let scale = w
        .records
        .define_scale(&w.admin, w.course.scope, quality)
        .await
        .unwrap();
    let mut fields = RecordFields::new("Presentation", Decimal::TEN);
    fields.grade_type = GradeType::Scale;
    fields.scale = Some(scale.id);
    let record = w
        .records
        .define_record(&w.admin, w.course.id, None, fields)
        .await
        .unwrap();
    let set = async |value: Decimal| {
        w.records
            .override_grade(&w.admin, record.id, who(&w.lea), value, None)
            .await
    };
    assert_eq!(
        set(Decimal::new(25, 1)).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    set(Decimal::from(3)).await.unwrap();
    w.drop().await;
}

#[tokio::test]
async fn a_record_moves_between_categories_unless_it_would_be_computed_from_itself() {
    let w = world().await;
    let exams = CategoryFields {
        name: "Exams".to_owned(),
        method: Method::Mean,
        drop_lowest: 0,
        keep_highest: 0,
        exclude_empty: true,
    };
    let exams = w
        .records
        .define_category(&w.admin, w.course.id, None, exams, Place::Last)
        .await
        .unwrap();
    let page = w.page("Quiz").await;
    let quiz = w
        .records
        .declare_activity_record(page.id, 0, RecordFields::new("Quiz", Decimal::TEN))
        .await
        .unwrap();
    grade(&w, quiz.id, &w.lea, 5).await;
    let tree = w.records.tree(&w.admin, w.course.id).await.unwrap();
    let total = tree.records.iter().find(|r| r.total_of == Some(exams.id));
    let total = total.unwrap().id;
    assert_eq!(seen(&w, &w.admin, &w.lea, total).await, None);

    let moved = w
        .records
        .move_record(&w.admin, quiz.id, Some(exams.id), Place::Last)
        .await
        .unwrap();
    assert_eq!(moved.category, Some(exams.id));
    run_queue(&w).await;
    assert_eq!(
        seen(&w, &w.admin, &w.lea, total).await,
        Some(Decimal::from(50)),
        "it counts in the category"
    );

    let mark = item(&w, "Mark", 10).await;
    w.records
        .set_formula(&w.admin, mark.id, &format!("[[{total}]] / 10"))
        .await
        .unwrap();
    let refused = w
        .records
        .move_record(&w.admin, mark.id, Some(exams.id), Place::Last)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "records.formula_cycle");
    let total = w
        .records
        .move_record(&w.admin, total, None, Place::Last)
        .await
        .unwrap_err();
    assert_eq!(total.code(), "records.record_not_movable");
    let denied = w
        .records
        .move_record(&w.lea, quiz.id, None, Place::Last)
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    w.drop().await;
}

#[tokio::test]
async fn a_category_moves_with_its_total_and_never_into_itself() {
    let w = world().await;
    let define = async |name: &str, parent| {
        let fields = CategoryFields {
            name: name.to_owned(),
            method: Method::Mean,
            drop_lowest: 0,
            keep_highest: 0,
            exclude_empty: true,
        };
        w.records
            .define_category(&w.admin, w.course.id, parent, fields, Place::Last)
            .await
            .unwrap()
    };
    let term = define("Term", None).await;
    let exams = define("Exams", None).await;
    let oral = define("Oral", Some(exams.id)).await;
    let page = w.page("Quiz").await;
    let quiz = w
        .records
        .declare_activity_record(page.id, 0, RecordFields::new("Quiz", Decimal::TEN))
        .await
        .unwrap();
    w.records
        .move_record(&w.admin, quiz.id, Some(exams.id), Place::Last)
        .await
        .unwrap();
    grade(&w, quiz.id, &w.lea, 5).await;
    let totals = async || {
        let tree = w.records.tree(&w.admin, w.course.id).await.unwrap();
        let of = |category| {
            let total = tree.records.iter().find(|r| r.total_of == Some(category));
            total.map(|r| (r.id, r.category)).unwrap()
        };
        (of(term.id), of(exams.id), tree)
    };
    let shift =
        async |category, parent, place| w.records.move_category(&w.admin, category, parent, place).await;

    let moved = shift(exams.id, Some(term.id), Place::Last).await.unwrap();
    assert_eq!((moved.parent, moved.version), (Some(term.id), exams.version + 1));
    let ((term_total, _), (exams_total, holder), _) = totals().await;
    assert_eq!(holder, Some(term.id), "its total counts where the category is");
    run_queue(&w).await;
    assert_eq!(
        seen(&w, &w.admin, &w.lea, term_total).await,
        Some(Decimal::from(50)),
        "the category it entered counts it"
    );
    for parent in [exams.id, oral.id] {
        let refused = shift(exams.id, Some(parent), Place::Last).await.unwrap_err();
        assert_eq!(refused.code(), "records.category_in_itself");
    }
    let root = root_of(&w).await;
    assert_eq!(
        shift(root, None, Place::Last).await.unwrap_err().code(),
        "records.category_is_root"
    );

    shift(exams.id, None, Place::Before(term.id)).await.unwrap();
    let (_, _, tree) = totals().await;
    let order: Vec<&str> = tree
        .categories
        .iter()
        .filter(|c| c.parent == Some(root))
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(order, ["Exams", "Term"]);

    let mark = item(&w, "Mark", 10).await;
    w.records
        .move_record(&w.admin, mark.id, Some(exams.id), Place::Last)
        .await
        .unwrap();
    w.records
        .set_formula(&w.admin, mark.id, &format!("[[{term_total}]] / 10"))
        .await
        .unwrap();
    let refused = shift(exams.id, Some(term.id), Place::Last).await.unwrap_err();
    assert_eq!(refused.code(), "records.formula_cycle");
    let unmoved = totals().await.1;
    assert_eq!(unmoved, (exams_total, Some(root)), "nothing changed");
    let denied = w
        .records
        .move_category(&w.lea, exams.id, None, Place::Last)
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    w.drop().await;
}

/// The root category of the course.
async fn root_of(w: &World) -> kampus_records::CategoryId {
    let tree = w.records.tree(&w.admin, w.course.id).await.unwrap();
    tree.categories.iter().find(|c| c.parent.is_none()).unwrap().id
}

#[tokio::test]
async fn grading_and_recalculating_at_once_never_fail_and_end_right() {
    let w = world().await;
    let quiz = item(&w, "Quiz", 100).await;
    let total = course_total(&w).await.id;
    grade(&w, quiz.id, &w.lea, 1).await;
    grade(&w, quiz.id, &w.max, 1).await;
    let recalculating = async {
        for _ in 0..30 {
            w.records.recalculate().await.unwrap();
        }
    };
    let overriding = async {
        for n in 0..30 {
            w.records
                .override_grade(&w.admin, total, who(&w.lea), Decimal::from(n), None)
                .await
                .unwrap();
        }
    };
    let grading = async {
        for n in 0..30 {
            grade(&w, quiz.id, &w.max, 50 + n).await;
        }
    };
    let arranging = async {
        for n in 0..15 {
            let mut fields = RecordFields::new(&format!("Total {n}"), Decimal::ONE_HUNDRED);
            fields.weight = Decimal::from(n);
            w.records
                .update_record(&w.admin, total, fields, None)
                .await
                .unwrap();
        }
    };
    tokio::join!(recalculating, overriding, grading, arranging);
    run_queue(&w).await;
    assert_eq!(
        seen(&w, &w.admin, &w.max, total).await,
        Some(Decimal::from(79)),
        "the last grade counts"
    );
    assert_eq!(seen(&w, &w.admin, &w.lea, total).await, Some(Decimal::from(29)));
    w.drop().await;
}
