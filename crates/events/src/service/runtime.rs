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

//! The process that delivers events: it dispatches the committed events of the outbox and runs their
//! deliveries with the listeners this build declares, until it is told to stop.

use std::collections::HashMap;
use std::time::Duration;

use kampus_common::{ErrorKind, Result};
use kampus_module::run::{Outcome, settle, stopped_for};
use kampus_module::{EventRun, ListenerDeclaration, Module, Modules, ServiceContext};
use sqlx::Row;
use tokio::sync::watch;
use tokio::task::JoinSet;

use crate::service::delivery::{Claimed, Ended, MAX_ATTEMPTS, TIMEOUT_SECONDS};
use crate::{Events, sql};

/// How long an idle dispatcher waits before it looks for events again.
const IDLE: Duration = Duration::from_millis(500);

/// How long the delivery in hand may go on once the process was told to stop, before it is given back.
const GRACE: Duration = Duration::from_secs(20);

/// The listeners of this build by their id.
type Known = HashMap<uuid::Uuid, ListenerDeclaration>;

/// The key of a declared listener: its module, its name and its event.
type Key = (String, String, String);

/// The listeners a module declares, by their key.
fn listeners_of(module: &Module) -> impl Iterator<Item = (Key, ListenerDeclaration)> + use<> {
    let (name, listeners) = (module.name, module.listeners);
    listeners.iter().map(move |listener| {
        let key = (
            name.to_owned(),
            listener.name.to_owned(),
            listener.event.to_owned(),
        );
        (key, *listener)
    })
}

/// Dispatches events and runs their deliveries.
#[derive(Clone)]
pub struct Dispatcher {
    /// The events.
    events: Events,
    /// The listeners of this build.
    declared: HashMap<Key, ListenerDeclaration>,
    /// The modules of the campus, for the listeners of those installed while it runs.
    modules: Modules,
    /// The services the listeners use.
    services: ServiceContext,
    /// How many deliveries run at once.
    runners: u32,
}

impl std::fmt::Debug for Dispatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Dispatcher")
            .field("listeners", &self.declared.len())
            .finish_non_exhaustive()
    }
}

impl Dispatcher {
    /// A dispatcher of the listeners of these modules.
    #[must_use]
    pub fn new(events: Events, modules: &[&Module], services: ServiceContext) -> Self {
        Self {
            events,
            declared: modules.iter().flat_map(|m| listeners_of(m)).collect(),
            modules: Modules::default(),
            services,
            runners: 1,
        }
    }

    /// Runs the listeners of the modules installed on the campus too, as they come and go. What happens while one is
    /// away waits for it.
    #[must_use]
    pub fn with_installed(self, modules: Modules) -> Self {
        Self { modules, ..self }
    }

    /// Runs this many deliveries at once, so that a slow listener does not hold the others; those of one listener about
    /// one object still go one after the other.
    #[must_use]
    pub const fn with_runners(mut self, runners: u32) -> Self {
        self.runners = if runners == 0 { 1 } else { runners };
        self
    }

    /// The listeners of this build and of what is installed now, by their id.
    async fn listeners(&self) -> Result<Known> {
        let installed: HashMap<Key, ListenerDeclaration> = self
            .modules
            .installed()
            .into_iter()
            .flat_map(listeners_of)
            .collect();
        let rows = sqlx::query(sql(format!(
            "select id, module, name, type_code from {} where retired_at is null",
            self.events.table("listener")
        )))
        .fetch_all(self.events.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .filter_map(|r| {
                let key: Key = (r.get("module"), r.get("name"), r.get("type_code"));
                self.declared
                    .get(&key)
                    .or_else(|| installed.get(&key))
                    .map(|l| (r.get("id"), *l))
            })
            .collect())
    }

    /// Dispatches the outbox, then runs one delivery; whether there was anything to do.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; a listener's failure is recorded, not returned.
    pub async fn run_once(&self) -> Result<bool> {
        let dispatched = self.events.dispatch().await?;
        let listeners = self.listeners().await?;
        Ok(self.deliver_one(&listeners, std::future::pending()).await? || dispatched > 0)
    }

    /// Claims a delivery and runs it, unless `stopped` ends first, which gives it back; whether there was one.
    async fn deliver_one(&self, listeners: &Known, stopped: impl Future<Output = ()>) -> Result<bool> {
        let ids: Vec<uuid::Uuid> = listeners.keys().copied().collect();
        let Some(delivery) = self.events.claim(&ids).await? else {
            return Ok(false);
        };
        let Some(listener) = listeners.get(&delivery.listener) else {
            return Ok(true);
        };
        let started = std::time::Instant::now();
        let ended = if delivery.attempt > MAX_ATTEMPTS {
            Ended::Failed("the process stopped each time the listener ran".to_owned())
        } else {
            tokio::select! {
                ended = self.run_listener(listener, &delivery) => ended,
                () = stopped => Ended::Interrupted,
            }
        };
        let outcome = match &ended {
            Ended::Done => "done",
            Ended::Obsolete(_) => "obsolete",
            Ended::Failed(_) => "failed",
            Ended::Interrupted => "interrupted",
        };
        let name = format!("{}.{}", delivery.module, delivery.name);
        metrics::counter!("kampus_deliveries_total", "listener" => name.clone(), "outcome" => outcome)
            .increment(1);
        metrics::histogram!("kampus_delivery_duration_seconds", "listener" => name)
            .record(started.elapsed().as_secs_f64());
        self.events.finish(&delivery, &ended).await?;
        Ok(true)
    }

    /// Runs the listener of a delivery and answers how it ended.
    async fn run_listener(&self, listener: &ListenerDeclaration, delivery: &Claimed) -> Ended {
        let run = EventRun {
            event: &delivery.event,
            module: &delivery.module,
            services: &self.services,
        };
        let limit = Duration::from_secs(u64::from(TIMEOUT_SECONDS));
        match settle(limit, async move { (listener.run)(run).await }).await {
            Outcome::Done => Ended::Done,
            Outcome::Failed(error) if error.kind() == ErrorKind::NotFound => {
                Ended::Obsolete(error.to_string())
            }
            Outcome::Failed(error) => Ended::Failed(error.to_string()),
            Outcome::Panicked(message) => Ended::Failed(format!("the listener panicked: {message}")),
            Outcome::TimedOut => Ended::Failed("the listener went past its timeout".to_owned()),
        }
    }

    /// Delivers events until `stop` turns true; the deliveries in hand then have a while to end.
    pub async fn run(self, stop: watch::Receiver<bool>) {
        tracing::info!(
            listeners = self.declared.len(),
            runners = self.runners,
            "event dispatcher started"
        );
        let mut runners = JoinSet::new();
        for _ in 0..self.runners {
            runners.spawn(self.clone().serve(stop.clone()));
        }
        while let Some(ended) = runners.join_next().await {
            if let Err(error) = ended {
                tracing::error!(%error, "a runner of deliveries ended unexpectedly");
            }
        }
        tracing::info!("event dispatcher stopped");
    }

    /// One runner: it turns committed events into deliveries as they come and runs deliveries one at a time.
    async fn serve(self, mut stop: watch::Receiver<bool>) {
        let mut listeners = Known::new();
        let mut looked = None;
        while !*stop.borrow() {
            let busy = match self.turn(&mut listeners, &mut looked, &stop).await {
                Ok(busy) => busy,
                Err(error) => {
                    tracing::error!(%error, "event dispatcher could not reach the database");
                    false
                }
            };
            if !busy {
                tokio::select! {
                    () = tokio::time::sleep(IDLE) => {}
                    _ = stop.changed() => {}
                }
            }
        }
    }

    /// Dispatches the outbox and reads the listeners when it last did a while ago, then runs one delivery; whether
    /// there was anything to do.
    async fn turn(
        &self,
        listeners: &mut Known,
        looked: &mut Option<std::time::Instant>,
        stop: &watch::Receiver<bool>,
    ) -> Result<bool> {
        let mut dispatched = 0;
        if looked.is_none_or(|at| at.elapsed() >= IDLE) {
            dispatched = self.events.dispatch().await?;
            *listeners = self.listeners().await?;
            *looked = Some(std::time::Instant::now());
        }
        let delivered = self
            .deliver_one(listeners, stopped_for(stop.clone(), GRACE))
            .await?;
        Ok(delivered || dispatched > 0)
    }
}
