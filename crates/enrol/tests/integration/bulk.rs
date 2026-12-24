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
// @package   kampus-enrol
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! People who enter or leave a way in together: each one is answered, told and audited as if they came alone, and the
//! database is asked as many times for a class as for a few.

use kampus_access::{Actor, PrincipalId};
use kampus_common::Timestamp;
use kampus_courses::{CourseFields, CourseState, Place, Visibility};
use kampus_enrol::{Expired, ExpiryAction, InstanceFields, InstanceId, Method, Period, Status, Synced};
use kampus_users::GroupKind;
use sqlx::Row;

use crate::queries::counted;
use crate::rules::{World, id, world};

impl World {
    /// Several people of the campus.
    async fn several(&self, name: &str, many: usize) -> Vec<PrincipalId> {
        let mut people = Vec::with_capacity(many);
        for n in 0..many {
            people.push(id(&self.person(&format!("{name}{n}@example.org")).await));
        }
        people
    }

    /// Adds a manual way into the course.
    async fn manual(&self, name: &str, capacity: Option<i32>) -> InstanceId {
        let fields = InstanceFields {
            capacity,
            ..self.fields(name, "learner")
        };
        self.enrol
            .create_instance(&self.admin, self.course.id, Method::Manual, fields, None, None)
            .await
            .unwrap()
            .id
    }

    /// Adds a manual way into the course with an expiry rule, with people whose period ended.
    async fn ended(&self, name: &str, action: ExpiryAction, people: &[PrincipalId]) -> InstanceId {
        let fields = InstanceFields {
            expiry_action: action,
            ..self.fields(name, "learner")
        };
        let instance = self
            .enrol
            .create_instance(&self.admin, self.course.id, Method::Manual, fields, None, None)
            .await
            .unwrap()
            .id;
        let past = Period {
            starts_at: Some(Timestamp::parse_rfc3339("2025-09-01T00:00:00Z").unwrap()),
            ends_at: Some(Timestamp::parse_rfc3339("2026-06-30T00:00:00Z").unwrap()),
        };
        let report = self
            .enrol
            .enrol(&self.admin, instance, people, past)
            .await
            .unwrap();
        assert!(report.iter().all(|(_, answer)| answer.is_ok()));
        instance
    }

    /// The actions kept with the expiries of an instance.
    async fn outcomes(&self, instance: InstanceId) -> Vec<String> {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select action from {}.\"expiry_outcome\" where instance_id = $1",
            self.db.prefix().schema("enrol")
        )))
        .bind(instance.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .unwrap()
    }

    /// How many events of a type were published, each with how many of them the audit log keeps.
    async fn told(&self, code: &str) -> (i64, i64) {
        let row = sqlx::query(sqlx::AssertSqlSafe(format!(
            "select count(distinct e.object), count(a.id) from {events}.\"event\" e
             left join {events}.\"audit_entry\" a on a.event_id = e.id where e.type_code = $1",
            events = self.db.prefix().schema("events")
        )))
        .bind(code)
        .fetch_one(self.db.pool())
        .await
        .unwrap();
        (row.get(0), row.get(1))
    }
}

#[tokio::test]
async fn people_enrolled_together_are_each_answered_as_if_they_came_alone() {
    let w = world().await;
    let zoe = id(&w.person("zoe@example.org").await);
    let people = w.several("ana", 3).await;
    let (ana, ben, cat) = (people[0], people[1], people[2]);
    let nobody = PrincipalId::generate();
    let instance = w.manual("Manual", Some(3)).await;
    let first = w
        .enrol
        .enrol(&w.admin, instance, &[zoe], Period::default())
        .await
        .unwrap();
    assert!(first[0].1.is_ok());

    let asked = [ana, nobody, ana, zoe, ben, cat, nobody];
    let report = w
        .enrol
        .enrol(&w.admin, instance, &asked, Period::default())
        .await
        .unwrap();
    let answers: Vec<(PrincipalId, Result<(), &str>)> = report
        .iter()
        .map(|(account, answer)| {
            (
                *account,
                answer.as_ref().map(drop).map_err(kampus_common::Error::code),
            )
        })
        .collect();
    assert_eq!(
        answers,
        [
            (ana, Ok(())),
            (nobody, Err("enrol.account_invalid")),
            (ana, Err("enrol.already_enrolled")),
            (zoe, Err("enrol.already_enrolled")),
            (ben, Ok(())),
            (cat, Err("enrol.instance_full")),
            (nobody, Err("enrol.account_invalid")),
        ],
        "in their order, and the last place goes to who asked first"
    );
    for (account, answer) in report.iter().filter(|(_, answer)| answer.is_ok()) {
        let stored = w.enrol.enrolment(*answer.as_ref().unwrap()).await.unwrap();
        assert_eq!((stored.account, stored.status), (*account, Status::Active));
        assert_eq!(stored.created_by, Some(id(&w.admin)));
        assert!(
            w.enrol
                .is_active_participant(w.course.id, *account)
                .await
                .unwrap()
        );
        let may = w
            .access
            .check(&Actor::Principal(*account), "courses.course.view", w.course.scope)
            .await
            .unwrap();
        assert!(may.allowed, "with the role of the instance");
    }
    assert_eq!(
        w.told("enrol.enrolment_created").await,
        (3, 0),
        "each one is told, and nobody else"
    );

    let again = w
        .enrol
        .enrol(&w.admin, instance, &[ana, ben], Period::default())
        .await
        .unwrap();
    assert!(
        again
            .iter()
            .all(|(_, answer)| answer.as_ref().unwrap_err().code() == "enrol.instance_full"),
        "sending the list again changes nothing"
    );
    assert_eq!(w.told("enrol.enrolment_created").await, (3, 0));
    w.drop().await;
}

#[tokio::test]
async fn a_class_enters_and_leaves_with_the_queries_of_a_few() {
    let w = world().await;
    let few = w.several("few", 2).await;
    let class = w.several("class", 30).await;
    let mut asked = Vec::new();
    for people in [&few, &class] {
        let instance = w.manual(&format!("{} people", people.len()), None).await;
        let (report, queries) = counted(w.enrol.enrol(&w.admin, instance, people, Period::default())).await;
        assert!(report.unwrap().iter().all(|(_, answer)| answer.is_ok()));
        asked.push(queries);
    }
    assert_eq!(asked[0], asked[1], "the same queries for 2 people and for 30");
    assert!(asked[0] > 0, "the queries are counted");

    let mut synced = Vec::new();
    for people in [&few, &class] {
        let code = format!("G{}", people.len());
        let group = w
            .users
            .create_group(&w.admin, w.campus, &code, &code, GroupKind::Manual)
            .await
            .unwrap();
        for person in people {
            w.users.add_member(&w.admin, group, *person).await.unwrap();
        }
        let instance = w
            .enrol
            .create_instance(
                &w.admin,
                w.course.id,
                Method::SystemGroup,
                w.fields(&code, "learner"),
                None,
                Some(group),
            )
            .await
            .unwrap()
            .id;
        let (entered, entering) = counted(w.enrol.sync_instance(&w.admin, instance)).await;
        for person in people {
            w.users.remove_member(&w.admin, group, *person).await.unwrap();
        }
        let (left, leaving) = counted(w.enrol.sync_instance(&w.admin, instance)).await;
        assert_eq!(
            (entered.unwrap(), left.unwrap()),
            (
                Synced {
                    added: people.len(),
                    ..Synced::default()
                },
                Synced {
                    removed: people.len(),
                    ..Synced::default()
                }
            )
        );
        synced.push((entering, leaving));
    }
    assert_eq!(synced[0], synced[1], "the same queries for 2 people and for 30");
    assert_eq!(w.told("enrol.enrolment_created").await, (64, 0));
    assert_eq!(w.told("enrol.enrolment_removed").await, (32, 32));
    let left: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {}.\"grant\" where origin_module = 'enrol'",
        w.db.prefix().schema("access")
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(
        left, 32,
        "whoever left through the group keeps only what the other way gave"
    );
    w.drop().await;
}

#[tokio::test]
async fn the_places_a_person_asked_for_are_read_with_their_courses_at_once() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let mut asked = Vec::new();
    for n in 1..=5 {
        let course = w
            .courses
            .create_course(
                &w.admin,
                w.course.category,
                CourseFields {
                    short_name: format!("C{n}"),
                    full_name: format!("Course {n}"),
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
        w.courses
            .transition_course(&w.admin, course.id, CourseState::Published, None)
            .await
            .unwrap();
        let fields = InstanceFields {
            requires_approval: true,
            ..w.fields("On request", "learner")
        };
        let way = w
            .enrol
            .create_instance(&w.admin, course.id, Method::SelfEnrol, fields, None, None)
            .await
            .unwrap();
        w.enrol.self_enrol(&ana, way.id, None, None, None).await.unwrap();
        let (requests, queries) = counted(w.enrol.own_requests(&ana)).await;
        let mut names: Vec<String> = requests.unwrap().into_iter().map(|r| r.course_name).collect();
        // They come by when each was asked for, which the clock of the database may set back between two of them.
        names.sort();
        assert_eq!(names, (1..=n).map(|n| format!("Course {n}")).collect::<Vec<_>>());
        asked.push(queries);
    }
    assert!(asked.iter().all(|queries| *queries == asked[0]), "{asked:?}");
    w.drop().await;
}

#[tokio::test]
async fn someone_the_database_refuses_does_not_keep_the_others_out() {
    let w = world().await;
    let people = w.several("ana", 4).await;
    let enrol = w.db.prefix().schema("enrol");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "create function {enrol}.refuse() returns trigger language plpgsql as $$ begin
             if new.account_id = '{}' then raise exception 'refused'; end if; return new; end $$;
         create trigger refuse before insert on {enrol}.enrolment for each row execute function {enrol}.refuse()",
        people[1]
    )))
    .execute(w.db.pool())
    .await
    .unwrap();
    let instance = w.manual("Manual", None).await;
    let report = w
        .enrol
        .enrol(&w.admin, instance, &people, Period::default())
        .await
        .unwrap();
    let entered: Vec<bool> = report.iter().map(|(_, answer)| answer.is_ok()).collect();
    assert_eq!(entered, [true, false, true, true]);
    assert_eq!(
        w.told("enrol.enrolment_created").await,
        (3, 0),
        "what was undone is not told"
    );

    let group = w
        .users
        .create_group(&w.admin, w.campus, "G4", "G4", GroupKind::Manual)
        .await
        .unwrap();
    for person in &people {
        w.users.add_member(&w.admin, group, *person).await.unwrap();
    }
    let fields = w.fields("Group", "learner");
    let linked = w
        .enrol
        .create_instance(
            &w.admin,
            w.course.id,
            Method::SystemGroup,
            fields,
            None,
            Some(group),
        )
        .await
        .unwrap()
        .id;
    assert!(
        w.enrol.sync_instance(&w.admin, linked).await.is_err(),
        "a sync that leaves someone out says so"
    );
    assert_eq!(
        w.told("enrol.enrolment_created").await,
        (6, 0),
        "once the others entered"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_class_ends_with_the_queries_of_a_few_whatever_its_rule() {
    let w = world().await;
    let few = w.several("few", 2).await;
    let class = w.several("class", 30).await;
    let mut told = 0;
    for (action, code) in [
        (ExpiryAction::Suspend, "enrol.enrolment_updated"),
        (ExpiryAction::KeepWithoutRole, "enrol.enrolment_updated"),
        (ExpiryAction::Remove, "enrol.enrolment_removed"),
    ] {
        let mut asked = Vec::new();
        for people in [&few, &class] {
            let name = format!("{} of {}", action.as_str(), people.len());
            let instance = w.ended(&name, action, people).await;
            let (expired, queries) = counted(w.enrol.run_expiry()).await;
            let many = people.len();
            let expected = match action {
                ExpiryAction::Suspend => Expired {
                    suspended: many,
                    ..Expired::default()
                },
                ExpiryAction::KeepWithoutRole => Expired {
                    kept_without_role: many,
                    ..Expired::default()
                },
                ExpiryAction::Remove => Expired {
                    removed: many,
                    ..Expired::default()
                },
            };
            assert_eq!(expired.unwrap(), expected);
            assert_eq!(
                w.outcomes(instance).await,
                vec![action.as_str().to_owned(); many],
                "each one with its outcome"
            );
            assert_eq!(w.enrol.run_expiry().await.unwrap(), Expired::default(), "once");
            asked.push(queries);
        }
        assert_eq!(asked[0], asked[1], "the same queries for 2 people and for 30");
        told += 32;
        let each = if action == ExpiryAction::Remove { 32 } else { told };
        assert_eq!(w.told(code).await.0, each, "each one is told");
    }
    let left: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {}.\"grant\" where origin_module = 'enrol'",
        w.db.prefix().schema("access")
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(left, 0, "nobody keeps the role");
    w.drop().await;
}

#[tokio::test]
async fn an_enrolment_that_cannot_end_does_not_keep_the_others_from_ending() {
    let w = world().await;
    let people = w.several("ana", 4).await;
    w.ended("Suspended", ExpiryAction::Suspend, &people).await;
    w.ended("Removed", ExpiryAction::Remove, &people[..1]).await;
    let enrol = w.db.prefix().schema("enrol");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "create function {enrol}.refuse() returns trigger language plpgsql as $$ begin
             if new.account_id = '{}' then raise exception 'refused'; end if; return new; end $$;
         create trigger refuse before insert on {enrol}.expiry_outcome for each row
             execute function {enrol}.refuse()",
        people[1]
    )))
    .execute(w.db.pool())
    .await
    .unwrap();
    assert!(
        w.enrol.run_expiry().await.is_err(),
        "it says that one could not end"
    );
    assert_eq!(w.told("enrol.enrolment_updated").await.0, 3);
    assert_eq!(w.told("enrol.enrolment_removed").await.0, 1);
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "drop trigger refuse on {enrol}.expiry_outcome"
    )))
    .execute(w.db.pool())
    .await
    .unwrap();
    assert_eq!(
        w.enrol.run_expiry().await.unwrap().suspended,
        1,
        "the next run takes the one left"
    );
    w.drop().await;
}
