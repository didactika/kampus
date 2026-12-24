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

//! The tables of a plugin: a schema of its own, made by the steps of its manifest in the transaction that installs or
//! upgrades it, so they are all there or none is.

use kampus_common::{Error, Result};
use kampus_plugin_host::Manifest;
use kampus_plugin_host::schema::{Migration, steps};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;

use crate::{Plugins, sql};

/// How long a step waits for a table that is in use, before it is given up.
const WAIT: &str = "5s";

/// How long the steps of a plugin may take.
const TIME: &str = "60s";

/// The checksum of each step, which tells a published one that changed.
pub(super) fn checksums(migrations: &[Migration]) -> Vec<Vec<u8>> {
    migrations
        .iter()
        .map(|m| Sha256::digest(serde_json::to_vec(m).unwrap_or_default()).to_vec())
        .collect()
}

impl Plugins {
    /// The quoted name of the schema of a plugin.
    pub(crate) fn schema_of(&self, component: &str) -> String {
        self.0.db.prefix().schema(component)
    }

    /// Applies the steps of a plugin that were not, and answers how many.
    pub(super) async fn migrate_in(&self, conn: &mut PgConnection, manifest: &Manifest) -> Result<usize> {
        if manifest.migrations.is_empty() {
            return Ok(0);
        }
        let (id, component) = (&manifest.plugin.id, manifest.component());
        let applied: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where plugin_id = $1",
            self.table("migration")
        )))
        .bind(id)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let applied = usize::try_from(applied).unwrap_or(0);
        sqlx::raw_sql(sql(format!(
            "set local lock_timeout = '{WAIT}'; set local statement_timeout = '{TIME}'"
        )))
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if applied == 0 {
            sqlx::query(sql(format!("create schema {}", self.schema_of(&component))))
                .execute(&mut *conn)
                .await
                .map_err(|error| failed("", &error))?;
        }
        let checksums = checksums(&manifest.migrations);
        let steps = steps(&manifest.migrations);
        for (step, checksum) in steps.iter().zip(checksums).skip(applied) {
            sqlx::raw_sql(sql(step.render(&component, self.0.db.prefix())))
                .execute(&mut *conn)
                .await
                .map_err(|error| failed(step.name, &error))?;
            sqlx::query(sql(format!(
                "insert into {} (plugin_id, sequence, name, checksum) values ($1, $2, $3, $4)",
                self.table("migration")
            )))
            .bind(id)
            .bind(i32::try_from(step.sequence).unwrap_or(i32::MAX))
            .bind(step.name)
            .bind(checksum)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(steps.len().saturating_sub(applied))
    }
}

/// The error of a step that could not be applied; everything is as it was.
fn failed(step: &str, error: &sqlx::Error) -> Error {
    Error::conflict("plugins.migration_failed")
        .with_param("step", step.to_owned())
        .with_param(
            "detail",
            error
                .as_database_error()
                .map_or_else(|| "the database".to_owned(), |e| e.message().to_owned()),
        )
}
