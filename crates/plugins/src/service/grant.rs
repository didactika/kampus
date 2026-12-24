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

//! Granting what a version asks for, which installs it or puts it in the place of the one before. The tables, what it
//! was granted and its state change together or not at all.

use std::collections::BTreeSet;

use kampus_access::{Acting, Actor};
use kampus_common::{Error, Result};
use kampus_plugin_host::Manifest;
use serde_json::json;
use sqlx::{PgConnection, Row};

use super::load::document;
use super::{about, hex, not_found, with};
use crate::events::{INSTALLED, UPGRADED};
use crate::{PluginDetail, Plugins, sql};

/// A version that waits, as it is granted.
struct Waiting {
    /// The version.
    id: uuid::Uuid,
    /// The manifest.
    manifest: Manifest,
    /// The component.
    code: Vec<u8>,
    /// The key it was signed with.
    key: Option<Vec<u8>>,
}

impl Plugins {
    /// Grants what the version of a plugin that waits asks for, all of it, and has it run. Whoever grants repeats the
    /// digest of the package and what it asks for: it is that one, and nothing more, that they looked at. A plugin that
    /// somebody disabled is upgraded and stays disabled; one that was disabled because it kept failing runs again.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage` or a recent sign-in; `not_found` when nothing waits; `conflict`
    /// (`plugins.package_changed`) for another package or other capabilities than those that wait, (`plugins.busy`)
    /// while another plugin changes, (`plugins.name_taken`) for the name of something built with the campus, and (`plugins.migration_failed`) when its tables could not be made, which leaves
    /// everything as it was; `validation` when its publisher is not trusted any more.
    pub async fn grant(
        &self,
        acting: &Acting,
        component: &str,
        digest: &str,
        capabilities: &BTreeSet<String>,
    ) -> Result<PluginDetail> {
        self.require_deciding(acting).await?;
        self.require_own_name(component)?;
        let waiting = self.waiting(component, digest).await?;
        let asked: BTreeSet<String> = waiting.manifest.capabilities.keys().cloned().collect();
        if asked != *capabilities {
            return Err(Error::conflict("plugins.package_changed"));
        }
        self.trusted(&waiting.manifest.plugin.publisher, waiting.key.as_deref())
            .await?;
        super::projection::check(waiting.id, &waiting.manifest, self.0.modules.built())?;
        let granted = waiting.manifest.requested().into_iter().collect();
        self.host()?
            .load(waiting.manifest.clone(), waiting.code, granted)
            .await?;
        let mut tx = self.0.db.begin().await?;
        self.turn_in(&mut tx).await?;
        self.put_in_place_in(&mut tx, &acting.actor, waiting.id, &waiting.manifest)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.settle().await?;
        self.greet(component).await?;
        self.plugin(&acting.actor, component).await
    }

    /// The version of a plugin that waits, when it is the one with a digest.
    async fn waiting(&self, component: &str, digest: &str) -> Result<Waiting> {
        let row = sqlx::query(sql(format!(
            "select v.id, v.manifest, v.key, v.digest, k.component as code from {} p
             join {} v on v.plugin_id = p.id and v.state = 'waiting' join {} k on k.version_id = v.id
             where p.component = $1",
            self.table("plugin"),
            self.table("version"),
            self.table("package")
        )))
        .bind(component)
        .fetch_optional(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(not_found)?;
        if hex(&row.get::<Vec<u8>, _>("digest")) != digest {
            return Err(Error::conflict("plugins.package_changed"));
        }
        Ok(Waiting {
            id: row.get("id"),
            manifest: document(&row, "manifest")?,
            code: row.get("code"),
            key: row.get("key"),
        })
    }

    /// Makes the tables of a version and puts it in the place of the one before, granted what it asks for.
    async fn put_in_place_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        version: uuid::Uuid,
        manifest: &Manifest,
    ) -> Result<()> {
        let id = &manifest.plugin.id;
        let still: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where id = $1 and state = 'waiting' for update",
            self.table("version")
        )))
        .bind(version)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if still.is_none() {
            return Err(Error::conflict("plugins.package_changed"));
        }
        self.migrate_in(conn, manifest).await?;
        let before: Option<String> = sqlx::query_scalar(sql(format!(
            "delete from {} where plugin_id = $1 and state = 'current' returning version",
            self.table("version")
        )))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "update {} set state = 'current', follows = $2 where id = $1",
            self.table("version")
        )))
        .bind(version)
        .bind(&before)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let capabilities: Vec<&String> = manifest.capabilities.keys().collect();
        sqlx::query(sql(format!(
            "insert into {} (version_id, capability) select $1, unnest($2::text[])",
            self.table("grant")
        )))
        .bind(version)
        .bind(&capabilities)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "update {plugin} p set
                 state = case when p.state = 'disabled' and p.reason = 'administrator' then 'disabled' else 'enabled' end,
                 reason = case when p.state = 'disabled' and p.reason = 'administrator' then p.reason end,
                 signed = (select v.key is not null from {version} v where v.id = $2),
                 installed_at = case when $3 then p.installed_at else now() end,
                 revision = p.revision + 1, changed_at = now()
             where p.id = $1",
            plugin = self.table("plugin"),
            version = self.table("version")
        )))
        .bind(id)
        .bind(version)
        .bind(before.is_some())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let told = with(
            about(id, &manifest.component(), &manifest.plugin.version),
            json!({ "capabilities": capabilities }),
        );
        match before {
            Some(from) => {
                let told = with(told, json!({ "from": from }));
                self.tell_in(conn, UPGRADED, Some(actor), told).await
            }
            None => self.tell_in(conn, INSTALLED, Some(actor), told).await,
        }
    }

    /// Lets a plugin that runs prepare what its version needs, once: when it is installed, and when it takes the place
    /// of another version. It works for nobody then. When it fails the failure is told with the others, and it is asked
    /// again the next time it is enabled.
    pub(super) async fn greet(&self, component: &str) -> Result<()> {
        let Some(loaded) = self.loaded(component) else {
            return Ok(());
        };
        let Some(plugin) = &loaded.plugin else {
            return Ok(());
        };
        let marked = |greeted: bool| {
            sql(format!(
                "update {} set greeted = {greeted} where plugin_id = $1 and version = $2 and state = 'current'
                 and greeted <> {greeted} returning follows",
                self.table("version")
            ))
        };
        let row = sqlx::query(marked(true))
            .bind(&loaded.id)
            .bind(&loaded.version)
            .fetch_optional(self.0.db.pool())
            .await
            .map_err(kampus_db::classify)?;
        let Some(row) = row else { return Ok(()) };
        let call = super::run::alone(None, None);
        let done = match row.get::<Option<String>, _>("follows") {
            Some(from) => plugin.upgraded(call, &from).await,
            None => plugin.installed(call).await,
        };
        if let Err(error) = self.judged(&loaded, done).await {
            tracing::warn!(plugin = component, %error, "a plugin could not prepare what it needs");
            sqlx::query(marked(false))
                .bind(&loaded.id)
                .bind(&loaded.version)
                .execute(self.0.db.pool())
                .await
                .map_err(kampus_db::classify)?;
        }
        Ok(())
    }
}
