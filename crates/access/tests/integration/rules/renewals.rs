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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A role given by hand to who holds it already, and the versions of the overrides of a scope.

use kampus_common::Timestamp;

use super::*;

/// An instant of the tests.
fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

/// The codes and payloads of the events told after some.
async fn after(w: &World, before: i64) -> Vec<(String, serde_json::Value)> {
    told(w, before)
        .await
        .into_iter()
        .map(|(code, _, payload)| (code, payload))
        .collect()
}

#[tokio::test]
async fn a_role_given_twice_is_one_grant_with_the_period_of_the_last() {
    let w = world().await;
    let (learner, someone) = (w.roles["learner"], id(w.outsider));
    let first = w
        .access
        .give(&w.teacher, learner, w.course, someone, (None, None))
        .await
        .unwrap();
    assert!(first.created);
    let before = how_many(&w, "event").await;
    let again = w
        .access
        .give(&w.teacher, learner, w.course, someone, (None, None))
        .await
        .unwrap();
    assert_eq!((again.id, again.created), (first.id, false));
    assert_eq!(how_many(&w, "event").await, before, "nothing changed");

    let end = at("2026-12-01T00:00:00Z");
    let shorter = w
        .access
        .give(&w.teacher, learner, w.course, someone, (None, Some(end)))
        .await
        .unwrap();
    assert_eq!((shorter.id, shorter.created), (first.id, false));
    w.access
        .give(&w.teacher, learner, w.course, someone, (None, Some(end)))
        .await
        .unwrap();
    let events = after(&w, before).await;
    assert_eq!(events.len(), 1, "told once: {events:?}");
    assert_eq!(events[0].0, "access.grant_updated");
    assert_eq!(events[0].1["before"]["valid_until"], serde_json::Value::Null);
    assert_eq!(events[0].1["valid_until"], serde_json::json!(end));
    assert!(w.can(&w.outsider, VIEW, w.course).await.0);

    let later = at("2026-11-20T00:00:00Z");
    w.access
        .give(&w.teacher, learner, w.course, someone, (Some(later), Some(end)))
        .await
        .unwrap();
    assert!(!w.can(&w.outsider, VIEW, w.course).await.0, "not yet");
    w.clock.set(at("2026-11-21T00:00:00Z"));
    assert!(w.can(&w.outsider, VIEW, w.course).await.0);
    let backwards = w
        .access
        .give(&w.teacher, learner, w.course, someone, (Some(end), Some(later)))
        .await
        .unwrap_err();
    assert_eq!(backwards.code(), "access.grant_period");
    w.drop().await;
}

#[tokio::test]
async fn a_grant_that_ended_does_not_block_a_new_one() {
    let w = world().await;
    let (learner, someone) = (w.roles["learner"], id(w.outsider));
    let first = w
        .access
        .grant(
            &w.teacher,
            learner,
            w.course,
            someone,
            Some(at("2026-12-01T00:00:00Z")),
        )
        .await
        .unwrap();
    w.clock.set(at("2026-12-02T00:00:00Z"));
    let second = w
        .access
        .give(&w.teacher, learner, w.course, someone, (None, None))
        .await
        .unwrap();
    assert!(second.created && second.id != first);
    assert!(w.can(&w.outsider, VIEW, w.course).await.0);
    w.drop().await;
}

#[tokio::test]
async fn two_people_who_give_a_role_at_once_leave_one_grant() {
    let w = world().await;
    let (learner, someone) = (w.roles["learner"], id(w.outsider));
    let give = |actor: Actor| {
        let w = &w;
        async move {
            w.access
                .give(&actor, learner, w.course, someone, (None, None))
                .await
        }
    };
    let (one, other) = tokio::join!(give(w.teacher), give(w.admin));
    let (one, other) = (one.unwrap(), other.unwrap());
    assert_eq!(one.id, other.id);
    assert!(one.created != other.created, "one of them made it");
    w.drop().await;
}

#[tokio::test]
async fn a_grant_says_what_is_wrong_with_it() {
    let w = world().await;
    let past = w
        .access
        .grant(
            &w.teacher,
            w.roles["learner"],
            w.course,
            id(w.outsider),
            Some(at("2026-11-17T00:00:00Z")),
        )
        .await
        .unwrap_err();
    assert_eq!(past.code(), "access.grant_period");
    let nobody = w
        .access
        .grant(
            &w.teacher,
            w.roles["learner"],
            w.course,
            PrincipalId::generate(),
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(nobody.code(), "access.principal_unknown");
    w.drop().await;
}

#[tokio::test]
async fn the_last_who_manages_a_campus_cannot_be_given_an_end() {
    let w = world().await;
    let administrator = w.roles["campus_administrator"];
    // Whoever holds the role by hand and nobody else: the manager may grant too, so that one goes first.
    w.access
        .grant(&w.admin, administrator, w.campus, id(w.outsider), None)
        .await
        .unwrap();
    let grants: Vec<uuid::Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select id from {}.\"grant\" where scope_id = $1 and principal_id <> $2",
        w.db.prefix().schema("access")
    )))
    .bind(w.campus.as_uuid())
    .bind(id(w.outsider).as_uuid())
    .fetch_all(w.db.pool())
    .await
    .unwrap();
    for grant in grants {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "delete from {}.\"grant\" where id = $1",
            w.db.prefix().schema("access")
        )))
        .bind(grant)
        .execute(w.db.pool())
        .await
        .unwrap();
    }
    let alone = w
        .access
        .grant(
            &w.outsider,
            administrator,
            w.campus,
            id(w.outsider),
            Some(at("2026-12-01T00:00:00Z")),
        )
        .await
        .unwrap_err();
    assert_eq!(
        alone.code(),
        "access.campus_unmanaged",
        "nobody could manage it from then on"
    );
    w.drop().await;
}

#[tokio::test]
async fn an_override_changes_only_from_the_version_someone_read() {
    let w = world().await;
    let learner = w.roles["learner"];
    let set = |version: i32, value: Option<Value>| {
        let w = &w;
        async move {
            w.access
                .change_override(&w.admin, w.course, learner, EDIT, Some(version), value)
                .await
        }
    };
    let first = set(0, Some(Value::Allow)).await.unwrap();
    assert_eq!(first, 1);
    let stale = set(0, Some(Value::Deny)).await.unwrap_err();
    assert_eq!(
        (stale.kind(), stale.code()),
        (ErrorKind::PreconditionFailed, "access.override_changed")
    );
    assert_eq!(
        set(1, Some(Value::Allow)).await.unwrap(),
        1,
        "the same value changes nothing"
    );
    let second = set(1, Some(Value::Deny)).await.unwrap();
    assert_eq!(second, 2);
    assert_eq!(set(2, None).await.unwrap(), 0);
    let back = set(0, Some(Value::Allow)).await.unwrap();
    assert!(back > second, "a version never comes back: {back}");

    let (one, other) = tokio::join!(set(back, Some(Value::Deny)), set(back, Some(Value::Forbid)));
    assert!(
        one.is_ok() != other.is_ok(),
        "only one of two changes made at once"
    );
    w.drop().await;
}
