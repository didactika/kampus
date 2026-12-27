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

//! Exceptions of course modules: who may grant them, which types accept them, and what applies to a person
//! from their own exception, their groups' and the course module itself.

use std::collections::BTreeMap;

use kampus_access::{Actor, PrincipalId, Value};
use kampus_activities::permissions::EXCEPTION_MANAGE;
use kampus_activities::{ModuleFields, Target, Values};
use kampus_common::{ErrorKind, Timestamp};
use kampus_courses::permissions::GROUPS_ACCESS_ALL;
use kampus_courses::{GroupFields, GroupVisibility, Place, Visibility};
use kampus_module::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, Module, ValueKind,
};
use serde_json::json;

use crate::rules::{World, world};

/// The type of the activity these tests grant exceptions on.
pub(crate) const QUIZ: &str = "quiz.quiz";

/// A module that provides one activity type with exceptions.
pub(crate) static QUIZ_MODULE: Module = Module {
    name: "quiz",
    activity_types: &[ActivityTypeDeclaration {
        code: QUIZ,
        kind: ActivityKind::Activity,
        summary: "A timed quiz",
        icon: "timer",
        features: &[
            kampus_module::feature::COPY,
            kampus_module::feature::EXCEPTIONS,
            kampus_module::feature::GROUPS,
        ],
        settings: &[
            ActivitySetting {
                key: "closes_at",
                kind: ValueKind::Instant,
            },
            ActivitySetting {
                key: "time_limit_seconds",
                kind: ValueKind::Integer {
                    min: 0,
                    max: 86_400,
                    default: 0,
                },
            },
            ActivitySetting {
                key: "attempts",
                kind: ValueKind::Integer {
                    min: 0,
                    max: 100,
                    default: 0,
                },
            },
        ],
        ..ActivityTypeDeclaration::EMPTY
    }],
    course_modules: CourseModuleHooks::NONE,
    ..kampus_activities::MODULE
};

impl World {
    /// Adds a quiz that closes in 2030, with half an hour and one attempt.
    pub(crate) async fn add_quiz(&self) -> kampus_activities::ModuleId {
        self.activities
            .create_module(
                &self.admin,
                self.first.id,
                QUIZ,
                quiz("2030-01-10T10:00:00Z", 1800, 1),
                Place::Last,
                &self.services,
            )
            .await
            .unwrap()
            .id
    }
}

/// The fields of a quiz closing at a moment with a time limit and attempts.
fn quiz(closes_at: &str, limit: i64, attempts: i64) -> ModuleFields {
    ModuleFields {
        title: "Quiz".to_owned(),
        on_course_page: true,
        visibility: Visibility::Shown,
        settings: BTreeMap::from([
            ("closes_at".to_owned(), json!(closes_at)),
            ("time_limit_seconds".to_owned(), json!(limit)),
            ("attempts".to_owned(), json!(attempts)),
        ]),
    }
}

/// A group of the course.
async fn group(w: &World, name: &str) -> kampus_courses::Group {
    w.courses
        .create_group(
            &w.admin,
            w.course.id,
            GroupFields {
                name: name.to_owned(),
                code: None,
                description: None,
                section: None,
                visibility: GroupVisibility::Everyone,
            },
        )
        .await
        .unwrap()
}

/// The principal behind an actor.
fn person(actor: &Actor) -> PrincipalId {
    match actor {
        Actor::Principal(p) | Actor::ViewAs(p, _) => *p,
        Actor::Visitor(_) => panic!("a person"),
    }
}

/// A moment from its text.
fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn exceptions_resolve_person_then_groups_then_the_course_module() {
    let w = world().await;
    let learner = person(&w.learner);
    let module = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            QUIZ,
            quiz("2030-01-10T10:00:00Z", 1800, 1),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    assert_eq!(
        w.activities.effective_values(module.id, learner).await.unwrap(),
        Values {
            closes_at: Some(at("2030-01-10T10:00:00Z")),
            time_limit_seconds: Some(1800),
            attempts: Some(1),
            ..Values::default()
        }
    );

    let slow = group(&w, "Slow").await;
    let late = group(&w, "Late").await;
    w.courses.add_member(&w.admin, slow.id, learner).await.unwrap();
    w.courses.add_member(&w.admin, late.id, learner).await.unwrap();
    w.activities
        .set_exception(
            &w.admin,
            module.id,
            Target::Group(slow.id),
            Values {
                time_limit_seconds: Some(3600),
                attempts: Some(2),
                ..Values::default()
            },
            Some("extra time"),
        )
        .await
        .unwrap();
    w.activities
        .set_exception(
            &w.admin,
            module.id,
            Target::Group(late.id),
            Values {
                closes_at: Some(at("2030-01-12T10:00:00Z")),
                time_limit_seconds: Some(2400),
                ..Values::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        w.activities.effective_values(module.id, learner).await.unwrap(),
        Values {
            closes_at: Some(at("2030-01-12T10:00:00Z")),
            time_limit_seconds: Some(3600),
            attempts: Some(2),
            ..Values::default()
        },
        "the most generous value of each setting among the groups"
    );

    w.activities
        .set_exception(
            &w.admin,
            module.id,
            Target::Person(learner),
            Values {
                time_limit_seconds: Some(900),
                ..Values::default()
            },
            None,
        )
        .await
        .unwrap();
    let own = w.activities.effective_values(module.id, learner).await.unwrap();
    assert_eq!(
        own.time_limit_seconds,
        Some(900),
        "their own wins, even when smaller"
    );
    assert_eq!(
        own.attempts,
        Some(2),
        "what they did not change comes from the groups"
    );
    assert_eq!(own.closes_at, Some(at("2030-01-12T10:00:00Z")));

    let listed = w.activities.exceptions(&w.admin, module.id).await.unwrap();
    assert_eq!(listed.len(), 3);
    let own_exception = listed
        .iter()
        .find(|e| e.target == Target::Person(learner))
        .unwrap();
    w.activities
        .remove_exception(&w.admin, own_exception.id)
        .await
        .unwrap();
    assert_eq!(
        w.activities
            .effective_values(module.id, learner)
            .await
            .unwrap()
            .time_limit_seconds,
        Some(3600)
    );
    w.drop().await;
}

#[tokio::test]
async fn exceptions_are_replaced_validated_and_limited_to_types_that_support_them() {
    let w = world().await;
    let learner = person(&w.learner);
    let module = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            QUIZ,
            quiz("2030-01-10T10:00:00Z", 1800, 1),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    let attempts = |n| Values {
        attempts: Some(n),
        ..Values::default()
    };
    w.activities
        .set_exception(&w.admin, module.id, Target::Person(learner), attempts(2), None)
        .await
        .unwrap();
    w.activities
        .set_exception(&w.admin, module.id, Target::Person(learner), attempts(5), None)
        .await
        .unwrap();
    let listed = w.activities.exceptions(&w.admin, module.id).await.unwrap();
    assert_eq!(listed.len(), 1, "one per person");
    assert_eq!(listed[0].values.attempts, Some(5));
    let empty = w
        .activities
        .set_exception(
            &w.admin,
            module.id,
            Target::Person(learner),
            Values::default(),
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(empty.kind(), ErrorKind::Validation);
    let backwards = w
        .activities
        .set_exception(
            &w.admin,
            module.id,
            Target::Person(learner),
            Values {
                opens_at: Some(at("2030-02-01T00:00:00Z")),
                closes_at: Some(at("2030-01-01T00:00:00Z")),
                ..Values::default()
            },
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(backwards.kind(), ErrorKind::Validation);

    let page = w.add_page(&w.first, "A page").await;
    let unsupported = w
        .activities
        .set_exception(&w.admin, page.id, Target::Person(learner), attempts(2), None)
        .await
        .unwrap_err();
    assert_eq!(unsupported.code(), "activities.exceptions_unsupported");

    let denied = w
        .activities
        .set_exception(&w.learner, module.id, Target::Person(learner), attempts(9), None)
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    assert_eq!(
        w.activities
            .exceptions(&w.learner, module.id)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    assert_eq!(
        w.activities
            .effective_values_for(&w.learner, module.id, learner)
            .await
            .unwrap()
            .attempts,
        Some(5),
        "a person reads what applies to them"
    );
    assert_eq!(
        w.activities
            .effective_values_for(&w.learner, module.id, person(&w.admin))
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    w.drop().await;
}

#[tokio::test]
async fn a_course_module_without_dates_or_limits_takes_no_exceptions_and_one_never_adds_a_limit() {
    let w = world().await;
    let learner = person(&w.learner);
    let open = ModuleFields {
        settings: BTreeMap::new(),
        ..quiz("", 0, 0)
    };
    let module = w
        .activities
        .create_module(&w.admin, w.first.id, QUIZ, open, Place::Last, &w.services)
        .await
        .unwrap();
    assert!(
        !w.activities.takes_exceptions(&module),
        "no date, no time limit and unlimited attempts"
    );
    let more = Values {
        attempts: Some(3),
        ..Values::default()
    };
    let refused = w
        .activities
        .set_exception(&w.admin, module.id, Target::Person(learner), more, None)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "activities.exceptions_not_needed");

    let closing = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            QUIZ,
            quiz("2030-01-10T10:00:00Z", 0, 0),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    assert!(w.activities.takes_exceptions(&closing));
    let added = w
        .activities
        .set_exception(&w.admin, closing.id, Target::Person(learner), more, None)
        .await
        .unwrap_err();
    assert_eq!(added.code(), "activities.exception_invalid");
    assert!(
        added
            .fields()
            .iter()
            .any(|f| f.field == "attempts" && f.rule == "not_on_module")
    );
    let later = Values {
        closes_at: Some(at("2030-01-17T10:00:00Z")),
        ..Values::default()
    };
    w.activities
        .set_exception(&w.admin, closing.id, Target::Person(learner), later, None)
        .await
        .unwrap();
    w.drop().await;
}

#[tokio::test]
async fn an_exception_says_everything_that_is_wrong_with_it() {
    let w = world().await;
    let learner = person(&w.learner);
    let module = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            QUIZ,
            quiz("2030-01-10T10:00:00Z", 1800, 1),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    let problems = async |values: Values| -> Vec<String> {
        let refused = w
            .activities
            .set_exception(&w.admin, module.id, Target::Person(learner), values, None)
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "activities.exception_invalid");
        refused
            .fields()
            .iter()
            .map(|f| format!("{} {}", f.field, f.rule))
            .collect()
    };
    assert_eq!(problems(Values::default()).await, ["values required"]);
    assert_eq!(
        problems(Values {
            time_limit_seconds: Some(0),
            attempts: Some(-1),
            ..Values::default()
        })
        .await,
        ["time_limit_seconds positive", "attempts min"]
    );
    let backwards = problems(Values {
        opens_at: Some(at("2030-01-12T10:00:00Z")),
        closes_at: Some(at("2030-01-11T10:00:00Z")),
        ..Values::default()
    })
    .await;
    assert!(
        backwards.contains(&"closes_at after_opens_at".to_owned()),
        "{backwards:?}"
    );
    assert_eq!(
        w.activities.exceptions(&w.admin, module.id).await.unwrap().len(),
        0
    );
    w.drop().await;
}

#[tokio::test]
async fn a_type_turned_off_adds_nothing_new_and_what_there_was_stays() {
    let w = world().await;
    let add = async || {
        w.activities
            .create_module(
                &w.admin,
                w.first.id,
                QUIZ,
                quiz("2030-01-10T10:00:00Z", 1800, 1),
                Place::Last,
                &w.services,
            )
            .await
    };
    let there = add().await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.activity_type set enabled = false where code = $1",
        w.db.prefix().schema("activities")
    )))
    .bind(QUIZ)
    .execute(w.db.pool())
    .await
    .unwrap();
    assert_eq!(add().await.unwrap_err().code(), "activities.type_disabled");
    assert_eq!(
        w.activities.module(&w.learner, there.id).await.unwrap().title,
        "Quiz"
    );
    w.drop().await;
}

#[tokio::test]
async fn an_exception_is_for_somebody_there_is_and_two_at_once_leave_one() {
    let w = world().await;
    let learner = person(&w.learner);
    let module = w
        .activities
        .create_module(
            &w.admin,
            w.first.id,
            QUIZ,
            quiz("2030-01-10T10:00:00Z", 1800, 1),
            Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    let attempts = |n| Values {
        attempts: Some(n),
        ..Values::default()
    };
    let nobody = w
        .activities
        .set_exception(
            &w.admin,
            module.id,
            Target::Person(PrincipalId::generate()),
            attempts(3),
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(nobody.code(), "activities.exception_invalid");
    assert_eq!(nobody.fields()[0].field, "account");
    let (one, other) = tokio::join!(
        w.activities
            .set_exception(&w.admin, module.id, Target::Person(learner), attempts(6), None),
        w.activities
            .set_exception(&w.admin, module.id, Target::Person(learner), attempts(7), None),
    );
    assert!(one.is_ok() && other.is_ok(), "two at once: the last one stays");
    assert_eq!(
        w.activities.exceptions(&w.admin, module.id).await.unwrap().len(),
        1
    );
    w.drop().await;
}

#[tokio::test]
async fn it_is_closed_to_everybody_once_the_longest_exception_ends() {
    let w = world().await;
    let id = w.add_quiz().await;
    let closed = async |moment: &str| {
        let module = w.activities.module(&w.admin, id).await.unwrap();
        w.activities
            .closed_to_everybody(&module, at(moment))
            .await
            .unwrap()
    };
    assert!(!closed("2030-01-10T09:59:59Z").await);
    assert!(closed("2030-01-10T10:00:00Z").await);
    let longer = Values {
        closes_at: Some(at("2030-01-12T10:00:00Z")),
        ..Values::default()
    };
    w.activities
        .set_exception(&w.admin, id, Target::Person(person(&w.learner)), longer, None)
        .await
        .unwrap();
    assert!(!closed("2030-01-11T10:00:00Z").await, "somebody has longer");
    assert!(closed("2030-01-12T10:00:00Z").await);
    w.drop().await;
}

/// Makes somebody teach the course who may give exceptions, without access to every group.
async fn let_teach(w: &World, who: &Actor) {
    let access = kampus_access::Access::new(w.db.clone(), std::sync::Arc::new(kampus_common::SystemClock));
    let role = {
        let mut conn = w.db.pool().acquire().await.unwrap();
        access
            .campus_role_in(&mut conn, w.course.campus, "non_editing_teacher")
            .await
            .unwrap()
    };
    access
        .grant_for_module("enrol", role, w.course.scope, person(who), None)
        .await
        .unwrap();
    for (permission, value) in [(EXCEPTION_MANAGE, Value::Allow), (GROUPS_ACCESS_ALL, Value::Deny)] {
        access
            .set_override(&w.admin, w.course.scope, role, permission, Some(value))
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn in_separate_groups_exceptions_are_given_only_to_ones_own_groups_and_their_people() {
    let w = world().await;
    let quiz = w.add_quiz().await;
    let_teach(&w, &w.learner).await;
    let assistant = &w.learner;
    let somebody = person(&w.admin);
    let mine = group(&w, "Red").await;
    let other = group(&w, "Blue").await;
    w.courses
        .add_member(&w.admin, mine.id, person(assistant))
        .await
        .unwrap();
    w.courses.add_member(&w.admin, other.id, somebody).await.unwrap();
    let twice = Values {
        attempts: Some(2),
        ..Values::default()
    };
    let give = async |target| {
        w.activities
            .set_exception(assistant, quiz, target, twice, None)
            .await
            .map_err(|error| error.kind())
    };
    let theirs = give(Target::Person(somebody)).await.unwrap();
    let group_of_others = give(Target::Group(other.id)).await.unwrap();

    w.set_group_mode(w.course.scope, "separate").await;
    for target in [Target::Person(somebody), Target::Group(other.id)] {
        assert_eq!(give(target).await.unwrap_err(), ErrorKind::PermissionDenied);
    }
    for id in [theirs.id, group_of_others.id] {
        let refused = w.activities.remove_exception(assistant, id).await.unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::PermissionDenied);
    }
    let asked = w.activities.effective_values_for(assistant, quiz, somebody).await;
    assert_eq!(asked.unwrap_err().kind(), ErrorKind::PermissionDenied);
    let own = give(Target::Group(mine.id)).await.unwrap();
    let listed = w.activities.exceptions(assistant, quiz).await.unwrap();
    assert_eq!(listed.iter().map(|e| e.id).collect::<Vec<_>>(), [own.id]);
    assert_eq!(w.activities.exceptions(&w.admin, quiz).await.unwrap().len(), 3);

    w.courses.add_member(&w.admin, mine.id, somebody).await.unwrap();
    give(Target::Person(somebody)).await.unwrap();
    assert_eq!(w.activities.exceptions(assistant, quiz).await.unwrap().len(), 2);
    w.activities.remove_exception(assistant, own.id).await.unwrap();
    w.drop().await;
}
