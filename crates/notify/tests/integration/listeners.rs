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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What other modules cause: a grade the person may see is announced, a hidden one is not, a state a teacher
//! decides is announced, and a listener that runs twice for the same event notifies once.

use kampus_common::Timestamp;
use kampus_enrol::{ExpiryAction, InstanceFields, Joined, Method, RequestId};
use kampus_module::{Event, EventRun, ServiceContext};
use kampus_notify::observers::LISTENERS;
use kampus_progress::{RuleKind, State};
use kampus_records::{GradeWrite, RecordFields, Source};
use kampus_users::ProfileFields;
use rust_decimal::Decimal;
use serde_json::json;

use crate::world::{World, who, world};

/// An event as a listener receives it.
fn event(code: &str, payload: serde_json::Value) -> Event {
    Event {
        id: uuid::Uuid::now_v7(),
        code: code.to_owned(),
        version: 1,
        scope: None,
        actor: None,
        object: None,
        payload,
        occurred_at: Timestamp::from_offset_date_time(time::OffsetDateTime::now_utc()),
        depth: 0,
    }
}

/// The services listeners read.
fn services(w: &World) -> ServiceContext {
    ServiceContext::default()
        .with(w.records.clone())
        .with(w.notify.clone())
        .with(w.activities.clone())
        .with(w.progress.clone())
        .with(w.courses.clone())
        .with(w.enrol.clone())
        .with(w.users.clone())
        .with(w.identity.clone())
}

/// Runs the listener of an event name.
async fn run(w: &World, name: &str, event: &Event) {
    let listener = LISTENERS.iter().find(|l| l.name == name).unwrap();
    let services = services(w);
    (listener.run)(EventRun {
        event,
        module: "notify",
        services: &services,
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_new_grade_is_announced_only_when_the_person_may_see_it() {
    let w = world().await;
    let lea = who(&w.lea);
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
    w.records
        .set_grades(
            &w.admin,
            record.id,
            vec![GradeWrite {
                account: lea,
                raw: Some(Decimal::from(7)),
                text: None,
                feedback: None,
            }],
            Source::Teacher,
        )
        .await
        .unwrap();
    let grade_event = event(
        "records.grade_changed",
        json!({ "record": record.id, "course": w.course.id, "account": lea }),
    );
    run(&w, "notify_grade_posted", &grade_event).await;
    run(&w, "notify_grade_posted", &grade_event).await;
    let inbox = w.notify.inbox(&w.lea, false, 10, None).await.unwrap();
    assert_eq!(inbox.notifications.len(), 1, "the same event notifies once");
    assert_eq!(inbox.notifications[0].type_code, "records.grade_posted");
    assert_eq!(inbox.notifications[0].payload["course"], json!(w.course.id));
    assert_eq!(inbox.notifications[0].payload["about"], "Quiz");
    assert_eq!(
        inbox.notifications[0].payload["course_name"],
        json!(w.course.full_name)
    );

    let empty = GradeWrite {
        account: lea,
        raw: None,
        text: None,
        feedback: None,
    };
    w.records
        .set_grades(&w.admin, record.id, vec![empty], Source::Teacher)
        .await
        .unwrap();
    let taken_event = event(
        "records.grade_changed",
        json!({ "record": record.id, "course": w.course.id, "account": lea }),
    );
    run(&w, "notify_grade_posted", &taken_event).await;
    let inbox = w.notify.inbox(&w.lea, false, 10, None).await.unwrap();
    assert_eq!(
        inbox.notifications.len(),
        1,
        "a grade taken away is not announced"
    );

    let later = Timestamp::parse_rfc3339("2099-01-01T00:00:00Z").unwrap();
    w.records
        .set_grade_hidden(&w.admin, record.id, lea, Some(later))
        .await
        .unwrap();
    let hidden_event = event(
        "records.grade_changed",
        json!({ "record": record.id, "course": w.course.id, "account": lea }),
    );
    run(&w, "notify_grade_posted", &hidden_event).await;
    assert_eq!(
        w.notify
            .inbox(&w.lea, false, 10, None)
            .await
            .unwrap()
            .notifications
            .len(),
        1,
        "a hidden grade is not announced"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_state_decided_by_a_teacher_is_announced() {
    let w = world().await;
    let lea = who(&w.lea);
    let page = w.page("Lab").await;
    w.progress
        .define_rules(&w.admin, page.id, vec![RuleKind::Submit])
        .await
        .unwrap();
    w.progress
        .set_exception(&w.admin, page.id, lea, State::Done, "Handed in on paper")
        .await
        .unwrap();
    let decided = event(
        "progress.exception_changed",
        json!({ "module": page.id, "course": w.course.id, "account": lea, "state": "done" }),
    );
    run(&w, "notify_state_decided", &decided).await;
    let inbox = w.notify.inbox(&w.lea, false, 10, None).await.unwrap();
    assert_eq!(inbox.notifications.len(), 1);
    assert_eq!(inbox.notifications[0].type_code, "progress.state_decided");
    assert_eq!(inbox.notifications[0].payload["state"], "done");
    assert_eq!(inbox.notifications[0].payload["about"], "Lab");
    w.drop().await;
}

/// Asks to join the course with a method that waits for an approval, as a person.
async fn ask(w: &World, name: &str, person: &kampus_access::Actor) -> RequestId {
    let access = kampus_access::Access::new(w.db.clone(), std::sync::Arc::new(kampus_common::SystemClock));
    let mut conn = w.db.pool().acquire().await.unwrap();
    let role = access
        .campus_role_in(&mut conn, w.campus, "learner")
        .await
        .unwrap();
    drop(conn);
    let fields = InstanceFields {
        name: name.to_owned(),
        role: Some(role),
        enabled: true,
        open_from: None,
        open_until: None,
        default_days: None,
        capacity: None,
        requires_approval: true,
        expiry_action: ExpiryAction::Suspend,
    };
    let instance = w
        .enrol
        .create_instance(&w.admin, w.course.id, Method::SelfEnrol, fields, None, None)
        .await
        .unwrap();
    let joined = w.enrol.self_enrol(person, instance.id, None, None, None).await;
    let Joined::Requested { request } = joined.unwrap() else {
        panic!("a request");
    };
    request
}

#[tokio::test]
async fn the_decision_on_a_request_is_told_once_with_its_reason_in_the_language_of_the_person() {
    let mut w = world().await;
    w.notify = w.notify.clone().with_modules(&[&kampus_enrol::MODULE]);
    let fields = ProfileFields {
        given_name: None,
        family_name: None,
        display_name: None,
        language_code: Some("es".to_owned()),
        time_zone: None,
    };
    w.users
        .update_profile(&w.lea, who(&w.lea), fields, None)
        .await
        .unwrap();
    let full = "The group is full until May";
    for (person, name, approve, reason, expected) in [
        (&w.lea, "First", false, Some(full), "enrol.request_rejected"),
        (&w.max, "Second", true, None, "enrol.request_approved"),
    ] {
        for code in ["enrol.request_approved", "enrol.request_rejected"] {
            w.notify
                .set_preference(person, code, "email", true)
                .await
                .unwrap();
        }
        let request = ask(&w, name, person).await;
        w.enrol
            .decide_request(&w.admin, request, approve, reason)
            .await
            .unwrap();
        let decided = event(
            "enrol.request_decided",
            json!({ "request": request, "course": w.course.id, "account": who(person), "approved": approve }),
        );
        run(&w, "notify_request_decided", &decided).await;
        run(&w, "notify_request_decided", &decided).await;
        let inbox = w.notify.inbox(person, false, 10, None).await.unwrap();
        assert_eq!(inbox.notifications.len(), 1, "one decision is told once");
        assert_eq!(inbox.notifications[0].type_code, expected);
        assert_eq!(inbox.notifications[0].payload["reason"], json!(reason));
    }
    assert_eq!(w.notify.deliver(&services(&w)).await.unwrap(), 2);
    let sent = w.email.sent();
    let to = |address: &str| sent.iter().find(|m| m.to == [address]).unwrap();
    let rejected = to("lea@example.org");
    assert_eq!(
        rejected.subject,
        "Se ha rechazado su solicitud para unirse a un curso"
    );
    assert_eq!(
        rejected.body,
        format!("Se ha rechazado su solicitud para unirse a Physics I.\n\n{full}")
    );
    assert_eq!(
        to("max@example.org").body,
        "Your request to join Physics I has been approved. Open the campus to enter the course."
    );
    w.drop().await;
}
