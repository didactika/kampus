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

//! The inbox and the preferences: a notification reaches a person when they receive its type, once for each
//! cause, and a required type cannot be turned off.

use kampus_common::ErrorKind;
use kampus_module::{Module, NotificationTypeDeclaration};
use serde_json::json;

use crate::world::{who, world};

/// A type nobody can turn off.
const ANNOUNCEMENT: &str = "news.announcement";

/// A module that declares one required type.
pub(crate) static NEWS_MODULE: Module = Module {
    name: "news",
    notification_types: &[NotificationTypeDeclaration {
        code: ANNOUNCEMENT,
        summary: "An announcement of the campus",
        channels: &["inbox"],
        required: true,
    }],
    ..kampus_records::MODULE
};

#[tokio::test]
async fn a_notification_reaches_the_inbox_once_per_cause_and_is_read_newest_first() {
    let w = world().await;
    let lea = who(&w.lea);
    let first = w
        .notify
        .notify("records.grade_posted", lea, json!({ "n": 1 }), Some("event-1"))
        .await
        .unwrap()
        .unwrap();
    assert!(
        w.notify
            .notify("records.grade_posted", lea, json!({ "n": 1 }), Some("event-1"))
            .await
            .unwrap()
            .is_none(),
        "the same cause notifies once"
    );
    w.notify
        .notify("records.grade_posted", lea, json!({ "n": 2 }), Some("event-2"))
        .await
        .unwrap();
    w.notify
        .notify("progress.state_decided", lea, json!({ "n": 3 }), None)
        .await
        .unwrap();

    let page = w.notify.inbox(&w.lea, false, 2, None).await.unwrap();
    assert_eq!(page.notifications.len(), 2);
    assert_eq!(page.unread, 3);
    assert_eq!(page.notifications[0].payload["n"], 3, "newest first");
    let next = w.notify.inbox(&w.lea, false, 2, page.next).await.unwrap();
    assert_eq!(next.notifications.len(), 1);
    assert_eq!(next.notifications[0].id, first.id);
    assert!(next.next.is_none());

    let read = w.notify.mark_read(&w.lea, first.id).await.unwrap();
    assert!(read.read_at.is_some());
    assert_eq!(
        w.notify.mark_read(&w.lea, first.id).await.unwrap().read_at,
        read.read_at
    );
    let unread = w.notify.inbox(&w.lea, true, 10, None).await.unwrap();
    assert_eq!(unread.notifications.len(), 2);
    assert_eq!(unread.unread, 2);
    assert_eq!(w.notify.mark_all_read(&w.lea).await.unwrap(), 2);
    assert_eq!(w.notify.inbox(&w.lea, true, 10, None).await.unwrap().unread, 0);

    let theirs = w.notify.mark_read(&w.max, first.id).await.unwrap_err();
    assert_eq!(
        theirs.kind(),
        ErrorKind::NotFound,
        "nobody reads the notifications of others"
    );
    assert_eq!(
        w.notify
            .inbox(&w.max, false, 10, None)
            .await
            .unwrap()
            .notifications
            .len(),
        0
    );
    let unknown = w
        .notify
        .notify("nobody.declared_this", lea, json!({}), None)
        .await
        .unwrap_err();
    assert_eq!(unknown.code(), "notify.type_unknown");
    w.drop().await;
}

#[tokio::test]
async fn a_person_turns_types_off_except_the_required_ones() {
    let w = world().await;
    let lea = who(&w.lea);
    let all = w.notify.preferences(&w.lea).await.unwrap();
    let codes: Vec<_> = all
        .iter()
        .filter(|p| p.channel == "inbox")
        .map(|p| (p.type_code.as_str(), p.enabled, p.required))
        .collect();
    assert_eq!(
        codes,
        [
            ("enrol.request_approved", true, false),
            ("enrol.request_rejected", true, false),
            (ANNOUNCEMENT, true, true),
            ("notify.message_received", true, false),
            ("progress.course_completed", true, false),
            ("progress.state_decided", true, false),
            ("records.grade_posted", true, false),
        ]
    );

    let off = w
        .notify
        .set_preference(&w.lea, "records.grade_posted", "inbox", false)
        .await
        .unwrap();
    assert!(!off.enabled);
    assert!(
        w.notify
            .notify("records.grade_posted", lea, json!({}), None)
            .await
            .unwrap()
            .is_none(),
        "a type turned off is not delivered"
    );
    assert!(
        w.notify
            .notify("records.grade_posted", who(&w.max), json!({}), None)
            .await
            .unwrap()
            .is_some(),
        "and only for the person who turned it off"
    );
    w.notify
        .set_preference(&w.lea, "records.grade_posted", "inbox", true)
        .await
        .unwrap();
    assert!(
        w.notify
            .notify("records.grade_posted", lea, json!({}), None)
            .await
            .unwrap()
            .is_some()
    );

    let required = w
        .notify
        .set_preference(&w.lea, ANNOUNCEMENT, "inbox", false)
        .await
        .unwrap_err();
    assert_eq!(required.code(), "notify.preference_invalid");
    let channel = w
        .notify
        .set_preference(&w.lea, "records.grade_posted", "carrier_pigeon", true)
        .await
        .unwrap_err();
    assert_eq!(channel.kind(), ErrorKind::Validation);
    let unknown = w
        .notify
        .set_preference(&w.lea, "nobody.declared_this", "inbox", true)
        .await
        .unwrap_err();
    assert_eq!(unknown.kind(), ErrorKind::NotFound);
    w.drop().await;
}

#[tokio::test]
async fn erasing_the_data_of_a_person_deletes_only_their_notifications() {
    let w = world().await;
    w.notify
        .notify("records.grade_posted", who(&w.lea), json!({ "n": 1 }), None)
        .await
        .unwrap();
    w.notify
        .notify("records.grade_posted", who(&w.max), json!({ "n": 1 }), None)
        .await
        .unwrap();
    let report = w.notify.erase_personal_data(who(&w.lea)).await.unwrap();
    assert_eq!(report["deleted"]["notification"], 1);
    assert_eq!(
        w.notify
            .inbox(&w.lea, false, 10, None)
            .await
            .unwrap()
            .notifications
            .len(),
        0
    );
    assert_eq!(
        w.notify
            .inbox(&w.max, false, 10, None)
            .await
            .unwrap()
            .notifications
            .len(),
        1
    );
    w.drop().await;
}

#[tokio::test]
async fn old_notifications_go_as_the_campus_says_and_a_page_goes_on_after_one_that_is_gone() {
    let w = world().await;
    // Notifications of today and of ten, twenty and four hundred days ago, whose ids tell the same time.
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into {schema}.notification (id, type_code, recipient_id, payload, created_at)
         select (lpad(to_hex((extract(epoch from at) * 1000)::bigint), 12, '0') || '7000800000000000000' || n)::uuid,
             'notify.message_received', '{lea}', '{{}}', at
         from (select n, now() - make_interval(days => d) as at from unnest(array[1, 2, 3, 4], array[0, 10, 20, 400]) as t(n, d)) x;
         insert into {schema}.delivery (notification_id, channel) select id, 'email' from {schema}.notification;",
        schema = w.db.prefix().schema("notify"),
        lea = who(&w.lea).as_uuid()
    )))
    .execute(w.db.pool())
    .await
    .unwrap();
    let days = |inbox: kampus_notify::Inbox| inbox.notifications.len();
    assert_eq!(
        w.notify.purge_notifications().await.unwrap(),
        1,
        "a year is kept unless it is said otherwise"
    );
    let first = w.notify.inbox(&w.lea, false, 2, None).await.unwrap();
    let after = first.notifications[0].id;
    w.set("notify.notification_retention_days", json!(15)).await;
    assert_eq!(w.notify.purge_notifications().await.unwrap(), 1);
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from {}.notification where id = $1",
        w.db.prefix().schema("notify")
    )))
    .bind(after.as_uuid())
    .execute(w.db.pool())
    .await
    .unwrap();
    let next = w.notify.inbox(&w.lea, false, 10, Some(after)).await.unwrap();
    assert_eq!(days(next), 1, "what is older than the one that is gone");
    w.set("notify.notification_retention_days", json!(0)).await;
    assert_eq!(w.notify.purge_notifications().await.unwrap(), 0);
    let deliveries: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {}.delivery",
        w.db.prefix().schema("notify")
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(deliveries, 1, "each took its deliveries with it");
    w.drop().await;
}

#[tokio::test]
async fn many_people_are_told_the_same_thing_once_each_and_only_where_they_want_it() {
    let w = world().await;
    let (lea, max) = (who(&w.lea), who(&w.max));
    w.notify
        .set_preference(&w.lea, "progress.state_decided", "inbox", false)
        .await
        .unwrap();
    let payload = json!({ "about": "A survey" });
    let tell = |people: Vec<kampus_access::PrincipalId>| {
        let (notify, payload, campus) = (w.notify.clone(), payload.clone(), w.campus);
        async move {
            notify
                .notify_people(
                    "progress.state_decided",
                    (campus, &people),
                    &payload,
                    "reminder-1",
                )
                .await
                .unwrap()
        }
    };
    assert_eq!(tell(vec![max]).await, 1);
    assert_eq!(tell(vec![max]).await, 0, "the same cause notifies once");
    assert_eq!(tell(vec![]).await, 0);
    tell(vec![lea, max]).await;
    let of = async |person| {
        w.notify
            .inbox(person, false, 10, None)
            .await
            .unwrap()
            .notifications
    };
    assert_eq!(of(&w.max).await.len(), 1);
    assert_eq!(of(&w.max).await[0].payload, payload);
    assert!(of(&w.lea).await.is_empty(), "turned off in their inbox");
    w.drop().await;
}
