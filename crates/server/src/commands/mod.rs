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

//! The commands of the binary: serve a role, upgrade, check or downgrade the installation, and look at
//! its components and their history.

pub mod cli;
pub mod install;
pub mod reference;
pub mod status;

use std::sync::Arc;

use kampus_access::Access;
use kampus_common::{Error, PLATFORM_VERSION, Result, SystemClock};
use kampus_db::{Database, UpgradePlan, Upgrader};
use kampus_events::{Dispatcher, Events};
use kampus_files::Files;
use kampus_identity::LogCourier;
use kampus_module::run::stopped_for;
use kampus_plugins::Plugins;
use kampus_tasks::{Scheduler, Tasks, Worker};
use tokio::net::TcpListener;

use crate::config::{Config, LogFormat};
use crate::http::campus::Campuses;
use crate::http::{Api, AppState, router};
use crate::wiring::components;
use crate::wiring::modules::SCHEMAS;
use crate::wiring::registry::MODULES;
use crate::wiring::services::{Parts, Services};

/// How long requests in hand may go on once the process was told to stop; the background work has as long.
const GRACE: std::time::Duration = std::time::Duration::from_secs(20);

/// How many jobs, and how many deliveries of events, a process runs at once: a quarter of its connections each, so
/// that the background work of a process with every role leaves half of them to its requests.
fn runners(config: &Config) -> u32 {
    (config.database_pool_size / 4).clamp(1, 16)
}

/// The name of this process in the attempts of jobs: its role, its host and its number, since every container calls
/// its process 1.
fn worker_name(config: &Config) -> String {
    let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "host".to_owned());
    format!("{}-{host}-{}", config.role, std::process::id())
}

/// Starts logging as the configuration asks: JSON lines by default, with the request id in each span.
pub fn init_logging(config: &Config) {
    let filter = tracing_subscriber::EnvFilter::try_new(&config.log_level)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    let result = match config.log_format {
        LogFormat::Json => builder.json().with_current_span(true).try_init(),
        LogFormat::Text => builder.try_init(),
    };
    drop(result);
}

/// Connects to the database of the installation.
pub(crate) async fn connect(config: &Config) -> Result<Database> {
    Database::connect(
        &config.database_url,
        config.database_prefix.clone(),
        config.database_pool_size,
    )
    .await
}

/// The upgrader of this build, once its components pass their checks.
pub(crate) fn upgrader(db: &Database) -> Result<Upgrader<'_>> {
    let blocking: Vec<String> = components::problems(PLATFORM_VERSION)
        .iter()
        .filter(|p| p.blocking)
        .map(ToString::to_string)
        .collect();
    if !blocking.is_empty() {
        return Err(Error::conflict("server.components_invalid").with_param("problems", blocking.join("; ")));
    }
    Ok(Upgrader::new(db, &SCHEMAS, PLATFORM_VERSION)
        .upgrading_from(kampus_common::PLATFORM.upgrade_from)
        .with_components(components::records()))
}

/// Serves a role until the process receives a stop signal.
///
/// The database must match this build; when it does not, pending steps are applied if the configuration
/// allows it, and otherwise the process refuses to start.
///
/// # Errors
///
/// A `conflict` error when the database does not match this build, and an `unavailable` error when the
/// database or the listener cannot be reached.
pub async fn serve(config: &Config) -> Result<()> {
    crate::http::metrics::install();
    let db = connect(config).await?;
    let upgrader = upgrader(&db)?;
    let plan = upgrader.plan().await?;
    if !plan.is_current() {
        if config.upgrade_on_start && plan.problems.is_empty() {
            let report = upgrader.apply(false).await?;
            tracing::info!(
                applied = report.applied.len(),
                installed = report.installed,
                "upgrade on start finished"
            );
        } else {
            return Err(not_current(&plan));
        }
    }
    crate::wiring::modules::sync_declarations(&db).await?;

    let listener = TcpListener::bind(config.http_address).await.map_err(|error| {
        Error::unavailable("server.bind")
            .with_param("address", config.http_address.to_string())
            .with_source(error)
    })?;
    tracing::info!(role = %config.role, address = %config.http_address, version = PLATFORM_VERSION, "kampus started");
    let ports = crate::wiring::ports::Ports::open(config).await?;
    let services = services(config, &db, &ports)?;
    let api = match (&services, config.role.serves_api()) {
        (Some(services), true) => Some(Api {
            campuses: Campuses::new(config.tenancy.clone(), services.access.clone()),
            services: services.clone(),
        }),
        _ => None,
    };
    let (stop, stopped) = tokio::sync::watch::channel(false);
    let mut background = Vec::new();
    if let Some(services) = &services {
        let plugins = services.context.service::<Plugins>()?;
        plugins.refresh().await?;
        background.push(tokio::spawn(plugins.watch(stopped.clone())));
    }
    if let Some(services) = services.as_ref().filter(|_| config.role.runs_jobs()) {
        let worker = Worker::new(
            Tasks::new(db.clone()),
            MODULES.iter().flat_map(|m| m.jobs.iter().copied()),
            services.context.clone(),
            worker_name(config),
        )
        .with_installed(services.modules.clone())
        .with_runners(runners(config));
        background.push(tokio::spawn(worker.run(stopped.clone())));
        let dispatcher = Dispatcher::new(Events::new(db.clone()), MODULES, services.context.clone())
            .with_installed(services.modules.clone())
            .with_runners(runners(config));
        background.push(tokio::spawn(dispatcher.run(stopped.clone())));
    }
    if config.role.runs_schedules() {
        background.push(tokio::spawn(
            Scheduler::new(Tasks::new(db.clone())).run(stopped.clone()),
        ));
    }
    let app = router(
        AppState {
            db: db.clone(),
            modules: SCHEMAS.as_slice(),
            ports,
            trusted_proxies: std::sync::Arc::new(config.trusted_proxies.clone()),
        },
        api.as_ref(),
    );
    let told = stop.clone();
    tokio::spawn(async move {
        shutdown_signal().await;
        told.send_replace(true);
    });
    let serving = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(stopped_for(stopped.clone(), std::time::Duration::ZERO));
    let served = tokio::select! {
        served = serving => served.map_err(|error| Error::unavailable("server.http").with_source(error)),
        () = stopped_for(stopped, GRACE) => {
            tracing::warn!("requests were still open when the time to stop ended");
            Ok(())
        }
    };
    stop.send_replace(true);
    for task in background {
        drop(task.await);
    }
    served?;
    db.close().await;
    tracing::info!("kampus stopped");
    Ok(())
}

/// The services of the modules, for the roles that serve the API or run jobs; the scheduler only fires
/// schedules and needs none.
///
/// # Errors
///
/// `validation` when such a role has no secret key, or serves the API without a site address; the error of a module
/// that cannot build its services.
fn services(config: &Config, db: &Database, ports: &crate::wiring::ports::Ports) -> Result<Option<Services>> {
    if !config.role.serves_api() && !config.role.runs_jobs() {
        return Ok(None);
    }
    let missing = |key: &str| {
        Error::validation(
            "server.config_invalid",
            vec![kampus_common::FieldError::new(key, "required")],
        )
    };
    let site_url = match (&config.site_url, config.role.serves_api()) {
        (Some(url), _) => url.clone(),
        (None, true) => return Err(missing("KAMPUS_SITE_URL")),
        (None, false) => String::new(),
    };
    let secret_key = config
        .secret_key
        .clone()
        .ok_or_else(|| missing("KAMPUS_SECURITY_SECRET_KEY"))?;
    Services::build(Parts {
        client_url: config.client_url.clone(),
        ..Parts::new(db.clone(), ports, site_url, secret_key, Arc::new(LogCourier))
    })
    .map(Some)
}

/// Applies every pending upgrade step, from whichever release the installation is on.
///
/// # Errors
///
/// A `conflict` error when a problem stops the upgrade, and an `unavailable` error when a step fails.
pub async fn upgrade(config: &Config, new_installation: bool) -> Result<Vec<String>> {
    let db = connect(config).await?;
    let report = upgrader(&db)?.apply(new_installation).await?;
    db.close().await;
    Ok(report.applied.iter().map(ToString::to_string).collect())
}

/// Reports whether the installation matches this build, without changing anything.
///
/// # Errors
///
/// An `unavailable` error when the database cannot be read.
pub async fn check(config: &Config) -> Result<UpgradePlan> {
    let db = connect(config).await?;
    let plan = upgrader(&db)?.plan().await;
    db.close().await;
    plan
}

/// The error of a database that does not match this build.
fn not_current(plan: &UpgradePlan) -> Error {
    let mut reasons: Vec<String> = plan.problems.iter().map(ToString::to_string).collect();
    if !plan.installed {
        reasons.push("the installation does not exist: run `kampus-server upgrade`".to_owned());
    } else if !plan.pending.is_empty() || !plan.changes.is_empty() {
        reasons.push(format!(
            "{} pending upgrade step(s) and {} component version(s) to register: run `kampus-server upgrade`",
            plan.pending.len(),
            plan.changes.len()
        ));
    }
    Error::conflict("server.schema_not_current").with_param("reasons", reasons.join("; "))
}

/// Takes the installation back to this build's release and component versions.
///
/// # Errors
///
/// A `conflict` error when a step left no way to undo it or the build has problems, `unavailable` when
/// undoing fails.
pub async fn downgrade(config: &Config) -> Result<kampus_db::DowngradeReport> {
    let db = connect(config).await?;
    let report = upgrader(&db)?.downgrade().await;
    db.close().await;
    report
}

/// What an uninstall removed.
#[derive(Debug, Clone)]
pub struct Uninstalled {
    /// The component and the version it had.
    pub change: kampus_db::ComponentChange,
    /// The files of its areas.
    pub files: u64,
}

/// Removes a component that is installed but no longer in this build, with its tables, its data and its files, unless a
/// component of the build requires it. The content of its files leaves the store with the purge that follows.
///
/// # Errors
///
/// A `conflict` error when a component of the build requires it or it is still in the build,
/// `not_found` when it is not installed.
pub async fn uninstall(config: &Config, component: &str) -> Result<Uninstalled> {
    let needed_by: Vec<String> = components::build()
        .iter()
        .filter(|c| c.manifest.requires.iter().any(|r| r.component == component))
        .map(components::BuildComponent::name)
        .collect();
    if !needed_by.is_empty() {
        return Err(Error::conflict("server.component_required")
            .with_param("component", component)
            .with_param("required_by", needed_by.join(", ")));
    }
    let db = connect(config).await?;
    let change = Upgrader::new(&db, &SCHEMAS, PLATFORM_VERSION)
        .with_components(components::records())
        .uninstall(component)
        .await?;
    // The areas of the component are retired by the start of a build without it, which may not have happened yet.
    let files = Files::new(
        db.clone(),
        Access::new(db.clone(), Arc::new(SystemClock)),
        None,
        [0; 32],
        String::new(),
    );
    files.sync_declarations(MODULES).await?;
    let files = files.forget_uninstalled().await?;
    db.close().await;
    Ok(Uninstalled { change, files })
}

/// The connection of the commands that only read.
pub(crate) async fn read_only(config: &Config) -> Result<Database> {
    connect(config).await
}

/// Waits for Ctrl+C or, on Unix, SIGTERM, so in-flight requests finish before the process exits.
async fn shutdown_signal() {
    let interrupt = async {
        drop(tokio::signal::ctrl_c().await);
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
    tracing::info!("stop signal received");
}
