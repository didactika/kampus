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

//! The grader report: everyone who takes part and those who left and keep their grades, by name, a page at a time.

use kampus_common::{ErrorKind, PageRequest};
use kampus_records::{GradeWrite, RecordFields, Report, Source};
use rust_decimal::Decimal;

use crate::queries::counted;
use crate::world::{World, who, world};

/// A page of the report, and where to go on.
async fn read(
    w: &World,
    search: Option<&str>,
    active: Option<bool>,
    (limit, after): (u32, Option<&str>),
) -> Report {
    let page = PageRequest::new(Some(limit), after).unwrap();
    w.records
        .grader_report(&w.admin, w.course.id, search, active, &page)
        .await
        .unwrap()
}

/// The names of a page.
fn names(report: &Report) -> Vec<&str> {
    report.rows.iter().map(|r| r.name.as_str()).collect()
}

/// Gives the learners a grade each on a record.
async fn graded(w: &World) {
    let quiz = w
        .records
        .define_record(
            &w.admin,
            w.course.id,
            None,
            RecordFields::new("Quiz", Decimal::from(10)),
        )
        .await
        .unwrap();
    let writes = [&w.lea, &w.max]
        .map(|person| GradeWrite {
            account: who(person),
            raw: Some(Decimal::from(7)),
            text: None,
            feedback: None,
        })
        .to_vec();
    w.records
        .set_grades(&w.admin, quiz.id, writes, Source::Teacher)
        .await
        .unwrap();
}

#[tokio::test]
async fn the_grader_report_has_everyone_by_name_and_says_who_left() {
    let w = world().await;
    let everyone = read(&w, None, None, (10, None)).await;
    assert_eq!(
        names(&everyone),
        ["lea@example.org", "max@example.org"],
        "nobody is graded yet"
    );
    assert!(everyone.rows.iter().all(|r| r.active && r.grades.is_empty()));
    graded(&w).await;
    w.roster.0.lock().unwrap().remove(&who(&w.max));

    let first = read(&w, None, None, (1, None)).await;
    assert_eq!((names(&first), first.total), (vec!["lea@example.org"], 2));
    let next = first.next.unwrap().encode();
    let second = read(&w, None, None, (1, Some(&next))).await;
    assert_eq!((names(&second), second.total), (vec!["max@example.org"], 2));
    assert_eq!(second.next, None);
    assert!(!second.rows[0].active);
    assert!(!second.rows[0].grades.is_empty(), "their grades stay");

    let now = read(&w, None, Some(true), (10, None)).await;
    assert_eq!((names(&now), now.total), (vec!["lea@example.org"], 1));
    let left = read(&w, None, Some(false), (10, None)).await;
    assert_eq!((names(&left), left.total), (vec!["max@example.org"], 1));
    let found = read(&w, Some("MÁX"), None, (10, None)).await;
    assert_eq!((names(&found), found.total), (vec!["max@example.org"], 1));

    let refused = w
        .records
        .grader_report(&w.lea, w.course.id, None, None, &PageRequest::default())
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::PermissionDenied);
    let of_another_list = PageRequest::new(None, Some("bm90IG1pbmU")).unwrap();
    let refused = w
        .records
        .grader_report(&w.admin, w.course.id, None, None, &of_another_list)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "common.page_invalid");
    w.drop().await;
}

#[tokio::test]
async fn a_page_of_the_grader_report_costs_the_same_queries_whatever_its_people() {
    let w = world().await;
    graded(&w).await;
    let (one, few) = counted(read(&w, None, None, (1, None))).await;
    let (both, more) = counted(read(&w, None, None, (10, None))).await;
    assert_eq!((one.rows.len(), both.rows.len()), (1, 2));
    assert_eq!(few, more);
    w.drop().await;
}

#[tokio::test]
async fn in_separate_groups_a_teacher_reads_and_grades_only_their_own() {
    let w = world().await;
    graded(&w).await;
    let quiz = w
        .records
        .grades_for(&w.admin, w.course.id, who(&w.lea))
        .await
        .unwrap()
        .remove(0)
        .record;
    let given = |account, raw: i64| GradeWrite {
        account,
        raw: Some(Decimal::from(raw)),
        text: None,
        feedback: None,
    };
    let (lea, outside) = (who(&w.lea), who(&w.admin));
    w.records
        .set_grades(&w.admin, quiz, vec![given(outside, 7)], Source::Teacher)
        .await
        .unwrap();
    w.max_teaches_a_group().await;
    let seen = async || {
        w.records
            .grader_report(&w.max, w.course.id, None, None, &PageRequest::default())
            .await
            .unwrap()
            .total
    };
    assert_eq!(seen().await, 3, "groups do not work apart yet");

    w.work_apart(w.course.scope).await;
    assert_eq!(seen().await, 2);
    assert_eq!(
        read(&w, None, None, (10, None)).await.total,
        3,
        "whoever may see every group does"
    );
    let grades = async |account| {
        w.records
            .grades_for(&w.max, w.course.id, account)
            .await
            .unwrap()
            .len()
    };
    assert!(grades(lea).await > 0);
    assert_eq!(grades(outside).await, 0);
    let refused = w.records.grade_detail(&w.max, quiz, outside).await.unwrap_err();
    assert_eq!(refused.code(), "records.grade_not_found");

    let (max, records) = (&w.max, &w.records);
    let refused = [
        records
            .set_grades(max, quiz, vec![given(lea, 9), given(outside, 9)], Source::Teacher)
            .await
            .map(drop),
        records
            .override_grade(max, quiz, outside, Decimal::ONE, None)
            .await
            .map(drop),
        records.clear_override(max, quiz, outside).await.map(drop),
        records.set_grade_locked(max, quiz, outside, true).await.map(drop),
        records.set_grade_hidden(max, quiz, outside, None).await.map(drop),
        records
            .set_grade_excluded(max, quiz, outside, true)
            .await
            .map(drop),
    ];
    for refused in refused {
        assert_eq!(refused.unwrap_err().kind(), ErrorKind::PermissionDenied);
    }
    let kept = records.grade_detail(max, quiz, lea).await.unwrap().grade;
    assert_eq!(kept.raw, Some(Decimal::from(7)), "all or none");
    let changed = records
        .set_grades(max, quiz, vec![given(lea, 9)], Source::Teacher)
        .await
        .unwrap();
    assert!(changed[0].changed);
    w.drop().await;
}
