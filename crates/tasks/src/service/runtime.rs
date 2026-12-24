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
// @package   kampus-tasks
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The processes that run background work: workers claim and run jobs, and the scheduler fires the
//! schedules that are due. Both stop when told to, after the job or tick in hand.

use std::collections::HashMap;
use std::time::Duration;

use kampus_common::Result;
use kampus_module::run::{Outcome, settle, stopped_for};
use kampus_module::{JobDeclaration, JobRun, Modules, ServiceContext};
use tokio::sync::watch;
use tokio::task::JoinSet;

use crate::Tasks;
use crate::service::queue::{Claimed, Ended};

/// How long an idle worker waits before it looks for work again.
const IDLE: Duration = Duration::from_secs(2);

/// How often the lease of a job is renewed while it runs: three times in the length of the lease.
const RENEW: Duration = Duration::from_secs(20);

/// How often a busy worker looks for the jobs of workers that stopped; an idle one always does.
const RECOVER: Duration = Duration::from_secs(10);

/// How long the job in hand may go on once the process was told to stop, before it is given back.
const GRACE: Duration = Duration::from_secs(20);

/// How often the scheduler looks for schedules that are due.
const TICK: Duration = Duration::from_secs(20);

/// Claims and runs jobs of the types this build declares.
#[derive(Clone)]
pub struct Worker {
    /// The queue.
    tasks: Tasks,
    /// The handlers, by job type.
    handlers: HashMap<&'static str, JobDeclaration>,
    /// The modules of the campus, for the jobs of those installed while it runs.
    modules: Modules,
    /// The services the handlers use.
    services: ServiceContext,
    /// The name of this worker, kept with each attempt.
    name: String,
    /// How many jobs it runs at once.
    runners: u32,
}

impl std::fmt::Debug for Worker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Worker")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl Worker {
    /// A worker for the job types these declarations give.
    #[must_use]
    pub fn new(
        tasks: Tasks,
        jobs: impl IntoIterator<Item = JobDeclaration>,
        services: ServiceContext,
        name: String,
    ) -> Self {
        Self {
            tasks,
            handlers: jobs.into_iter().map(|j| (j.code, j)).collect(),
            modules: Modules::default(),
            services,
            name,
            runners: 1,
        }
    }

    /// Runs this many jobs at once, so that a long job does not hold the others; jobs that share a concurrency key
    /// still run one at a time.
    #[must_use]
    pub const fn with_runners(mut self, runners: u32) -> Self {
        self.runners = if runners == 0 { 1 } else { runners };
        self
    }

    /// Runs the jobs of the modules installed on the campus too, as they come and go.
    #[must_use]
    pub fn with_installed(self, modules: Modules) -> Self {
        Self { modules, ..self }
    }

    /// The handlers of what is installed now, by job type.
    fn installed(&self) -> HashMap<&'static str, JobDeclaration> {
        self.modules
            .installed()
            .into_iter()
            .flat_map(|module| module.jobs)
            .map(|job| (job.code, *job))
            .collect()
    }

    /// Recovers the jobs of stopped workers, then claims and runs one job; whether it found one.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; the job's own failure is recorded, not returned.
    pub async fn run_once(&self) -> Result<bool> {
        self.tasks.recover_lost().await?;
        self.work_one(std::future::pending()).await
    }

    /// Claims a job and runs it, unless `stopped` ends first, which gives it back; whether there was one.
    async fn work_one(&self, stopped: impl Future<Output = ()>) -> Result<bool> {
        let installed = self.installed();
        let types: Vec<String> = self
            .handlers
            .keys()
            .chain(installed.keys())
            .map(|k| (*k).to_owned())
            .collect();
        let Some(job) = self.tasks.claim(&self.name, &types).await? else {
            return Ok(false);
        };
        let code = job.type_code.as_str();
        let Some(handler) = self.handlers.get(code).or_else(|| installed.get(code)) else {
            return Ok(false);
        };
        let started = std::time::Instant::now();
        let ended = if job.attempt > job.max_attempts {
            Ended::Failed("the worker stopped each time the job ran".to_owned())
        } else {
            let mut lease = JoinSet::new();
            lease.spawn(self.clone().keep(job.clone()));
            tokio::select! {
                ended = self.run_job(handler, &job) => ended,
                _ = lease.join_next() => return Ok(true),
                () = stopped => Ended::Interrupted,
            }
        };
        let outcome = match &ended {
            Ended::Succeeded => "succeeded",
            Ended::Failed(_) => "failed",
            Ended::TimedOut => "timed_out",
            Ended::Interrupted => "interrupted",
        };
        metrics::counter!("kampus_jobs_total", "job" => job.type_code.clone(), "outcome" => outcome)
            .increment(1);
        metrics::histogram!("kampus_job_duration_seconds", "job" => job.type_code.clone())
            .record(started.elapsed().as_secs_f64());
        self.tasks.finish(&job, ended).await?;
        Ok(true)
    }

    /// Runs the handler of a job and answers how it ended.
    async fn run_job(&self, handler: &JobDeclaration, job: &Claimed) -> Ended {
        let run = JobRun {
            job: job.id.as_uuid(),
            code: &job.type_code,
            payload: &job.payload,
            services: &self.services,
        };
        let limit = Duration::from_secs(u64::try_from(job.timeout_seconds).unwrap_or(60));
        match settle(limit, async move { (handler.run)(run).await }).await {
            Outcome::Done => Ended::Succeeded,
            Outcome::Failed(error) => Ended::Failed(error.to_string()),
            Outcome::Panicked(message) => Ended::Failed(format!("the job panicked: {message}")),
            Outcome::TimedOut => Ended::TimedOut,
        }
    }

    /// Renews the lease of a job for as long as it is this worker's, and ends when it no longer is: another worker
    /// has it, so running it here must stop. It is a task of its own, so that a job that keeps its thread busy does
    /// not lose its lease.
    async fn keep(self, job: Claimed) {
        loop {
            tokio::time::sleep(RENEW).await;
            match self.tasks.renew(&job).await {
                Ok(true) => {}
                Ok(false) => {
                    tracing::warn!(job = %job.id, type_code = job.type_code, "a job lost its lease while it ran");
                    return;
                }
                Err(error) => {
                    tracing::warn!(%error, job = %job.id, "the lease of a job could not be renewed");
                }
            }
        }
    }

    /// Runs jobs until `stop` turns true; the jobs in hand then have a while to end, and go back to the queue if
    /// they do not.
    pub async fn run(self, stop: watch::Receiver<bool>) {
        tracing::info!(
            worker = self.name,
            types = self.handlers.len(),
            runners = self.runners,
            "worker started"
        );
        let name = self.name.clone();
        let mut runners = JoinSet::new();
        for _ in 0..self.runners {
            runners.spawn(self.clone().serve(stop.clone()));
        }
        while let Some(ended) = runners.join_next().await {
            if let Err(error) = ended {
                tracing::error!(%error, "a runner of jobs ended unexpectedly");
            }
        }
        tracing::info!(worker = name, "worker stopped");
    }

    /// One runner: it runs jobs one at a time.
    async fn serve(self, mut stop: watch::Receiver<bool>) {
        let mut recovered: Option<std::time::Instant> = None;
        let mut found = false;
        while !*stop.borrow() {
            let turn = async {
                if !found || recovered.is_none_or(|at| at.elapsed() >= RECOVER) {
                    self.tasks.recover_lost().await?;
                    recovered = Some(std::time::Instant::now());
                }
                self.work_one(stopped_for(stop.clone(), GRACE)).await
            };
            found = match turn.await {
                Ok(found) => found,
                Err(error) => {
                    tracing::error!(%error, "worker could not reach the queue");
                    false
                }
            };
            if !found {
                tokio::select! {
                    () = tokio::time::sleep(IDLE) => {}
                    _ = stop.changed() => {}
                }
            }
        }
    }
}

/// Fires the schedules that are due.
#[derive(Debug, Clone)]
pub struct Scheduler {
    /// The queue.
    tasks: Tasks,
}

impl Scheduler {
    /// A scheduler of the installation.
    #[must_use]
    pub const fn new(tasks: Tasks) -> Self {
        Self { tasks }
    }

    /// Fires due schedules until `stop` turns true.
    pub async fn run(self, mut stop: watch::Receiver<bool>) {
        tracing::info!("scheduler started");
        while !*stop.borrow() {
            match self.tasks.tick().await {
                Ok(0) => {}
                Ok(enqueued) => tracing::info!(enqueued, "schedules fired"),
                Err(error) => tracing::error!(%error, "scheduler could not fire its schedules"),
            }
            tokio::select! {
                () = tokio::time::sleep(TICK) => {}
                _ = stop.changed() => {}
            }
        }
        tracing::info!("scheduler stopped");
    }
}
