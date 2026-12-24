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

//! The plugins a process runs. Each process keeps those that are installed, compiled and ready, and looks every little
//! while whether something changed: a plugin installed through one process runs in all of them a moment later, and one
//! that is disabled stops in all of them, without starting any again.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use kampus_common::{Error, ErrorKind, Result};
use kampus_module::Module;
use kampus_plugin_host::engine::Options;
use kampus_plugin_host::package::Texts;
use kampus_plugin_host::package::icon::Icon;
use kampus_plugin_host::{Capability, Host, Manifest, Plugin};
use sha2::{Digest, Sha256};
use sqlx::Row;
use sqlx::postgres::PgRow;
use tokio::sync::watch;

use super::projection::{Projected, projected};
use crate::{Plugins, State, sql};

/// How often a process looks whether the plugins changed.
const LOOK: Duration = Duration::from_secs(2);

/// How many times in a row a plugin fails before it is disabled.
pub(super) const IN_A_ROW: u32 = 5;

/// A plugin of this process.
pub struct Loaded {
    /// Its identifier.
    pub id: String,
    /// Its name in the campus.
    pub component: String,
    /// The version that runs.
    pub version: String,
    /// What it says about itself.
    pub manifest: Manifest,
    /// Its texts, by language and key.
    pub texts: Texts,
    /// Its icons, by name.
    pub icons: BTreeMap<String, Icon>,
    /// The plugin ready to run; none while it is disabled or when it could not be loaded.
    pub(super) plugin: Option<Plugin>,
    /// What was wrong when it could not be loaded.
    pub(super) problem: Option<String>,
    /// How many times it changed.
    pub(super) revision: i64,
    /// What it adds to the modules of the campus.
    module: &'static Module,
    /// How many times in a row it failed in this process.
    in_a_row: AtomicU32,
}

impl std::fmt::Debug for Loaded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Loaded")
            .field("component", &self.component)
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

impl Loaded {
    /// Whether it runs in this process.
    #[must_use]
    pub const fn runs(&self) -> bool {
        self.plugin.is_some()
    }

    /// Notes that a call ended well.
    pub(super) fn went_well(&self) {
        self.in_a_row.store(0, Ordering::Relaxed);
    }

    /// Notes that a call failed; whether it was one too many.
    pub(super) fn went_wrong(&self) -> bool {
        self.in_a_row.fetch_add(1, Ordering::Relaxed) + 1 == IN_A_ROW
    }

    /// A text in a language, in its base language or in English.
    #[must_use]
    pub fn text(&self, language: &str, key: &str) -> Option<&str> {
        let base = language.split(['-', '_']).next().unwrap_or_default();
        [language, base, "en"]
            .iter()
            .find_map(|l| self.texts.get(*l).and_then(|texts| texts.get(key)))
            .map(String::as_str)
    }
}

/// The plugins of a process, by name.
#[derive(Debug, Default)]
pub(crate) struct Shelf(RwLock<BTreeMap<String, Arc<Loaded>>>);

impl Shelf {
    /// A plugin by its name.
    pub(crate) fn get(&self, component: &str) -> Option<Arc<Loaded>> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(component)
            .cloned()
    }

    /// Every plugin, by name.
    pub(crate) fn all(&self) -> Vec<Arc<Loaded>> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .cloned()
            .collect()
    }

    /// Puts other plugins in the place of these.
    fn put(&self, plugins: BTreeMap<String, Arc<Loaded>>) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = plugins;
    }
}

/// The value of a column kept as a document.
pub(crate) fn document<T: serde::de::DeserializeOwned>(row: &PgRow, column: &str) -> Result<T> {
    serde_json::from_value(row.get(column)).map_err(|error| {
        Error::internal("plugins.stored_invalid")
            .with_param("column", column.to_owned())
            .with_source(error)
    })
}

impl Plugins {
    /// The engine, made when it is first needed: a campus without plugins never makes one.
    pub(super) fn host(&self) -> Result<Arc<Host>> {
        if let Some(host) = self.0.host.get() {
            return Ok(host.clone());
        }
        let host = Arc::new(Host::new(self.0.campus.clone(), Options::default())?);
        Ok(self.0.host.get_or_init(|| host).clone())
    }

    /// A plugin that is installed, as this process has it.
    #[must_use]
    pub fn loaded(&self, component: &str) -> Option<Arc<Loaded>> {
        self.0.shelf.get(component)
    }

    /// The plugins this process has, by name.
    #[must_use]
    pub fn all_loaded(&self) -> Vec<Arc<Loaded>> {
        self.0.shelf.all()
    }

    /// Loads what changed since the last time, and forgets what is gone; whether anything did.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails. A plugin that cannot be loaded is no error: it is told in the list of
    /// plugins and in the log, and the others go on.
    pub async fn refresh(&self) -> Result<bool> {
        let _turn = self.0.loading.lock().await;
        let there: BTreeMap<String, i64> = sqlx::query(sql(format!(
            "select component, revision from {} where state in ('enabled', 'disabled')",
            self.table("plugin")
        )))
        .fetch_all(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| (r.get::<String, _>("component"), r.get("revision")))
        .filter(|(component, _)| self.require_own_name(component).is_ok())
        .collect();
        let mut plugins: BTreeMap<String, Arc<Loaded>> = self
            .0
            .shelf
            .all()
            .into_iter()
            .map(|p| (p.component.clone(), p))
            .collect();
        let had = plugins.len();
        plugins.retain(|component, _| there.contains_key(component));
        let changed: Vec<String> = there
            .into_iter()
            .filter(|(component, revision)| plugins.get(component).is_none_or(|p| p.revision != *revision))
            .map(|(component, _)| component)
            .collect();
        if changed.is_empty() && plugins.len() == had {
            return Ok(false);
        }
        for component in changed {
            match self.load(&component).await {
                Ok(Some(loaded)) => drop(plugins.insert(component, Arc::new(loaded))),
                Ok(None) => drop(plugins.remove(&component)),
                Err(error) if error.kind() == ErrorKind::Unavailable => return Err(error),
                Err(error) => {
                    tracing::error!(plugin = component, %error, "a plugin is left out: it could not be read");
                    plugins.remove(&component);
                }
            }
        }
        self.0
            .modules
            .install(plugins.values().map(|p| p.module).collect());
        self.0.shelf.put(plugins);
        Ok(true)
    }

    /// Reads a plugin from the database and makes it ready; none when it is gone since.
    async fn load(&self, component: &str) -> Result<Option<Loaded>> {
        let Some(row) = sqlx::query(sql(format!(
            "select p.id, p.component, p.state, p.revision, v.id as version_id, v.version, v.manifest, v.texts, v.icons,
                    case when p.state = 'enabled' then k.component end as code, k.digest,
                    array(select g.capability from {} g where g.version_id = v.id) as granted
             from {} p join {} v on v.plugin_id = p.id and v.state = 'current' join {} k on k.version_id = v.id
             where p.component = $1 and p.state in ('enabled', 'disabled')",
            self.table("grant"),
            self.table("plugin"),
            self.table("version"),
            self.table("package")
        )))
        .bind(component)
        .fetch_optional(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?
        else {
            return Ok(None);
        };
        let manifest: Manifest = document(&row, "manifest")?;
        let Projected {
            enabled, disabled, ..
        } = projected(row.get("version_id"), &manifest, self.0.modules.built());
        let (mut plugin, mut problem) = (None, None);
        if let Some(code) = row.get::<Option<Vec<u8>>, _>("code") {
            let granted: Vec<String> = row.get("granted");
            match self
                .ready(manifest.clone(), code, &row.get::<Vec<u8>, _>("digest"), &granted)
                .await
            {
                Ok(ready) => plugin = Some(ready),
                Err(error) => {
                    tracing::error!(plugin = component, %error, "a plugin could not be loaded");
                    problem = Some(error.code().to_owned());
                }
            }
        }
        Ok(Some(Loaded {
            id: row.get("id"),
            component: component.to_owned(),
            version: row.get("version"),
            texts: document(&row, "texts")?,
            icons: document(&row, "icons")?,
            manifest,
            revision: row.get("revision"),
            module: if plugin.is_some() { enabled } else { disabled },
            plugin,
            problem,
            in_a_row: AtomicU32::new(0),
        }))
    }

    /// The plugin of a stored component, once it is the one that was installed.
    async fn ready(
        &self,
        manifest: Manifest,
        code: Vec<u8>,
        digest: &[u8],
        granted: &[String],
    ) -> Result<Plugin> {
        if Sha256::digest(&code).as_slice() != digest {
            return Err(Error::internal("plugins.package_changed"));
        }
        let granted: BTreeSet<Capability> = granted.iter().filter_map(|c| c.parse().ok()).collect();
        self.host()?.load(manifest, code, granted).await
    }

    /// Keeps the plugins of this process as those of the campus until `stop` turns true.
    pub async fn watch(self, mut stop: watch::Receiver<bool>) {
        while !*stop.borrow() {
            match self.refresh().await {
                Ok(false) => {}
                Ok(true) => tracing::info!(plugins = self.0.shelf.all().len(), "the plugins changed"),
                Err(error) => tracing::error!(%error, "the plugins of the campus could not be read"),
            }
            tokio::select! {
                () = tokio::time::sleep(LOOK) => {}
                _ = stop.changed() => {}
            }
        }
    }

    /// The state a plugin is in, with its identifier; none when there is none, or it was removed.
    pub(super) async fn state_of(&self, component: &str) -> Result<Option<(String, State)>> {
        let row = sqlx::query(sql(format!(
            "select id, state from {} where component = $1",
            self.table("plugin")
        )))
        .bind(component)
        .fetch_optional(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.and_then(|r| Some((r.get("id"), State::read(r.get("state"))?))))
    }
}
