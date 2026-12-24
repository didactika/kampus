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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Having plugins work: their jobs, what they listen to, and what is done when a call fails.

use std::sync::Arc;

use kampus_common::{Error, Result};
use kampus_module::{Event, EventRun, JobFuture, JobRun};
use kampus_plugin_host::engine::{Call, CallError, Called, Happened};
use time::OffsetDateTime;

use super::load::Loaded;
use crate::Plugins;

/// A call for nobody: a job, an event, or a plugin that prepares what it needs.
pub(super) fn alone(scope: Option<uuid::Uuid>, cause: Option<&Event>) -> Call {
    Call {
        account: None,
        viewing: None,
        campus: None,
        scope,
        language: "en".to_owned(),
        time_zone: "UTC".to_owned(),
        now: OffsetDateTime::now_utc(),
        request_id: uuid::Uuid::now_v7().to_string(),
        cause: cause.cloned().map(Arc::new),
    }
}

/// The plugin a piece of work is of. It is retried later when this process does not run it: it was just disabled, or
/// just installed and has not got here yet.
fn runner(plugins: &Plugins, component: &str) -> Result<Arc<Loaded>> {
    plugins
        .loaded(component)
        .filter(|p| p.runs())
        .ok_or_else(|| Error::unavailable("plugins.not_running").with_param("plugin", component.to_owned()))
}

/// Runs a job of a plugin, by its type `<component>.<name>`.
pub(super) fn job(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let plugins = run.services.service::<Plugins>()?;
        let (component, name) = run
            .code
            .split_once('.')
            .ok_or_else(|| Error::internal("plugins.job_unknown"))?;
        let loaded = runner(&plugins, component)?;
        let Some(plugin) = &loaded.plugin else {
            return Ok(());
        };
        let done = plugin.run(alone(None, None), name, run.payload).await;
        plugins.judged(&loaded, done).await
    })
}

/// Tells a plugin of an event it listens to.
pub(super) fn listener(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let plugins = run.services.service::<Plugins>()?;
        let loaded = runner(&plugins, run.module)?;
        let Some(plugin) = &loaded.plugin else {
            return Ok(());
        };
        let event = run.event;
        let happened = Happened {
            id: event.id,
            code: event.code.clone(),
            actor: event.actor,
            object: event.object,
            payload: event.payload.clone(),
            at: event.occurred_at.as_offset_date_time(),
        };
        let done = plugin.handle(alone(event.scope, Some(event)), &happened).await;
        plugins.judged(&loaded, done).await
    })
}

impl Plugins {
    /// What a call to a plugin ended in, for whoever made it. A failure is written down, and too many in a row disable
    /// the plugin; what the plugin refuses is no failure of it.
    pub(super) async fn judged<T: Send>(&self, loaded: &Loaded, called: Called<T>) -> Result<T> {
        match called {
            Ok(answer) => {
                loaded.went_well();
                Ok(answer)
            }
            Err(CallError::Refused(error)) => {
                loaded.went_well();
                Err(error)
            }
            Err(CallError::Failed(failure)) => {
                if let Err(error) = self.failed(loaded, &failure).await {
                    tracing::error!(plugin = loaded.component, %error, "a failure of a plugin could not be kept");
                }
                Err(Error::unavailable("plugins.plugin_failed")
                    .with_param("plugin", loaded.component.clone()))
            }
        }
    }
}
