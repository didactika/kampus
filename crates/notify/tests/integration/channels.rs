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

//! Channels: a person who turns email or push on receives a notification there through a delivery job, with
//! the template of their campus; a campus default that is locked cannot be changed; a delivery without an
//! address, or one the mail server refuses for good, is given up; devices their push service says are gone
//! are forgotten.

use std::sync::Arc;

use kampus_common::ErrorKind;
use kampus_mail::{Mail, Mailer};
use kampus_module::ServiceContext;
use kampus_notify::ports::transport::{MailTransport, PushTransport};
use kampus_notify::service::channel::{CampusDefault, PushSubscription, Template};
use kampus_push::{Device, Outcome, Pusher};
use serde_json::json;

use crate::world::{World, who, world};

/// The type these tests notify.
const GRADE: &str = "records.grade_posted";

/// The services a delivery reads.
fn services(w: &World) -> ServiceContext {
    ServiceContext::default().with(w.identity.clone())
}

#[tokio::test]
async fn an_email_goes_out_with_the_template_of_the_campus() {
    let w = world().await;
    w.notify
        .set_preference(&w.lea, GRADE, "email", true)
        .await
        .unwrap();
    w.notify
        .set_template(
            &w.admin,
            w.campus,
            Template {
                type_code: GRADE.to_owned(),
                channel: "email".to_owned(),
                locale: "EN".to_owned(),
                subject: "New grade in {{course}}".to_owned(),
                body: "{{summary}}: {{record}}".to_owned(),
            },
        )
        .await
        .unwrap();
    assert_eq!(
        w.notify.templates(&w.lea, w.campus).await.unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    w.notify
        .notify(
            GRADE,
            who(&w.lea),
            json!({ "course": "Physics", "record": "Quiz" }),
            Some("e1"),
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(w.notify.deliver(&services(&w)).await.unwrap(), 1);
    let sent = w.email.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].to, ["lea@example.org"]);
    assert_eq!(sent[0].subject, "New grade in Physics");
    assert!(sent[0].body.ends_with(": Quiz"), "{}", sent[0].body);
    assert_eq!(w.notify.deliver(&services(&w)).await.unwrap(), 0, "sent once");
    w.drop().await;
}

#[tokio::test]
async fn push_reaches_the_devices_of_a_person_and_waits_for_none_without_them() {
    let w = world().await;
    w.notify
        .set_preference(&w.lea, GRADE, "push", true)
        .await
        .unwrap();
    w.notify
        .notify(GRADE, who(&w.lea), json!({}), Some("e1"))
        .await
        .unwrap();
    w.notify.deliver(&services(&w)).await.unwrap();
    assert!(w.push.sent().is_empty(), "no device: the delivery is given up");

    let refused = w
        .notify
        .register_push(
            &w.lea,
            PushSubscription {
                id: None,
                endpoint: "http://push.example.org/1".to_owned(),
                p256dh: "key".to_owned(),
                auth: "secret".to_owned(),
            },
        )
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "notify.push_invalid");
    let phone = w
        .notify
        .register_push(
            &w.lea,
            PushSubscription {
                id: None,
                endpoint: "https://push.example.org/1".to_owned(),
                p256dh: "key".to_owned(),
                auth: "secret".to_owned(),
            },
        )
        .await
        .unwrap();
    w.notify
        .notify(GRADE, who(&w.lea), json!({}), Some("e2"))
        .await
        .unwrap();
    w.notify.deliver(&services(&w)).await.unwrap();
    assert_eq!(w.push.sent()[0].to, ["https://push.example.org/1"]);
    w.notify.remove_push(&w.lea, phone.id.unwrap()).await.unwrap();
    assert_eq!(w.notify.push_subscriptions(&w.lea).await.unwrap().len(), 0);
    w.drop().await;
}

#[tokio::test]
async fn a_person_keeps_their_latest_devices_and_no_more_than_the_limit() {
    let w = world().await;
    let most = usize::try_from(kampus_notify::service::channel::MAX_DEVICES).unwrap();
    for n in 0..most + 3 {
        device(&w, &w.notify, &format!("https://push.example.org/{n}")).await;
    }
    let kept = w.notify.push_subscriptions(&w.lea).await.unwrap();
    assert_eq!(kept.len(), most);
    assert_eq!(kept[0].endpoint, "https://push.example.org/3");
    w.drop().await;
}

#[tokio::test]
async fn a_message_reaches_each_member_on_the_channels_they_receive_it_through() {
    let w = world().await;
    device(&w, &w.notify, "https://push.example.org/lea").await;
    w.notify
        .set_preference(&w.lea, "notify.message_received", "inbox", false)
        .await
        .unwrap();
    w.notify
        .set_preference(&w.max, "notify.message_received", "push", false)
        .await
        .unwrap();
    let opened = w
        .notify
        .open_conversation(
            &w.admin,
            kampus_notify::service::conversation::Opening::Group {
                title: "Lab".to_owned(),
                members: vec![who(&w.lea).as_uuid(), who(&w.max).as_uuid()],
            },
        )
        .await
        .unwrap();
    let sent = w
        .notify
        .send_message(&w.admin, opened.id, "At five", &[])
        .await
        .unwrap();
    assert_eq!(w.notify.announce_message(sent.id).await.unwrap(), 2);
    w.notify.deliver(&services(&w)).await.unwrap();
    let pushed: Vec<_> = w.push.sent().iter().flat_map(|e| e.to.clone()).collect();
    assert_eq!(pushed, ["https://push.example.org/lea"]);
    let inbox = async |person| {
        w.notify
            .inbox(person, false, 10, None)
            .await
            .unwrap()
            .notifications
            .len()
    };
    assert_eq!((inbox(&w.lea).await, inbox(&w.max).await), (0, 1));
    w.drop().await;
}

#[tokio::test]
async fn a_locked_default_of_the_campus_wins_over_the_person() {
    let w = world().await;
    w.notify
        .set_campus_default(
            &w.admin,
            w.campus,
            CampusDefault {
                type_code: GRADE.to_owned(),
                channel: "email".to_owned(),
                enabled: true,
                locked: true,
            },
        )
        .await
        .unwrap();
    let email = |prefs: &[kampus_notify::Preference]| {
        prefs
            .iter()
            .find(|p| p.type_code == GRADE && p.channel == "email")
            .cloned()
            .unwrap()
    };
    let seen = email(&w.notify.preferences(&w.max).await.unwrap());
    assert!(seen.enabled && seen.locked);
    assert_eq!(
        w.notify
            .set_preference(&w.max, GRADE, "email", false)
            .await
            .unwrap_err()
            .code(),
        "notify.preference_locked"
    );
    w.notify
        .set_campus_default(
            &w.admin,
            w.campus,
            CampusDefault {
                type_code: GRADE.to_owned(),
                channel: "email".to_owned(),
                enabled: false,
                locked: false,
            },
        )
        .await
        .unwrap();
    assert!(!email(&w.notify.preferences(&w.max).await.unwrap()).enabled);
    w.notify
        .set_preference(&w.max, GRADE, "email", true)
        .await
        .unwrap();
    assert!(
        email(&w.notify.preferences(&w.max).await.unwrap()).enabled,
        "the choice of the person wins over a default that is not locked"
    );
    assert_eq!(
        w.notify
            .set_campus_default(
                &w.lea,
                w.campus,
                CampusDefault {
                    type_code: GRADE.to_owned(),
                    channel: "email".to_owned(),
                    enabled: true,
                    locked: true,
                },
            )
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    w.drop().await;
}

/// A mail server that answers every message with an error of a code, and counts them; those of a refusal for good are
/// of validation.
#[derive(Debug)]
struct Refusing(&'static str, std::sync::atomic::AtomicU32);

impl Refusing {
    /// The server that answers with a code.
    fn with(code: &'static str) -> Arc<Self> {
        Arc::new(Self(code, std::sync::atomic::AtomicU32::new(0)))
    }
}

#[async_trait::async_trait]
impl Mailer for Refusing {
    async fn send(&self, _: &Mail) -> kampus_common::Result<()> {
        self.1.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Err(if self.0 == "mail.rejected" {
            kampus_common::Error::validation(self.0, vec![kampus_common::FieldError::new("to", "rejected")])
        } else {
            kampus_common::Error::unavailable(self.0)
        })
    }

    async fn check(&self) -> kampus_common::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn email_goes_through_the_mail_port_and_a_refusal_for_good_is_not_tried_again() {
    let w = world().await;
    let notify = w.notify.clone().with_transports(
        Arc::new(MailTransport::new(Refusing::with("mail.rejected"))),
        w.push.clone(),
    );
    notify.set_preference(&w.lea, GRADE, "email", true).await.unwrap();
    notify
        .notify(GRADE, who(&w.lea), json!({}), Some("e1"))
        .await
        .unwrap();
    assert_eq!(notify.deliver(&services(&w)).await.unwrap(), 1);
    let (state, error): (String, Option<String>) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select state, last_error from {}.\"delivery\" where channel = 'email'",
        w.db.prefix().schema("notify")
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(
        (state.as_str(), error.as_deref()),
        ("dead", Some("mail.rejected"))
    );
    let told: serde_json::Value = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select payload from {}.\"event\" where type_code = 'notify.delivery_dead'",
        w.db.prefix().schema("events")
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(told["channel"], "email");
    assert_eq!(told["error"], "mail.rejected");
    assert_eq!(told["recipient"], json!(who(&w.lea).as_uuid()));
    w.drop().await;
}

/// The states, attempts and errors of the deliveries by email.
async fn mails(w: &World) -> Vec<(String, i32, Option<String>)> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select state, attempts, last_error from {}.\"delivery\" where channel = 'email' order by notification_id",
        w.db.prefix().schema("notify")
    )))
    .fetch_all(w.db.pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn mail_waits_while_the_server_or_the_configuration_fails_and_ends_only_by_its_own_attempts() {
    let w = world().await;
    w.notify
        .set_preference(&w.lea, GRADE, "email", true)
        .await
        .unwrap();
    for cause in ["e1", "e2", "e3"] {
        w.notify
            .notify(GRADE, who(&w.lea), json!({}), Some(cause))
            .await
            .unwrap();
    }
    let due = async || {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "update {}.\"delivery\" set next_attempt_at = now() - interval '1 second' where state = 'pending'",
            w.db.prefix().schema("notify")
        )))
        .execute(w.db.pool())
        .await
        .unwrap();
    };
    let through = |server: &Arc<Refusing>| {
        w.notify
            .clone()
            .with_transports(Arc::new(MailTransport::new(server.clone())), w.push.clone())
    };
    let asked = |server: &Arc<Refusing>| server.1.load(std::sync::atomic::Ordering::SeqCst);
    let run = std::time::Duration::from_secs(60);

    let unusable = Refusing::with("mail.unusable");
    for _ in 0..7 {
        due().await;
        through(&unusable).deliver_due(&services(&w), run).await.unwrap();
    }
    assert_eq!(
        asked(&unusable),
        7,
        "one try a run tells that the server sends nothing"
    );
    assert!(
        mails(&w)
            .await
            .iter()
            .all(|(state, attempts, _)| state == "pending" && *attempts == 0)
    );

    let misconfigured = Refusing::with("mail.misconfigured");
    for _ in 0..7 {
        due().await;
        through(&misconfigured)
            .deliver_due(&services(&w), run)
            .await
            .unwrap();
    }
    assert_eq!(asked(&misconfigured), 21, "each message on its own");
    assert!(
        mails(&w)
            .await
            .iter()
            .all(|(state, attempts, error)| state == "pending"
                && *attempts == 0
                && error.as_deref() == Some("mail.misconfigured"))
    );

    let failing = Refusing::with("mail.failed");
    for _ in 0..5 {
        due().await;
        through(&failing).deliver_due(&services(&w), run).await.unwrap();
    }
    assert!(
        mails(&w)
            .await
            .iter()
            .all(|(state, attempts, _)| state == "dead" && *attempts == 5)
    );
    w.drop().await;
}

/// Push services where every device whose endpoint ends in `gone` is gone, and the others take messages.
#[derive(Debug, Default)]
struct Services {
    /// The endpoints delivered to, oldest first.
    delivered: std::sync::Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl Pusher for Services {
    async fn push(&self, device: &Device, payload: &[u8]) -> kampus_common::Result<Outcome> {
        let message: serde_json::Value = serde_json::from_slice(payload).unwrap();
        assert!(
            message["title"].is_string() && message["body"].is_string(),
            "{message}"
        );
        if device.endpoint.ends_with("gone") {
            return Ok(Outcome::Gone);
        }
        self.delivered.lock().unwrap().push(device.endpoint.clone());
        Ok(Outcome::Delivered)
    }

    fn public_key(&self) -> String {
        "the key".to_owned()
    }
}

/// Registers a device of a person.
async fn device(w: &World, notify: &kampus_notify::Notify, endpoint: &str) {
    notify
        .register_push(
            &w.lea,
            PushSubscription {
                id: None,
                endpoint: endpoint.to_owned(),
                p256dh: "key".to_owned(),
                auth: "secret".to_owned(),
            },
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn push_goes_through_the_push_port_and_devices_that_are_gone_are_forgotten() {
    let w = world().await;
    assert_eq!(w.notify.push_key().unwrap_err().code(), "notify.push_unavailable");
    let pusher = Arc::new(Services::default());
    let notify = w
        .notify
        .clone()
        .with_transports(w.email.clone(), Arc::new(PushTransport::new(pusher.clone())));
    assert_eq!(notify.push_key().unwrap(), "the key");
    notify.set_preference(&w.lea, GRADE, "push", true).await.unwrap();
    device(&w, &notify, "https://push.example.org/phone").await;
    device(&w, &notify, "https://push.example.org/old-gone").await;
    notify
        .notify(GRADE, who(&w.lea), json!({}), Some("e1"))
        .await
        .unwrap();
    notify.deliver(&services(&w)).await.unwrap();
    assert_eq!(
        *pusher.delivered.lock().unwrap(),
        ["https://push.example.org/phone"]
    );
    let left: Vec<_> = notify
        .push_subscriptions(&w.lea)
        .await
        .unwrap()
        .into_iter()
        .map(|s| s.endpoint)
        .collect();
    assert_eq!(
        left,
        ["https://push.example.org/phone"],
        "the device that is gone is forgotten"
    );

    w.notify
        .remove_push(
            &w.lea,
            notify.push_subscriptions(&w.lea).await.unwrap()[0].id.unwrap(),
        )
        .await
        .unwrap();
    device(&w, &notify, "https://push.example.org/last-gone").await;
    notify
        .notify(GRADE, who(&w.lea), json!({}), Some("e2"))
        .await
        .unwrap();
    notify.deliver(&services(&w)).await.unwrap();
    let error: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select d.last_error from {s}.\"delivery\" d join {s}.\"notification\" n on n.id = d.notification_id
         where d.channel = 'push' and d.state = 'dead'",
        s = w.db.prefix().schema("notify")
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(
        error.as_deref(),
        Some("notify.no_address"),
        "nobody is left to receive it"
    );
    assert_eq!(notify.push_subscriptions(&w.lea).await.unwrap().len(), 0);
    w.drop().await;
}

#[tokio::test]
async fn a_template_and_a_default_are_of_a_type_and_a_channel_there_are() {
    let w = world().await;
    let template = |channel: &str, locale: &str, subject: &str, body: &str| Template {
        type_code: GRADE.to_owned(),
        channel: channel.to_owned(),
        locale: locale.to_owned(),
        subject: subject.to_owned(),
        body: body.to_owned(),
    };
    let long = "x".repeat(100_000);
    for (written, fields) in [
        (template("inbox", "en", "Grade", "Read it"), vec!["channel"]),
        (template("email", "en_GB!", "Grade", "Read it"), vec!["locale"]),
        (template("email", "en", " ", "Read it"), vec!["subject"]),
        (
            template("pigeon", "", &long, &long),
            vec!["channel", "locale", "subject", "body"],
        ),
    ] {
        let refused = w
            .notify
            .set_template(&w.admin, w.campus, written)
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "notify.template_invalid");
        let wrong: Vec<&str> = refused.fields().iter().map(|f| f.field.as_str()).collect();
        assert_eq!(wrong, fields);
    }
    assert_eq!(w.notify.templates(&w.admin, w.campus).await.unwrap().len(), 0);
    let default = |type_code: &str, channel: &str| CampusDefault {
        type_code: type_code.to_owned(),
        channel: channel.to_owned(),
        enabled: true,
        locked: false,
    };
    for (given, code) in [
        (default(GRADE, "pigeon"), "notify.default_invalid"),
        (default("notify.nothing", "email"), "notify.type_unknown"),
    ] {
        let refused = w
            .notify
            .set_campus_default(&w.admin, w.campus, given)
            .await
            .unwrap_err();
        assert_eq!(refused.code(), code);
    }
    w.drop().await;
}
