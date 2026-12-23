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

//! Many people and changes at once: everyone enrols however few connections there are, guesses of a key count even when
//! they arrive together, a method that is turned off takes back its role, what fails halfway leaves nothing, a request is
//! decided once, and the people of a course are read by pages.

use kampus_access::Actor;
use kampus_common::{ErrorKind, PageRequest, Timestamp};
use kampus_courses::{GroupFields, GroupVisibility, Place, SectionFields, Visibility};
use kampus_enrol::{ExpiryAction, Instance, InstanceFields, Joined, Method, Period, RequestId};

use crate::rules::{World, id, world};

impl World {
    /// A method of the course with some fields.
    async fn method(&self, method: Method, fields: InstanceFields, key: Option<&str>) -> Instance {
        self.enrol
            .create_instance(&self.admin, self.course.id, method, fields, key, None)
            .await
            .unwrap()
    }

    /// Some people of the campus.
    async fn people(&self, count: usize) -> Vec<Actor> {
        let mut people = Vec::with_capacity(count);
        for n in 0..count {
            people.push(self.person(&format!("p{n:02}@example.org")).await);
        }
        people
    }

    /// Whether a person takes part in the course.
    async fn takes_part(&self, person: &Actor) -> bool {
        self.enrol
            .is_active_participant(self.course.id, id(person))
            .await
            .unwrap()
    }
}

#[tokio::test]
async fn a_class_that_enrols_at_the_same_moment_is_enrolled_with_few_connections() {
    let w = world().await;
    let open = w
        .method(Method::SelfEnrol, w.fields("Self", "learner"), None)
        .await;
    let class = w.people(18).await;
    let mut joining = Vec::new();
    for person in class {
        let enrol = w.enrol.clone();
        joining.push(tokio::spawn(async move {
            enrol.self_enrol(&person, open.id, None, None, None).await
        }));
    }
    let started = std::time::Instant::now();
    for joined in joining {
        assert!(matches!(joined.await.unwrap(), Ok(Joined::Enrolled { .. })));
    }
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "nobody waits for a connection another one holds"
    );
    w.drop().await;
}

#[tokio::test]
async fn guesses_that_arrive_together_count_one_by_one() {
    let w = world().await;
    let open = w
        .method(
            Method::SelfEnrol,
            w.fields("Self", "learner"),
            Some("physics-2026"),
        )
        .await;
    let eve = w.person("eve@example.org").await;
    let mut guesses = Vec::new();
    for n in 0..20 {
        let enrol = w.enrol.clone();
        guesses.push(tokio::spawn(async move {
            let guess = format!("guess-{n}");
            enrol.self_enrol(&eve, open.id, Some(&guess), None, None).await
        }));
    }
    let mut looked_at = 0;
    for guess in guesses {
        let refused = guess.await.unwrap().unwrap_err();
        match refused.code() {
            "enrol.key_wrong" => looked_at += 1,
            code => assert_eq!(code, "enrol.key_throttled"),
        }
    }
    assert_eq!(
        looked_at, 5,
        "no more keys are compared than when they come in turn"
    );
    w.drop().await;
}

#[tokio::test]
async fn one_address_does_not_guess_with_many_accounts() {
    let w = world().await;
    let open = w
        .method(
            Method::SelfEnrol,
            w.fields("Self", "learner"),
            Some("physics-2026"),
        )
        .await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into {}.\"self_attempt\" (id, instance_id, account_id, address, succeeded)
         select gen_random_uuid(), $1, $2, '192.0.2.7', false from generate_series(1, 50)",
        w.db.prefix().schema("enrol")
    )))
    .bind(open.id.as_uuid())
    .bind(id(&w.person("eve@example.org").await).as_uuid())
    .execute(w.db.pool())
    .await
    .unwrap();
    let ana = w.person("ana@example.org").await;
    let from = async |address: &str| {
        w.enrol
            .self_enrol(&ana, open.id, Some("physics-2026"), None, Some(address))
            .await
    };
    assert_eq!(
        from("192.0.2.7").await.unwrap_err().kind(),
        ErrorKind::RateLimited
    );
    from("192.0.2.8").await.unwrap();
    assert_eq!(w.enrol.purge_attempts().await.unwrap(), 0, "they are recent");
    w.drop().await;
}

#[tokio::test]
async fn a_method_that_is_turned_off_takes_back_its_role_until_it_is_turned_on() {
    let w = world().await;
    let fields = w.fields("Manual", "teacher");
    let manual = w.method(Method::Manual, fields.clone(), None).await;
    let people = w.people(3).await;
    let accounts: Vec<_> = people.iter().map(id).collect();
    w.enrol
        .enrol(&w.admin, manual.id, &accounts, Period::default())
        .await
        .unwrap();
    let turn = async |enabled: bool| {
        let fields = InstanceFields {
            enabled,
            ..fields.clone()
        };
        w.enrol
            .update_instance(&w.admin, manual.id, fields, None)
            .await
            .unwrap();
    };
    assert!(w.teaches(&people[0]).await);
    turn(false).await;
    for person in &people {
        assert!(!w.teaches(person).await && !w.takes_part(person).await);
    }
    turn(true).await;
    for person in &people {
        assert!(w.teaches(person).await && w.takes_part(person).await);
    }
    w.enrol.delete_instance(&w.admin, manual.id, None).await.unwrap();
    for person in &people {
        assert!(!w.teaches(person).await && !w.takes_part(person).await);
    }
    w.drop().await;
}

#[tokio::test]
async fn who_ended_without_the_role_does_not_get_it_back_with_the_others() {
    let w = world().await;
    let fields = InstanceFields {
        expiry_action: ExpiryAction::KeepWithoutRole,
        ..w.fields("Manual", "teacher")
    };
    let manual = w.method(Method::Manual, fields.clone(), None).await;
    let ana = w.person("ana@example.org").await;
    let ended = Period {
        starts_at: Some(Timestamp::parse_rfc3339("2025-09-01T00:00:00Z").unwrap()),
        ends_at: Some(Timestamp::parse_rfc3339("2026-06-30T00:00:00Z").unwrap()),
    };
    w.enrol
        .enrol(&w.admin, manual.id, &[id(&ana)], ended)
        .await
        .unwrap();
    assert_eq!(w.enrol.run_expiry().await.unwrap().kept_without_role, 1);
    for enabled in [false, true] {
        let fields = InstanceFields {
            enabled,
            ..fields.clone()
        };
        w.enrol
            .update_instance(&w.admin, manual.id, fields, None)
            .await
            .unwrap();
    }
    assert!(w.takes_part(&ana).await && !w.teaches(&ana).await);
    w.drop().await;
}

#[tokio::test]
async fn enrolments_that_ended_are_removed_with_their_outcome_and_the_rest_stay() {
    let w = world().await;
    let fields = InstanceFields {
        expiry_action: ExpiryAction::Remove,
        ..w.fields("Manual", "learner")
    };
    let manual = w.method(Method::Manual, fields, None).await;
    let people = w.people(3).await;
    let ended = Period {
        starts_at: Some(Timestamp::parse_rfc3339("2025-09-01T00:00:00Z").unwrap()),
        ends_at: Some(Timestamp::parse_rfc3339("2026-06-30T00:00:00Z").unwrap()),
    };
    let leaving = [id(&people[0]), id(&people[1])];
    w.enrol.enrol(&w.admin, manual.id, &leaving, ended).await.unwrap();
    w.enrol
        .enrol(&w.admin, manual.id, &[id(&people[2])], Period::default())
        .await
        .unwrap();
    assert_eq!(w.enrol.run_expiry().await.unwrap().removed, 2);
    assert_eq!(w.enrol.run_expiry().await.unwrap().removed, 0);
    let left = w
        .enrol
        .participants(&w.admin, w.course.id, false, 500, None)
        .await
        .unwrap();
    assert_eq!(left.len(), 1);
    let outcomes: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {}.\"expiry_outcome\" where action = 'remove'",
        w.db.prefix().schema("enrol")
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(outcomes, 2, "one each");
    w.drop().await;
}

#[tokio::test]
async fn a_key_of_a_group_the_person_cannot_join_enrols_nobody() {
    let w = world().await;
    let hidden = SectionFields {
        title: Some("Staff".to_owned()),
        summary: None,
        visibility: Visibility::Hidden,
    };
    let section = w
        .courses
        .add_section(&w.admin, w.course.id, None, hidden, Place::Last)
        .await
        .unwrap();
    let fields = GroupFields {
        name: "Red".to_owned(),
        code: None,
        description: None,
        section: Some(section.id),
        visibility: GroupVisibility::Everyone,
    };
    let red = w
        .courses
        .create_group(&w.admin, w.course.id, fields)
        .await
        .unwrap();
    let open = w
        .method(Method::SelfEnrol, w.fields("Self", "learner"), None)
        .await;
    w.enrol
        .set_key(&w.admin, open.id, Some(red.id), Some("red-team-2026"))
        .await
        .unwrap();
    let ana = w.person("ana@example.org").await;
    let refused = w
        .enrol
        .self_enrol(&ana, open.id, Some("red-team-2026"), None, None)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "courses.member_not_participant");
    assert!(!w.takes_part(&ana).await, "the refusal leaves nothing behind");
    w.drop().await;
}

#[tokio::test]
async fn a_request_is_decided_once_even_by_two_people_at_once() {
    let w = world().await;
    let fields = InstanceFields {
        requires_approval: true,
        ..w.fields("On request", "learner")
    };
    let asked = w.method(Method::SelfEnrol, fields, None).await;
    let people = w.people(6).await;
    for person in &people {
        let joined = w
            .enrol
            .self_enrol(person, asked.id, None, None, None)
            .await
            .unwrap();
        let Joined::Requested { request } = joined else {
            panic!("a request");
        };
        let decide = |request: RequestId, approve: bool| {
            let (enrol, admin) = (w.enrol.clone(), w.admin);
            tokio::spawn(async move { enrol.decide_request(&admin, request, approve, None).await })
        };
        let (yes, no) = (decide(request, true), decide(request, false));
        let (yes, no) = (yes.await.unwrap(), no.await.unwrap());
        assert!(yes.is_ok() != no.is_ok(), "one of the two decides");
        assert_eq!(w.takes_part(person).await, yes.is_ok());
    }
    w.drop().await;
}

#[tokio::test]
async fn the_people_of_a_course_are_read_by_name_a_page_at_a_time() {
    let w = world().await;
    let manual = w
        .method(Method::Manual, w.fields("Manual", "learner"), None)
        .await;
    let people = w.people(5).await;
    let accounts: Vec<_> = people.iter().map(id).collect();
    w.enrol
        .enrol(&w.admin, manual.id, &accounts, Period::default())
        .await
        .unwrap();
    let read = async |search: Option<&str>, after: Option<String>| {
        let page = PageRequest::new(Some(2), after.as_deref()).unwrap();
        w.enrol
            .participants_page(&w.admin, w.course.id, true, search, &page)
            .await
            .unwrap()
    };
    let mut names = Vec::new();
    let mut after = None;
    loop {
        let page = read(None, after).await;
        assert!(page.items.len() <= 2);
        names.extend(page.items.into_iter().map(|p| p.name));
        after = page.next.map(|cursor| cursor.encode());
        if after.is_none() {
            break;
        }
    }
    assert_eq!(names.len(), 5);
    assert!(names.is_sorted(), "{names:?}");
    let found = read(Some(&names[3].to_uppercase()), None).await;
    assert_eq!((found.items.len(), found.next), (1, None));
    let page = PageRequest::default();
    let denied = w
        .enrol
        .participants_page(&people[0], w.course.id, true, None, &page)
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    w.drop().await;
}

#[tokio::test]
async fn erasing_a_person_takes_what_they_wrote_and_purging_takes_the_rest() {
    let w = world().await;
    let fields = InstanceFields {
        requires_approval: true,
        ..w.fields("On request", "learner")
    };
    let asked = w.method(Method::SelfEnrol, fields, Some("physics-2026")).await;
    let ana = w.person("ana@example.org").await;
    let joined = w
        .enrol
        .self_enrol(
            &ana,
            asked.id,
            Some("physics-2026"),
            Some("My son is ill"),
            Some("192.0.2.7"),
        )
        .await
        .unwrap();
    let Joined::Requested { request } = joined else {
        panic!("a request");
    };
    w.enrol
        .decide_request(&w.admin, request, true, None)
        .await
        .unwrap();
    let kept = w.enrol.personal_data(id(&ana)).await.unwrap();
    assert_eq!(kept["self_attempt"][0]["address"], "192.0.2.7");
    assert_eq!(kept["enrolment"].as_array().unwrap().len(), 1);

    w.enrol.erase_personal_data(id(&ana), false).await.unwrap();
    let kept = w.enrol.personal_data(id(&ana)).await.unwrap();
    assert_eq!(kept["self_attempt"], serde_json::json!([]));
    assert!(kept["request"][0]["message"].is_null());
    assert!(w.takes_part(&ana).await, "the enrolment is part of the record");
    w.enrol.erase_personal_data(id(&ana), true).await.unwrap();
    assert!(!w.takes_part(&ana).await);
    w.drop().await;
}
