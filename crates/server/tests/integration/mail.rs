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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The mail of a campus: what it says, in which language, and that it carries the name, the colour and the logo of the
//! campus that sends it; and that a notice waits for a mail server that does not answer.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::http::{Method, StatusCode};
use kampus_common::{Error, PageRequest, Result};
use kampus_mail::{Mail, Mailer};
use kampus_server::wiring::registry::MODULES;
use kampus_settings::Settings;
use kampus_tasks::{JobState, Tasks, Worker};
use serde_json::{Value, json};

use crate::customise::PIXEL;
use crate::site::{CLIENT, Site, site_with_mailer};

/// A mailer that keeps what it sends, and refuses for now while it is down.
#[derive(Debug, Default)]
struct Mailbox {
    /// What was sent.
    sent: Mutex<Vec<Mail>>,
    /// Whether it does not answer.
    down: AtomicBool,
}

impl Mailbox {
    /// The last mail sent to an address.
    fn last_to(&self, email: &str) -> Option<Mail> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|m| m.to().iter().any(|to| to == email))
            .cloned()
    }
}

#[async_trait]
impl Mailer for Mailbox {
    async fn send(&self, mail: &Mail) -> Result<()> {
        if self.down.load(Ordering::SeqCst) {
            return Err(Error::unavailable("mail.failed"));
        }
        self.sent.lock().unwrap().push(mail.clone());
        Ok(())
    }

    async fn check(&self) -> Result<()> {
        Ok(())
    }
}

/// Runs the jobs that are due.
async fn work(site: &Site) {
    let worker = Worker::new(
        Tasks::new(site.db.clone()),
        MODULES.iter().flat_map(|m| m.jobs.iter().copied()),
        site.context.clone(),
        "test".to_owned(),
    );
    while worker.run_once().await.unwrap() {}
}

/// Invites someone to the campus.
async fn invite(site: &Site, admin: &str, email: &str) {
    let invited = site
        .call(
            Method::POST,
            &format!("/api/v1/identity/campuses/{}/accounts", site.campus),
            Some(admin),
            &[],
            Some(json!({ "email": email })),
        )
        .await;
    assert_eq!(invited.status, StatusCode::CREATED, "{}", invited.body);
}

/// Sets a setting of the campus.
async fn set(site: &Site, key: &str, value: Value) {
    site.context
        .service::<Settings>()
        .unwrap()
        .set_as_operator(key, site.campus, Some(value), false)
        .await
        .unwrap();
}

/// Gives the campus a logo.
async fn logo(site: &Site, admin: &str) {
    let upload = site
        .call(
            Method::POST,
            "/api/v1/files/uploads",
            Some(admin),
            &[],
            Some(json!({ "area": "customise.brand", "scope": site.campus.to_string(), "name": "logo.png", "size": PIXEL.len() })),
        )
        .await;
    let at = format!("/api/v1/files/uploads/{}", upload.body["id"].as_str().unwrap());
    let sent = site.send_bytes(Method::PUT, &at, admin, PIXEL).await;
    assert!(sent.status.is_success(), "{}", sent.body);
    let file = site.call(Method::POST, &at, Some(admin), &[], None).await;
    let given = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{}/brand/logo", site.campus),
            Some(admin),
            &[],
            Some(json!({ "file": file.body["id"] })),
        )
        .await;
    assert!(given.status.is_success(), "{}", given.body);
}

#[tokio::test]
async fn an_invitation_is_written_in_the_language_of_the_campus_with_its_brand() {
    let mailbox = Arc::new(Mailbox::default());
    let site = site_with_mailer(mailbox.clone()).await;
    let admin = site.session("admin").await;
    set(&site, "customise.name", json!("Campus Norte")).await;
    set(&site, "customise.languages", json!("en,es")).await;
    set(&site, "customise.default_language", json!("es")).await;
    logo(&site, &admin).await;
    let theme = site
        .call(
            Method::PUT,
            &format!("/api/v1/customise/scopes/{}/theme", site.campus),
            Some(&admin),
            &[],
            Some(json!({ "tokens": { "primary": "#7a1fa2" } })),
        )
        .await;
    assert!(theme.status.is_success(), "{}", theme.body);

    invite(&site, &admin, "lea@example.org").await;
    assert!(
        mailbox.last_to("lea@example.org").is_none(),
        "the request leaves the notice in the queue"
    );
    work(&site).await;
    let mail = mailbox.last_to("lea@example.org").unwrap();
    assert_eq!(mail.subject(), "Ha recibido una invitación");
    let link = format!("{CLIENT}/invitation#token=");
    assert!(mail.text().contains(&link), "{}", mail.text());
    let page = mail.page().unwrap();
    assert!(page.contains(&link) && page.contains("Elegir una contraseña"));
    assert!(page.contains("alt=\"Campus Norte\"") && page.contains("src=\"cid:logo\""));
    assert!(page.contains("Este mensaje ha sido enviado por Campus Norte"));
    assert!(
        !page.contains("background:#0f6f7c;"),
        "the colour is that of the theme of the campus"
    );
    assert_eq!(mail.pictures().len(), 1);
    assert_eq!(mail.pictures()[0].media_type, "image/png");
    site.drop().await;
}

#[tokio::test]
async fn a_notice_waits_for_a_mail_server_that_does_not_answer_and_its_secret_is_never_readable() {
    let mailbox = Arc::new(Mailbox::default());
    let site = site_with_mailer(mailbox.clone()).await;
    let admin = site.session("admin").await;
    mailbox.down.store(true, Ordering::SeqCst);
    invite(&site, &admin, "max@example.org").await;
    work(&site).await;
    let tasks = Tasks::new(site.db.clone());
    let waiting = tasks
        .jobs(None, Some(JobState::Queued), &PageRequest::first(50))
        .await
        .unwrap()
        .items
        .into_iter()
        .find(|j| j.type_code == "identity.deliver_notice")
        .expect("the notice stays in the queue");
    let kept = waiting.payload.to_string();
    assert!(
        !kept.contains("max@example.org") && !kept.contains("invitation"),
        "what waits is sealed: {kept}"
    );

    mailbox.down.store(false, Ordering::SeqCst);
    site.context
        .service::<kampus_identity::Identity>()
        .unwrap()
        .deliver_queued(&waiting.payload)
        .await
        .unwrap();
    let mail = mailbox.last_to("max@example.org").unwrap();
    assert_eq!(mail.subject(), "You have been invited");
    assert!(
        mail.page().unwrap().contains("Kampus"),
        "a campus that names itself no other way goes by the name of the product"
    );
    site.drop().await;
}

#[tokio::test]
async fn whoever_writes_the_templates_sees_how_a_notification_looks_by_mail() {
    let mailbox = Arc::new(Mailbox::default());
    let site = site_with_mailer(mailbox.clone()).await;
    let admin = site.session("admin").await;
    set(&site, "customise.name", json!("Campus Norte")).await;
    logo(&site, &admin).await;
    let path = format!("/api/v1/notify/campuses/{}/templates/preview", site.campus);
    let ask = |subject: &str, body: &str| json!({ "type": "notify.message_received", "channel": "email", "locale": "es", "subject": subject, "body": body });
    let shipped = site
        .call(Method::POST, &path, Some(&admin), &[], Some(ask("", "")))
        .await;
    assert_eq!(shipped.status, StatusCode::OK, "{}", shipped.body);
    assert_eq!(shipped.body["subject"], "Nuevo mensaje recibido");
    let page = shipped.body["html"].as_str().unwrap();
    assert!(page.contains("Ha recibido un mensaje nuevo."));
    assert!(page.contains("data:image/png;base64,") && !page.contains("cid:"));

    let written = site
        .call(
            Method::POST,
            &path,
            Some(&admin),
            &[],
            Some(ask("Hola: {{summary}}", "<script>alert(1)</script>")),
        )
        .await;
    assert!(written.body["subject"].as_str().unwrap().starts_with("Hola: "));
    assert!(!written.body["html"].as_str().unwrap().contains("<script>"));

    let mut exemplified = ask("{{about}}", "{{course_name}} {{unknown}}");
    exemplified["examples"] = json!({ "about": "Final essay", "course_name": "Biology" });
    let shown = site
        .call(Method::POST, &path, Some(&admin), &[], Some(exemplified))
        .await;
    assert_eq!(shown.body["subject"], "Final essay");
    assert!(
        shown.body["text"]
            .as_str()
            .unwrap()
            .contains("Biology {{unknown}}")
    );

    let unknown = site
        .call(
            Method::POST,
            &path,
            Some(&admin),
            &[],
            Some(
                json!({ "type": "none.such", "channel": "email", "locale": "es", "subject": "", "body": "" }),
            ),
        )
        .await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    site.drop().await;
}

#[tokio::test]
async fn a_report_is_sent_by_mail_with_the_way_to_it_and_none_of_its_rows() {
    let mailbox = Arc::new(Mailbox::default());
    let site = site_with_mailer(mailbox.clone()).await;
    let admin = site.session("admin").await;
    let place = format!("/reports/scopes/{}", site.campus);
    let readers = format!("{place}/reports/users.absent/readers");
    let readers = site.done(&admin, Method::GET, &readers, None).await;
    let made = json!({ "choices": { "days": 3 }, "every": "week", "people": [readers[0]["account"]] });
    let schedules = format!("{place}/reports/users.absent/schedules");
    let there = site
        .done(&admin, Method::POST, &schedules, Some(made.clone()))
        .await;
    assert_eq!(
        (&there["every"], &there["choices"]["days"]),
        (&json!("week"), &json!(3))
    );
    let one = format!("{place}/schedules/{}", there["id"].as_str().unwrap());
    let mut changed = made;
    changed["every"] = json!("month");
    let changed = site.done(&admin, Method::PUT, &one, Some(changed)).await;
    assert_eq!(changed["every"], "month");

    let schema = site.db.prefix().schema("reports");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {schema}.schedule set next_at = now()"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let reports: kampus_reports::Reports = site.context.service().unwrap();
    assert_eq!(reports.begin_sending(&site.context).await.unwrap(), 1);
    work(&site).await;
    let mail = mailbox.last_to("admin@example.org").unwrap();
    assert_eq!(mail.subject(), "A report is ready for you");
    let link = format!("{CLIENT}/admin/reports/users.absent");
    assert!(mail.text().contains(&link), "{}", mail.text());
    assert!(mail.text().contains("Who has not signed in") && !mail.text().contains("{{"));
    assert!(mail.page().unwrap().contains(&format!("href=\"{link}\"")));

    let gone = site
        .call(Method::DELETE, &format!("/api/v1{one}"), Some(&admin), &[], None)
        .await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    let left = site
        .done(&admin, Method::GET, &format!("{place}/schedules"), None)
        .await;
    assert_eq!(left, json!([]));
    site.drop().await;
}
