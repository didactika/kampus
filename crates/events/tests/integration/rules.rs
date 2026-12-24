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
// @package   kampus-events
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! One test per behaviour of events, against PostgreSQL: publishing in a transaction, declared payloads,
//! deliveries with retries, dead letters and replay, order per object, the audit log, the limit of chains,
//! listeners turned off, and what a listener that panics, hangs or outlives its lease does to the others.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use kampus_common::{Error, PageRequest};
use kampus_db::{Database, Prefix, Upgrader};
use kampus_events::{
    AuditEntry, AuditFilter, Delivery, DeliveryState, Dispatcher, Events, MAX_DEPTH, Publish,
};
use kampus_module::http::Reach;
use kampus_module::{EventDeclaration, EventRun, JobFuture, ListenerDeclaration, Module, ServiceContext};
use serde_json::json;

/// What the listeners of these tests saw, in order: the object and the value of `n` of each event.
static SEEN: Mutex<Vec<(uuid::Uuid, i64)>> = Mutex::new(Vec::new());

/// An `n` whose listener panics.
const PANICS: i64 = 666;

/// An `n` whose object was deleted since.
const GONE: i64 = 404;

/// An `n` whose listener waits for [`SLOW_MAY_END`].
const SLOW: i64 = 1_000;

/// Whether the listener of [`SLOW`] may end.
static SLOW_MAY_END: AtomicBool = AtomicBool::new(false);

/// An `n` whose first run waits for [`OUTLIVED_MAY_END`] and then fails, and whose next ones work.
const OUTLIVED: i64 = 50;

/// Whether the first run of [`OUTLIVED`] may end.
static OUTLIVED_MAY_END: AtomicBool = AtomicBool::new(false);

/// Whether the listener of [`OUTLIVED`] ran already.
static OUTLIVED_ONCE: AtomicBool = AtomicBool::new(false);

/// Waits until something is so, for half a minute at most.
async fn until(mut holds: impl AsyncFnMut() -> bool) {
    for _ in 0..1_500 {
        if holds().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("it never came to be");
}

/// The events of these tests.
const EVENTS: &[EventDeclaration] = &[
    EventDeclaration {
        code: "testing.happened",
        version: 1,
        summary: "Something happened",
        fields: &["n"],
        audited: false,
        personal_fields: &[],
    },
    EventDeclaration {
        code: "testing.audited",
        version: 1,
        summary: "Something worth auditing happened",
        fields: &[],
        audited: true,
        personal_fields: &[],
    },
];

/// Records what it saw; fails for a negative `n`.
fn record(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let n = run.event.payload["n"].as_i64().unwrap_or_default();
        if n < 0 {
            return Err(Error::unavailable("testing.refused"));
        }
        assert!(n != PANICS, "a listener with a defect");
        if n == GONE {
            return Err(Error::not_found("testing.object_not_found"));
        }
        if n == SLOW {
            until(async || SLOW_MAY_END.load(Ordering::SeqCst)).await;
        }
        if n == OUTLIVED && !OUTLIVED_ONCE.swap(true, Ordering::SeqCst) {
            until(async || OUTLIVED_MAY_END.load(Ordering::SeqCst)).await;
            return Err(Error::unavailable("testing.too_late"));
        }
        SEEN.lock()
            .unwrap()
            .push((run.event.object.unwrap_or_default(), n));
        Ok(())
    })
}

/// The listeners of these tests.
const LISTENERS: &[ListenerDeclaration] = &[ListenerDeclaration {
    event: "testing.happened",
    name: "record",
    run: record,
}];

/// A module that declares the events and listeners of these tests.
const TESTING: Module = Module {
    name: "testing",
    events: EVENTS,
    listeners: LISTENERS,
    jobs: &[],
    schedules: &[],
    ..kampus_events::MODULE
};

/// An installation with the events of these tests.
struct World {
    /// The events.
    events: Events,
    /// The dispatcher of the listeners of these tests.
    dispatcher: Dispatcher,
    /// The database.
    db: Database,
}

/// Builds the world in an installation of its own prefix.
async fn world() -> World {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = uuid::Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("v{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    Upgrader::new(&db, &[kampus_events::MODULE.schema()], "0.1.0")
        .apply(true)
        .await
        .unwrap();
    let events = Events::new(db.clone());
    events.sync_declarations(&[&TESTING]).await.unwrap();
    let dispatcher = Dispatcher::new(events.clone(), &[&TESTING], ServiceContext::default());
    World {
        events,
        dispatcher,
        db,
    }
}

impl World {
    /// The latest deliveries in a state.
    async fn deliveries(&self, state: DeliveryState) -> Vec<Delivery> {
        self.events
            .deliveries(state, &PageRequest::first(10))
            .await
            .unwrap()
            .items
    }

    /// The latest entries of the audit log of a scope, of an actor, or of both.
    async fn audit(
        &self,
        scope: Option<uuid::Uuid>,
        actor: Option<uuid::Uuid>,
        limit: u32,
    ) -> Vec<AuditEntry> {
        let reach = scope.map_or(Reach::Everything, |s| Reach::Scopes(vec![s]));
        let filter = AuditFilter {
            actor,
            ..AuditFilter::default()
        };
        self.events
            .audit(&reach, &filter, &PageRequest::first(limit))
            .await
            .unwrap()
            .items
    }

    /// Publishes an event about an object, committed.
    async fn publish(&self, object: uuid::Uuid, n: i64) {
        let mut tx = self.db.begin().await.unwrap();
        self.events
            .publish_in(
                &mut tx,
                Publish::new("testing.happened", Some(object), json!({ "n": n })),
            )
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    /// Writes the deliveries of what was published, due already: whatever the clock of the database says next, they do
    /// not wait for it.
    async fn dispatch(&self) {
        self.events.dispatch().await.unwrap();
        self.sql(
            "update {schema}.\"delivery\" set next_attempt_at = '-infinity' where state = 'pending' and attempts = 0",
        )
        .await;
    }

    /// Delivers until nothing is left to do now.
    async fn drain(&self) {
        self.dispatch().await;
        while self.dispatcher.run_once().await.unwrap() {
            self.dispatch().await;
        }
    }

    /// Makes every pending delivery due now, so retries need no waiting.
    async fn hurry(&self) {
        self.sql("update {schema}.\"delivery\" set next_attempt_at = now() where state = 'pending'")
            .await;
    }

    /// Runs SQL in the schema of events.
    async fn sql(&self, text: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(
            text.replace("{schema}", &self.db.prefix().schema("events")),
        ))
        .execute(self.db.pool())
        .await
        .unwrap();
    }

    /// Drops the installation.
    async fn drop(self) {
        for module in ["events", "db"] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "drop schema if exists {} cascade",
                self.db.prefix().schema(module)
            )))
            .execute(self.db.pool())
            .await
            .unwrap();
        }
        self.db.close().await;
    }
}

/// What the listener saw about these objects since the last call, in order.
fn seen(objects: &[uuid::Uuid]) -> Vec<i64> {
    let mut all = SEEN.lock().unwrap();
    let (mine, rest): (Vec<_>, Vec<_>) = all.drain(..).partition(|(o, _)| objects.contains(o));
    *all = rest;
    mine.into_iter().map(|(_, n)| n).collect()
}

#[tokio::test]
async fn events_are_published_with_their_change_and_delivered_after_commit_in_order() {
    let w = world().await;
    let object = uuid::Uuid::now_v7();
    let mut tx = w.db.begin().await.unwrap();
    w.events
        .publish_in(
            &mut tx,
            Publish::new("testing.happened", Some(object), json!({ "n": 99 })),
        )
        .await
        .unwrap();
    drop(tx);
    w.drain().await;
    assert_eq!(
        seen(&[object]),
        Vec::<i64>::new(),
        "a rolled-back change publishes nothing"
    );

    let mut tx = w.db.begin().await.unwrap();
    assert_eq!(
        w.events
            .publish_in(&mut tx, Publish::new("testing.unknown", None, json!({})))
            .await
            .unwrap_err()
            .code(),
        "events.type_unknown"
    );
    assert_eq!(
        w.events
            .publish_in(&mut tx, Publish::new("testing.happened", None, json!({ "m": 1 })))
            .await
            .unwrap_err()
            .code(),
        "events.payload_invalid",
        "every declared field is in the payload"
    );
    drop(tx);

    for n in 1..=3 {
        w.publish(object, n).await;
    }
    w.drain().await;
    assert_eq!(seen(&[object]), [1, 2, 3]);
    w.drop().await;
}

#[tokio::test]
async fn a_failing_delivery_holds_later_events_of_its_object_dies_and_can_be_replayed() {
    let w = world().await;
    let object = uuid::Uuid::now_v7();
    let other = uuid::Uuid::now_v7();
    w.publish(object, -1).await;
    w.publish(object, 2).await;
    w.publish(other, 7).await;
    w.drain().await;
    assert_eq!(
        seen(&[object, other]),
        [7],
        "the second event of the object waits for the first; other objects do not"
    );
    for _ in 0..kampus_events::service::delivery::MAX_ATTEMPTS {
        w.hurry().await;
        w.drain().await;
    }
    let dead = w.deliveries(DeliveryState::Dead).await;
    assert_eq!(dead.len(), 1);
    assert!(dead[0].last_error.as_deref().unwrap().contains("testing.refused"));
    w.drain().await;
    assert_eq!(seen(&[object]), [2], "once the first is dead, the next one goes");
    assert_eq!(w.events.replay(Some(dead[0].event)).await.unwrap(), 1);
    assert_eq!(w.deliveries(DeliveryState::Pending).await.len(), 1);
    w.drop().await;
}

#[tokio::test]
async fn an_audited_event_keeps_an_entry_that_cannot_be_changed() {
    let w = world().await;
    let actor = uuid::Uuid::now_v7();
    let mut tx = w.db.begin().await.unwrap();
    let mut event = Publish::new("testing.audited", None, json!({}));
    event.actor = Some(actor);
    event.summary = Some("something worth auditing".to_owned());
    w.events.publish_in(&mut tx, event).await.unwrap();
    tx.commit().await.unwrap();
    let entries = w.audit(None, Some(actor), 10).await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].summary, "something worth auditing");
    let changed = sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {}.\"audit_entry\" set summary = 'rewritten'",
        w.db.prefix().schema("events")
    )))
    .execute(w.db.pool())
    .await;
    assert!(changed.is_err(), "the audit log is append-only");
    let deleted = sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "delete from {}.\"audit_entry\"",
        w.db.prefix().schema("events")
    )))
    .execute(w.db.pool())
    .await;
    assert!(deleted.is_err(), "only its retention removes entries");
    assert_eq!(
        w.events.purge().await.unwrap().audit_entries,
        0,
        "recent entries stay"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_chain_of_events_stops_at_its_limit() {
    let w = world().await;
    let deep = kampus_module::Event {
        id: uuid::Uuid::now_v7(),
        code: "testing.happened".to_owned(),
        version: 1,
        scope: None,
        actor: None,
        object: None,
        payload: json!({ "n": 0 }),
        occurred_at: kampus_common::Timestamp::parse_rfc3339("2026-11-19T00:00:00Z").unwrap(),
        depth: MAX_DEPTH,
    };
    let mut tx = w.db.begin().await.unwrap();
    let mut event = Publish::new("testing.happened", None, json!({ "n": 1 }));
    event.cause = Some(&deep);
    assert_eq!(
        w.events.publish_in(&mut tx, event).await.unwrap_err().code(),
        "events.chain_limit_reached"
    );
    drop(tx);
    w.drop().await;
}

#[tokio::test]
async fn the_deliveries_of_a_listener_turned_off_wait_and_are_not_lost() {
    let w = world().await;
    w.events.set_listener("testing", "record", false).await.unwrap();
    let object = uuid::Uuid::now_v7();
    w.publish(object, 5).await;
    w.drain().await;
    assert_eq!(seen(&[object]), Vec::<i64>::new());
    assert_eq!(w.deliveries(DeliveryState::Pending).await.len(), 1);
    w.events.set_listener("testing", "record", true).await.unwrap();
    w.drain().await;
    assert_eq!(seen(&[object]), [5]);
    w.drop().await;
}

#[tokio::test]
async fn a_listener_that_panics_fails_its_delivery_and_nothing_else() {
    let w = world().await;
    let (object, other) = (uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
    w.publish(object, PANICS).await;
    w.publish(other, 1).await;
    w.drain().await;
    assert_eq!(seen(&[object, other]), [1]);
    let waiting = w.deliveries(DeliveryState::Pending).await;
    assert_eq!(waiting.len(), 1);
    assert!(
        waiting[0]
            .last_error
            .as_deref()
            .unwrap()
            .contains("a listener with a defect")
    );
    w.drop().await;
}

#[tokio::test]
async fn a_delivery_about_something_deleted_since_is_closed_with_the_answer_of_its_listener() {
    let w = world().await;
    let object = uuid::Uuid::now_v7();
    w.publish(object, GONE).await;
    w.publish(object, 2).await;
    w.drain().await;
    assert_eq!(seen(&[object]), [2], "nothing to retry, so the next one goes");
    let done = w.deliveries(DeliveryState::Done).await;
    assert!(done.iter().any(|d| {
        d.attempts == 1
            && d.last_error
                .as_deref()
                .is_some_and(|e| e.contains("testing.object_not_found"))
    }));
    w.drop().await;
}

#[tokio::test]
async fn a_delivery_whose_process_stops_every_time_ends_dead() {
    let w = world().await;
    let object = uuid::Uuid::now_v7();
    w.publish(object, 3).await;
    w.events.dispatch().await.unwrap();
    w.sql(&format!(
        "update {{schema}}.\"delivery\" set attempts = {}, lease_until = now() - interval '1 second'",
        kampus_events::service::delivery::MAX_ATTEMPTS
    ))
    .await;
    w.drain().await;
    assert_eq!(seen(&[object]), Vec::<i64>::new(), "it is not tried for ever");
    assert_eq!(w.deliveries(DeliveryState::Dead).await.len(), 1);
    w.drop().await;
}

#[tokio::test]
async fn a_run_that_outlives_its_lease_does_not_undo_the_one_that_followed() {
    let w = world().await;
    let object = uuid::Uuid::now_v7();
    w.publish(object, OUTLIVED).await;
    w.dispatch().await;
    let first = w.dispatcher.clone();
    let first = tokio::spawn(async move { first.run_once().await.unwrap() });
    until(async || OUTLIVED_ONCE.load(Ordering::SeqCst)).await;
    w.sql("update {schema}.\"delivery\" set lease_until = now() - interval '1 second'")
        .await;
    assert!(w.dispatcher.run_once().await.unwrap());
    assert_eq!(seen(&[object]), [OUTLIVED]);
    OUTLIVED_MAY_END.store(true, Ordering::SeqCst);
    first.await.unwrap();
    assert_eq!(
        w.deliveries(DeliveryState::Done).await.len(),
        1,
        "the late failure of the first run changes nothing"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_slow_listener_does_not_hold_the_deliveries_of_other_objects() {
    let w = world().await;
    let (slow, quick) = (uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
    w.publish(slow, SLOW).await;
    w.publish(slow, 2).await;
    let (stop, stopped) = tokio::sync::watch::channel(false);
    let running = tokio::spawn(w.dispatcher.clone().with_runners(3).run(stopped));
    w.publish(quick, 7).await;
    until(async || SEEN.lock().unwrap().iter().any(|(object, _)| *object == quick)).await;
    assert_eq!(
        seen(&[slow, quick]),
        [7],
        "the other object goes on, and the next event of the slow one waits"
    );
    stop.send_replace(true);
    SLOW_MAY_END.store(true, Ordering::SeqCst);
    running.await.unwrap();
    assert_eq!(
        seen(&[slow]).first(),
        Some(&SLOW),
        "the delivery in hand ends before the process"
    );
    w.drop().await;
}

#[tokio::test]
async fn events_of_one_object_keep_the_order_of_the_changes_not_of_their_transactions() {
    let w = world().await;
    let object = uuid::Uuid::now_v7();
    let mut early = w.db.begin().await.unwrap();
    sqlx::query("select now()").execute(&mut *early).await.unwrap();
    w.publish(object, 1).await;
    w.events
        .publish_in(
            &mut early,
            Publish::new("testing.happened", Some(object), json!({ "n": 2 })),
        )
        .await
        .unwrap();
    early.commit().await.unwrap();
    w.drain().await;
    assert_eq!(seen(&[object]), [1, 2]);
    w.drop().await;
}

#[tokio::test]
async fn events_of_one_object_keep_their_order_when_the_clock_is_set_back() {
    let w = world().await;
    let (object, other) = (uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
    w.publish(object, 1).await;
    w.sql("update {schema}.\"event\" set occurred_at = occurred_at + interval '1 hour'")
        .await;
    w.publish(object, 2).await;
    w.publish(other, 7).await;
    let mut tx = w.db.begin().await.unwrap();
    let again = |n: i64| Publish::new("testing.happened", Some(object), json!({ "n": n }));
    w.events
        .publish_many_in(&mut tx, vec![again(3), again(4)])
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let times: Vec<(i64, bool)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select (payload->>'n')::bigint, occurred_at > now() + interval '30 minutes' from {}.\"event\"
         order by occurred_at",
        w.db.prefix().schema("events")
    )))
    .fetch_all(w.db.pool())
    .await
    .unwrap();
    assert_eq!(
        times,
        [(7, false), (1, true), (2, true), (3, true), (4, true)],
        "each one after the last of its object, and the others at their hour"
    );
    w.drain().await;
    assert_eq!(seen(&[object]), [1, 2, 3, 4]);
    w.drop().await;
}

#[tokio::test]
async fn an_event_waits_for_the_one_before_it_that_another_process_is_dispatching() {
    let w = world().await;
    let object = uuid::Uuid::now_v7();
    w.publish(object, 1).await;
    let mut other = w.db.begin().await.unwrap();
    let outbox = format!("{}.\"outbox\"", w.db.prefix().schema("events"));
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "select event_id from {outbox} where dispatched_at is null for update"
    )))
    .execute(&mut *other)
    .await
    .unwrap();
    w.publish(object, 2).await;
    let events = w.events.clone();
    let second = tokio::spawn(async move { events.dispatch().await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !second.is_finished(),
        "it waits for the process that holds the first"
    );
    assert_eq!(w.deliveries(DeliveryState::Pending).await, Vec::new());
    other.rollback().await.unwrap();
    assert_eq!(second.await.unwrap().unwrap(), 2);
    w.drain().await;
    assert_eq!(seen(&[object]), [1, 2]);
    w.drop().await;
}

#[tokio::test]
async fn two_processes_deliver_the_events_of_each_object_in_their_order() {
    const EACH: i64 = 45;
    let w = world().await;
    let objects: Vec<uuid::Uuid> = (0..8).map(|_| uuid::Uuid::now_v7()).collect();
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").unwrap();
    let mut processes = Vec::new();
    for _ in 0..2 {
        let db = Database::connect(&url, w.db.prefix().clone(), 4).await.unwrap();
        let events = Events::new(db.clone());
        let dispatcher = Dispatcher::new(events, &[&TESTING], ServiceContext::default());
        let runners = [0, 1].map(|_| {
            let dispatcher = dispatcher.clone();
            tokio::spawn(async move {
                loop {
                    if !dispatcher.run_once().await.unwrap() {
                        tokio::time::sleep(Duration::from_millis(2)).await;
                    }
                }
            })
        });
        processes.push((db, runners));
    }
    for n in 0..EACH {
        for object in &objects {
            w.publish(*object, n).await;
        }
    }
    until(async || {
        w.hurry().await;
        w.deliveries(DeliveryState::Pending).await.is_empty()
            && w.events.dispatch().await.unwrap() == 0
            && SEEN
                .lock()
                .unwrap()
                .iter()
                .filter(|(o, _)| objects.contains(o))
                .count()
                >= objects.len() * usize::try_from(EACH).unwrap()
    })
    .await;
    for (db, runners) in processes {
        for runner in runners {
            runner.abort();
            assert!(runner.await.unwrap_err().is_cancelled(), "no run failed");
        }
        db.close().await;
    }
    for object in &objects {
        assert_eq!(seen(&[*object]), (0..EACH).collect::<Vec<_>>());
    }
    w.drop().await;
}

#[tokio::test]
async fn the_audit_log_is_read_by_scope_and_by_actor_newest_first() {
    let w = world().await;
    let (here, there) = (uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
    let (ana, bea) = (uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
    for (scope, actor, summary) in [
        (here, ana, "ana here"),
        (there, ana, "ana there"),
        (here, bea, "bea here"),
    ] {
        let mut tx = w.db.begin().await.unwrap();
        let mut event = Publish::new("testing.audited", None, json!({}));
        event.scope = Some(scope);
        event.actor = Some(actor);
        event.summary = Some(summary.to_owned());
        w.events.publish_in(&mut tx, event).await.unwrap();
        tx.commit().await.unwrap();
    }
    let read = async |scope: Option<uuid::Uuid>, actor: Option<uuid::Uuid>, limit| {
        let entries = w.audit(scope, actor, limit).await;
        assert!(entries.is_sorted_by(|a, b| a.at >= b.at), "newest first");
        entries.into_iter().map(|entry| entry.summary).collect::<Vec<_>>()
    };
    let sorted = |mut all: Vec<String>| {
        all.sort();
        all
    };
    let in_scope = read(Some(here), None, 10).await;
    assert_eq!(read(Some(here), None, 1).await, in_scope[..1], "the newest one");
    assert_eq!(sorted(in_scope), ["ana here", "bea here"]);
    assert_eq!(sorted(read(None, Some(ana), 10).await), ["ana here", "ana there"]);
    assert_eq!(read(Some(here), Some(ana), 10).await, ["ana here"]);
    w.drop().await;
}
