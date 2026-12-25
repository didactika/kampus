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
//! Writing the same to many people at once: each in their own conversation, whom the rules of messages let one write
//! to, and within a limit.

use axum::http::Method;
use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::ErrorKind;
use kampus_notify::Notify;
use kampus_notify::service::many::{MOST_PEOPLE, Written};
use serde_json::json;

use crate::messaging::crowd;
use crate::site::{Site, site};

/// The messages a session reads in its conversations: how many conversations it has, and the texts of the latest.
async fn read(site: &Site, session: &str) -> (usize, Vec<String>) {
    let path = "/notify/conversations";
    let mine = site.done(session, Method::GET, path, None).await;
    let mine = mine["items"].as_array().unwrap().clone();
    let Some(latest) = mine.first() else {
        return (0, Vec::new());
    };
    let path = format!(
        "/notify/conversations/{}/messages",
        latest["id"].as_str().unwrap()
    );
    let texts = site.done(session, Method::GET, &path, None).await;
    let texts = texts["items"].as_array().unwrap();
    let texts = texts.iter().map(|m| m["body"].as_str().unwrap().to_owned());
    (mine.len(), texts.collect())
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn many_people_are_written_to_apart_whom_the_rules_let_and_within_a_limit() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let (teacher, teaching) = site.learner(&admin, "teacher@example.org").await;
    let (lea_id, lea) = site.learner(&admin, "lea@example.org").await;
    let (max_id, max) = site.learner(&admin, "max@example.org").await;
    let (paz_id, paz) = site.learner(&admin, "paz@example.org").await;
    site.enrol(&admin, &course, &teacher, "teacher").await;
    for account in [&lea_id, &max_id] {
        site.enrol(&admin, &course, account, "learner").await;
    }
    crowd(&site, &lea_id, 600).await;
    let block = format!("/notify/blocks/{teacher}");
    site.done(&max, Method::PUT, &block, None).await;
    let read_course = format!("/courses/courses/{course}");
    let read_course = site.done(&admin, Method::GET, &read_course, None).await;
    let scope: ScopeId = read_course["scope"].as_str().unwrap().parse().unwrap();

    let notify: Notify = site.context.service().unwrap();
    let id = |account: &str| -> PrincipalId { account.parse().unwrap() };
    let actor = Actor::Principal(id(&teacher));
    let few = [&lea_id, &max_id, &paz_id, &teacher, &lea_id].map(|account| id(account));
    let sent = notify
        .write_to_each(
            &actor,
            scope,
            &few,
            "<p>The <b>exam</b> is on Monday.</p><script>x</script>",
        )
        .await
        .unwrap();
    assert_eq!(
        sent,
        Written { sent: 1, left_out: 2 },
        "not whoever blocked them, nor whoever shares no course with them, nor themselves"
    );
    assert_eq!(
        read(&site, &lea).await,
        (1, vec!["<p>The exam is on Monday.</p>".to_owned()])
    );
    assert_eq!(read(&site, &max).await.0, 0);
    assert_eq!(read(&site, &paz).await.0, 0);
    let again = notify
        .write_to_each(&actor, scope, &few, "Bring a pen")
        .await
        .unwrap();
    assert_eq!(again.sent, 1);
    let (conversations, texts) = read(&site, &lea).await;
    assert_eq!(
        (conversations, texts.len()),
        (1, 2),
        "in the conversation they had"
    );
    let waiting: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {}.job where type_code = 'notify.announce_message'",
        site.db.prefix().schema("tasks")
    )))
    .fetch_one(site.db.pool())
    .await
    .unwrap();
    assert_eq!(waiting, 2, "each is told of its own");

    let everybody: Vec<PrincipalId> = (1..=600)
        .map(|n| id(&format!("00000000-0000-4000-8000-0002{n:08x}")))
        .collect();
    let refused = async |people: &[PrincipalId], body: &str| {
        let refused = notify
            .write_to_each(&actor, scope, people, body)
            .await
            .unwrap_err();
        (refused.kind(), refused.code().to_owned())
    };
    assert_eq!(
        refused(&everybody[..=MOST_PEOPLE], "Hello").await,
        (ErrorKind::Validation, "notify.too_many_people".to_owned())
    );
    assert_eq!(
        refused(&few, " <p> </p>").await,
        (ErrorKind::Validation, "notify.message_invalid".to_owned())
    );
    let sent = notify
        .write_to_each(&actor, scope, &everybody[..MOST_PEOPLE], "Hello")
        .await
        .unwrap();
    assert_eq!(
        sent,
        Written {
            sent: MOST_PEOPLE,
            left_out: 0
        }
    );
    assert_eq!(
        refused(&everybody[100..], "Hello again").await,
        (ErrorKind::RateLimited, "notify.too_many_messages".to_owned()),
        "past what somebody sends within an hour"
    );

    let learner = Actor::Principal(id(&lea_id));
    let refused = notify
        .write_to_each(&learner, scope, &few, "Hello")
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::PermissionDenied);
    let told = site
        .done(&teaching, Method::GET, "/notify/inbox?limit=1", None)
        .await;
    assert_eq!(told["unread_conversations"], json!(0), "what one sends is read");
    site.drop().await;
}
