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
// @package   kampus-privacy
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Deletions: asked by the person, approved by someone who may, erased by every module, left as a tombstone,
//! and kept waiting by a legal hold.

use kampus_common::ErrorKind;
use kampus_identity::{AccountId, AccountStatus};
use kampus_module::ServiceContext;

use crate::world::{World, who, world};

/// The services the handlers and the tombstone need.
fn services(w: &World) -> ServiceContext {
    ServiceContext::default()
        .with(w.records.clone())
        .with(w.progress.clone())
        .with(w.privacy.clone())
        .with(w.identity.clone())
}

/// The status of the account of an actor, read by the administrator.
async fn status(w: &World, actor: &kampus_access::Actor) -> AccountStatus {
    w.identity
        .account(&w.admin, AccountId::from_uuid(who(actor).as_uuid()))
        .await
        .unwrap()
        .status
}

#[tokio::test]
async fn a_deletion_waits_for_approval_and_then_leaves_a_tombstone() {
    let w = world().await;
    let request = w
        .privacy
        .request_deletion(&w.lea, who(&w.lea), "I am leaving")
        .await
        .unwrap();
    assert_eq!(request.state, "awaiting_approval");
    assert_eq!(
        w.privacy
            .request_deletion(&w.lea, who(&w.lea), "again")
            .await
            .unwrap_err()
            .code(),
        "privacy.deletion_open"
    );
    assert_eq!(
        w.privacy.run(&services(&w)).await.unwrap(),
        0,
        "nothing runs before the approval"
    );
    assert_eq!(w.privacy.awaiting_approval(&w.admin).await.unwrap().len(), 1);
    assert_eq!(
        w.privacy.awaiting_approval(&w.max).await.unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    assert_eq!(
        w.privacy
            .decide(&w.max, request.id, true, None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );

    let approved = w.privacy.decide(&w.admin, request.id, true, None).await.unwrap();
    assert_eq!(approved.state, "pending");
    assert_eq!(approved.approved_by, Some(who(&w.admin)));
    assert_eq!(
        w.privacy
            .decide(&w.admin, request.id, true, None)
            .await
            .unwrap_err()
            .code(),
        "privacy.request_not_waiting"
    );
    w.privacy.run(&services(&w)).await.unwrap();
    let done = w.privacy.request(&w.lea, request.id).await.unwrap();
    assert_eq!(done.state, "completed");
    assert_eq!(status(&w, &w.lea).await, AccountStatus::Deleted);
    assert_eq!(status(&w, &w.max).await, AccountStatus::Active);
    assert_eq!(
        w.privacy.package(&w.lea, request.id).await.unwrap_err().code(),
        "privacy.no_package"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_rejected_deletion_changes_nothing() {
    let w = world().await;
    let request = w
        .privacy
        .request_deletion(&w.lea, who(&w.lea), "I am leaving")
        .await
        .unwrap();
    let rejected = w
        .privacy
        .decide(&w.admin, request.id, false, Some("Active enrolment"))
        .await
        .unwrap();
    assert_eq!(rejected.state, "rejected");
    w.privacy.run(&services(&w)).await.unwrap();
    assert_eq!(status(&w, &w.lea).await, AccountStatus::Active);
    let again = w
        .privacy
        .request_deletion(&w.lea, who(&w.lea), "I changed my mind again")
        .await
        .unwrap();
    assert_eq!(
        again.state, "awaiting_approval",
        "a rejected one does not block a new one"
    );
    w.drop().await;
}

#[tokio::test]
async fn whoever_may_approve_does_not_wait_and_a_reason_is_required() {
    let w = world().await;
    assert_eq!(
        w.privacy
            .request_deletion(&w.admin, who(&w.max), " ")
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        w.privacy
            .request_deletion(&w.lea, who(&w.max), "not mine")
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    let request = w
        .privacy
        .request_deletion(&w.admin, who(&w.max), "requested by the person in writing")
        .await
        .unwrap();
    assert_eq!(request.state, "pending");
    assert_eq!(request.approved_by, Some(who(&w.admin)));
    w.drop().await;
}

#[tokio::test]
async fn a_legal_hold_keeps_the_deletion_waiting_until_it_is_released() {
    let w = world().await;
    let hold = w
        .privacy
        .place_hold(&w.admin, Some(who(&w.max)), "pending investigation", None)
        .await
        .unwrap();
    assert_eq!(
        w.privacy
            .place_hold(&w.lea, None, "no right", None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    let request = w
        .privacy
        .request_deletion(&w.admin, who(&w.max), "requested by the person in writing")
        .await
        .unwrap();
    w.privacy.run(&services(&w)).await.unwrap();
    assert_eq!(
        w.privacy.request(&w.admin, request.id).await.unwrap().state,
        "held"
    );
    assert_eq!(status(&w, &w.max).await, AccountStatus::Active);
    assert_eq!(w.privacy.holds(&w.admin).await.unwrap().len(), 1);

    let released = w.privacy.release_hold(&w.admin, hold.id).await.unwrap();
    assert!(released.released_at.is_some());
    w.privacy.run(&services(&w)).await.unwrap();
    assert_eq!(
        w.privacy.request(&w.admin, request.id).await.unwrap().state,
        "completed"
    );
    assert_eq!(status(&w, &w.max).await, AccountStatus::Deleted);
    w.drop().await;
}

#[tokio::test]
async fn a_hold_on_the_campus_stops_every_deletion() {
    let w = world().await;
    w.privacy
        .place_hold(&w.admin, None, "audit of the campus", None)
        .await
        .unwrap();
    let request = w
        .privacy
        .request_deletion(&w.admin, who(&w.lea), "requested by the person in writing")
        .await
        .unwrap();
    w.privacy.run(&services(&w)).await.unwrap();
    assert_eq!(
        w.privacy.request(&w.admin, request.id).await.unwrap().state,
        "held"
    );
    w.drop().await;
}

/// Schedules the deletion of an account and ends its grace period.
async fn due(w: &World, actor: &kampus_access::Actor) {
    let account = AccountId::from_uuid(who(actor).as_uuid());
    w.identity
        .schedule_deletion(&w.admin, account, "they left", None)
        .await
        .unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.\"account\" set deletion_due_at = now() - interval '1 minute' where id = $1",
        w.db.prefix().schema("identity")
    )))
    .bind(account.as_uuid())
    .execute(w.db.pool())
    .await
    .unwrap();
}

/// How many deletions there are of an account in a state.
async fn deletions(w: &World, actor: &kampus_access::Actor, state: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {}.\"request\" where account_id = $1 and kind = 'deletion' and state = $2",
        w.db.prefix().schema("privacy")
    )))
    .bind(who(actor).as_uuid())
    .bind(state)
    .fetch_one(w.db.pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn an_account_whose_grace_period_ended_is_erased_by_every_module_unless_a_hold_covers_it() {
    let w = world().await;
    due(&w, &w.lea).await;
    due(&w, &w.max).await;
    let hold = w
        .privacy
        .place_hold(&w.admin, Some(who(&w.max)), "a court order", None)
        .await
        .unwrap();
    assert!(
        w.privacy.run(&services(&w)).await.unwrap() > 0,
        "the handlers of the modules were asked"
    );
    assert_eq!(status(&w, &w.lea).await, AccountStatus::Deleted);
    assert_eq!(deletions(&w, &w.lea, "completed").await, 1);
    assert_eq!(status(&w, &w.max).await, AccountStatus::Suspended);
    assert_eq!(deletions(&w, &w.max, "held").await, 1);
    w.privacy.run(&services(&w)).await.unwrap();
    assert_eq!(
        deletions(&w, &w.max, "held").await,
        1,
        "one deletion however often it runs"
    );

    w.identity
        .reactivate(
            &w.admin,
            AccountId::from_uuid(who(&w.max).as_uuid()),
            "they stay",
            None,
        )
        .await
        .unwrap();
    w.privacy.release_hold(&w.admin, hold.id).await.unwrap();
    w.privacy.run(&services(&w)).await.unwrap();
    assert_eq!(
        status(&w, &w.max).await,
        AccountStatus::Active,
        "an account that came back is not erased when the hold ends"
    );
    assert_eq!(deletions(&w, &w.max, "rejected").await, 1);
    w.drop().await;
}

#[tokio::test]
async fn two_deletions_asked_at_once_open_one() {
    let w = world().await;
    let ask = || {
        let (privacy, lea) = (w.privacy.clone(), w.lea);
        tokio::spawn(async move { privacy.request_deletion(&lea, who(&lea), "I am leaving").await })
    };
    let (a, b) = tokio::join!(ask(), ask());
    let refused: Vec<_> = [a.unwrap(), b.unwrap()]
        .into_iter()
        .filter_map(Result::err)
        .collect();
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].code(), "privacy.deletion_open");
    w.drop().await;
}

#[tokio::test]
async fn a_deletion_that_cannot_end_does_not_hold_the_others() {
    let w = world().await;
    w.privacy
        .request_deletion(&w.admin, who(&w.admin), "the only administrator")
        .await
        .unwrap();
    w.privacy
        .request_deletion(&w.admin, who(&w.lea), "I am leaving")
        .await
        .unwrap();
    assert_eq!(
        w.privacy.run(&services(&w)).await.unwrap_err().code(),
        "access.campus_unmanaged",
        "the run says what could not end"
    );
    assert_eq!(deletions(&w, &w.lea, "completed").await, 1);
    assert_eq!(deletions(&w, &w.admin, "pending").await, 1);
    w.drop().await;
}
