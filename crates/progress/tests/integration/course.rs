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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a course asks for, against PostgreSQL: criteria that fit the course, the courses it requires first, the
//! reason of what a teacher decides, and progress that outlives who left.

use kampus_common::{ErrorKind, PageRequest};
use kampus_courses::{CourseFields, CourseId, Place, Visibility};
use kampus_progress::{CourseCriteria, Criterion, ReportFilter, RuleKind, State};
use kampus_records::RecordFields;
use rust_decimal::Decimal;

use crate::world::{World, who, world};

/// The criteria of a course met when all of them are.
fn all_of(criteria: Vec<Criterion>) -> CourseCriteria {
    CourseCriteria {
        aggregation: "all".to_owned(),
        is_final: false,
        criteria,
    }
}

/// Another course of the same category.
async fn another_course(w: &World, short_name: &str) -> CourseId {
    w.courses
        .create_course(
            &w.admin,
            w.course.category,
            CourseFields {
                short_name: short_name.to_owned(),
                full_name: short_name.to_owned(),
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
        .unwrap()
        .id
}

/// What is wrong with a criterion of a course, as the field and the rule it breaks.
async fn problem(w: &World, course: CourseId, criterion: Criterion) -> String {
    let refused = w
        .progress
        .define_criteria(&w.admin, course, all_of(vec![criterion]))
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "progress.criterion_invalid");
    format!("{} {}", refused.fields()[0].field, refused.fields()[0].rule)
}

#[tokio::test]
async fn a_criterion_is_of_what_the_course_has_and_within_its_range() {
    let w = world().await;
    let page = w.page("Report").await;
    let record = w
        .records
        .define_record(
            &w.admin,
            w.course.id,
            None,
            RecordFields::new("Quiz", Decimal::TEN),
        )
        .await
        .unwrap();
    let other = another_course(&w, "OPT101").await;
    let activity = |required: &str| Criterion::Activity {
        module: page.id,
        required: required.to_owned(),
    };
    let grade = |min_percent| Criterion::Grade {
        record: record.id,
        min_percent,
    };
    assert_eq!(
        problem(&w, w.course.id, activity("begun")).await,
        "required one_of"
    );
    assert_eq!(problem(&w, other, activity("done")).await, "module same_course");
    assert_eq!(
        problem(&w, other, grade(Decimal::TEN)).await,
        "record same_course"
    );
    for share in [-Decimal::ONE, Decimal::from(101)] {
        assert_eq!(problem(&w, w.course.id, grade(share)).await, "min_percent range");
    }
    for enrolled_days in [0, 3651] {
        assert_eq!(
            problem(&w, w.course.id, Criterion::Duration { enrolled_days }).await,
            "enrolled_days range"
        );
    }
    assert_eq!(
        problem(&w, w.course.id, Criterion::Course { course: w.course.id }).await,
        "course itself"
    );
    assert_eq!(
        problem(
            &w,
            w.course.id,
            Criterion::Course {
                course: CourseId::generate()
            }
        )
        .await,
        "course exists"
    );
    let unknown = CourseCriteria {
        aggregation: "most".to_owned(),
        ..all_of(vec![activity("done")])
    };
    assert_eq!(
        w.progress
            .define_criteria(&w.admin, w.course.id, unknown)
            .await
            .unwrap_err()
            .fields()[0]
            .field,
        "aggregation"
    );
    assert_eq!(
        w.progress
            .course_criteria(&w.admin, w.course.id)
            .await
            .unwrap()
            .criteria
            .len(),
        0,
        "nothing refused is kept"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_course_requires_other_courses_that_exist_and_never_itself() {
    let w = world().await;
    let first = another_course(&w, "OPT101").await;
    for wrong in [w.course.id, CourseId::generate()] {
        let refused = w
            .progress
            .set_prerequisites(&w.admin, w.course.id, vec![first, wrong])
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "progress.prerequisite_invalid");
    }
    assert_eq!(
        w.progress
            .prerequisites(&w.admin, w.course.id)
            .await
            .unwrap()
            .requires
            .len(),
        0
    );
    let set = w
        .progress
        .set_prerequisites(&w.admin, w.course.id, vec![first, first])
        .await
        .unwrap();
    assert_eq!(set.requires, [first], "asked for twice, required once");
    w.drop().await;
}

#[tokio::test]
async fn what_a_teacher_decides_needs_a_reason() {
    let w = world().await;
    let page = w.page("Report").await;
    let lea = who(&w.lea);
    for reason in ["  ".to_owned(), "x".repeat(501)] {
        let refused = w
            .progress
            .set_exception(&w.admin, page.id, lea, State::Done, &reason)
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "progress.exception_invalid");
    }
    assert_eq!(w.progress.exceptions(&w.admin, page.id).await.unwrap().len(), 0);
    w.progress
        .set_exception(&w.admin, page.id, lea, State::Done, " Handed in on paper ")
        .await
        .unwrap();
    let kept = w.progress.exceptions(&w.admin, page.id).await.unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].reason, "Handed in on paper");
    w.drop().await;
}

#[tokio::test]
async fn the_progress_of_a_person_stays_when_they_leave_the_course() {
    let w = world().await;
    let page = w.page("Report").await;
    let lea = who(&w.lea);
    w.progress
        .define_rules(&w.admin, page.id, vec![RuleKind::View])
        .await
        .unwrap();
    w.progress.view(&w.lea, page.id).await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from {}.\"grant\" where principal_id = $1 and scope_id = $2",
        w.db.prefix().schema("access")
    )))
    .bind(lea.as_uuid())
    .bind(w.course.scope.as_uuid())
    .execute(w.db.pool())
    .await
    .unwrap();
    assert_eq!(
        w.progress.view(&w.lea, page.id).await.unwrap_err().kind(),
        ErrorKind::NotFound,
        "who left does not open the course"
    );
    assert_eq!(
        w.progress.state_of(&w.admin, page.id, lea).await.unwrap().state,
        State::Done
    );
    w.drop().await;
}

#[tokio::test]
async fn in_separate_groups_a_teacher_follows_only_their_own() {
    let w = world().await;
    let page = w.page("Report").await;
    let (lea, outside) = (who(&w.lea), who(&w.tom));
    let teacher = w.max_teaches_a_group().await;
    w.progress
        .define_criteria(
            &w.admin,
            w.course.id,
            all_of(vec![Criterion::RoleApproval { role: teacher }]),
        )
        .await
        .unwrap();
    let criterion = w
        .progress
        .course_progress(&w.admin, w.course.id, lea)
        .await
        .unwrap()
        .criteria[0]
        .id;
    for person in [lea, outside] {
        w.progress
            .set_exception(&w.admin, page.id, person, State::Done, "Handed in on paper")
            .await
            .unwrap();
    }
    let (max, progress) = (&w.max, &w.progress);
    let reported = async || {
        progress
            .progress_report(
                max,
                w.course.id,
                &ReportFilter::default(),
                &PageRequest::default(),
            )
            .await
            .unwrap()
            .rows
            .iter()
            .any(|row| row.progress.account == outside)
    };
    let paged = async || {
        progress
            .course_report(max, w.course.id, &PageRequest::default())
            .await
            .unwrap()
            .items
            .iter()
            .any(|one| one.account == outside)
    };
    let decided = async || progress.exceptions(max, page.id).await.unwrap().len();
    assert_eq!(
        (reported().await, paged().await, decided().await),
        (true, true, 2)
    );

    w.work_apart(page.scope).await;
    assert_eq!(decided().await, 1, "one activity may work in groups on its own");
    assert_eq!(
        progress.state_of(max, page.id, outside).await.unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    assert!(progress.states_for(max, w.course.id, outside).await.is_ok());

    w.work_apart(w.course.scope).await;
    assert_eq!(
        (reported().await, paged().await, decided().await),
        (false, false, 1)
    );
    let refused = [
        progress.states_for(max, w.course.id, outside).await.map(drop),
        progress
            .course_progress(max, w.course.id, outside)
            .await
            .map(drop),
        progress
            .set_exception(max, page.id, outside, State::Done, "Seen in class")
            .await
            .map(drop),
        progress.clear_exception(max, page.id, outside).await.map(drop),
        progress.approve(max, criterion, outside).await,
    ];
    for refused in refused {
        assert_eq!(refused.unwrap_err().kind(), ErrorKind::PermissionDenied);
    }
    progress.state_of(max, page.id, lea).await.unwrap();
    progress
        .course_progress(max, w.course.id, who(max))
        .await
        .unwrap();
    progress
        .set_exception(max, page.id, lea, State::Done, "Seen in class")
        .await
        .unwrap();
    progress.approve(max, criterion, lea).await.unwrap();
    w.drop().await;
}
