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

//! The service API of plugins, one file per step of their life, and how this process runs them.

pub mod campus;
pub mod declare;
pub mod failure;
pub mod grant;
pub mod list;
pub mod load;
mod migrate;
mod projection;
pub mod publisher;
pub mod remove;
pub mod run;
pub mod state;
pub mod upload;
pub mod view;

use std::sync::{Arc, OnceLock};

use kampus_access::{Acting, Actor};
use kampus_common::{Error, Result};
use kampus_events::Publish;
use kampus_module::{Modules, ServiceContext};
use kampus_plugin_host::outbound::{Outbound, SystemResolver};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::permissions::MANAGE;
use crate::{Parts, Plugins};
use campus::Campus;

/// Adds plugins to the services of the process. The modules of the campus come in the context, which this service
/// changes as plugins come and go; without them, as in a test that installs none, it keeps its own.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let shelf = Arc::default();
    let campus = Campus::new(
        &context,
        Arc::clone(&shelf),
        Outbound::new(Arc::new(SystemResolver)),
    )?;
    let plugins = Plugins(Arc::new(Parts {
        db: context.service()?,
        access: context.service()?,
        settings: context.service()?,
        events: context.service()?,
        files: context.service()?,
        customise: context.service()?,
        modules: context.service::<Modules>().unwrap_or_default(),
        declarer: context.service().ok(),
        shelf,
        campus: Arc::new(campus),
        host: OnceLock::new(),
        loading: tokio::sync::Mutex::new(()),
    }));
    Ok(context.with(plugins))
}

/// The error of a plugin that is not there.
fn not_found() -> Error {
    Error::not_found("plugins.plugin_not_found")
}

impl Plugins {
    /// Requires managing the plugins of the installation: in every campus, since a plugin runs in all of them.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage` in some campus.
    pub async fn require_manager(&self, actor: &Actor) -> Result<()> {
        self.0
            .access
            .authorized(*actor)
            .0
            .require_everywhere(MANAGE)
            .await
    }

    /// Requires managing the plugins of the installation with a recent sign-in, for what brings the code of others to
    /// the campus or takes data away from it.
    ///
    /// # Errors
    ///
    /// `permission_denied` as [`Plugins::require_manager`], and (`access.step_up_required`) when the last sign-in of
    /// the browser is too old.
    async fn require_deciding(&self, acting: &Acting) -> Result<()> {
        self.require_manager(&acting.actor).await?;
        self.0.access.require_recent_sign_in(acting)
    }

    /// Takes the turn to change the plugins of the installation, which ends with the transaction: only one change is
    /// made at a time, whoever makes it and in whatever process.
    async fn turn_in(&self, conn: &mut PgConnection) -> Result<()> {
        let mine: bool = sqlx::query_scalar("select pg_try_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(self.table("plugin"))
            .fetch_one(conn)
            .await
            .map_err(kampus_db::classify)?;
        if mine {
            Ok(())
        } else {
            Err(Error::conflict("plugins.busy"))
        }
    }

    /// Publishes something of the life of a plugin.
    async fn tell_in(
        &self,
        conn: &mut PgConnection,
        code: &str,
        actor: Option<&Actor>,
        payload: Value,
    ) -> Result<()> {
        let event = Publish {
            actor: actor.and_then(principal),
            ..Publish::new(code, None, payload)
        };
        self.0.events.publish_in(conn, event).await.map(drop)
    }

    /// Brings what the plugins declare to the rest of the campus, and has this process run what changed.
    async fn settle(&self) -> Result<()> {
        if let Some(declarer) = &self.0.declarer {
            declarer.declare().await?;
        }
        self.refresh().await.map(drop)
    }
}

/// The account behind an actor.
pub(crate) fn principal(actor: &Actor) -> Option<uuid::Uuid> {
    match actor {
        Actor::Principal(id) | Actor::ViewAs(id, _) => Some(id.as_uuid()),
        Actor::Visitor(_) => None,
    }
}

/// What every event about a plugin says of it.
fn about(id: &str, component: &str, version: &str) -> Value {
    json!({ "plugin": id, "component": component, "version": version })
}

/// The same with more.
fn with(mut payload: Value, more: Value) -> Value {
    if let (Value::Object(all), Value::Object(more)) = (&mut payload, more) {
        all.extend(more);
    }
    payload
}

/// Some bytes as hexadecimal digits.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}
