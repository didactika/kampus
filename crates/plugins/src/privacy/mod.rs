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

//! The personal data of plugins. A plugin does nothing about it: each column that holds an account is declared as such
//! in its manifest, and the campus exports what is there and erases it, also while the plugin is disabled.

use kampus_common::{Error, Result};
use kampus_module::{PrivacyFuture, PrivacyRun};
use kampus_plugin_host::Manifest;
use serde_json::{Map, Value, json};

use crate::service::load::document;
use crate::{Plugins, sql};

/// Exports what a plugin keeps about the account of a request.
pub(crate) fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Plugins>()?
            .personal_data(component_of(run.category)?, run.account)
            .await
    })
}

/// Erases what a plugin keeps about the account of a request.
pub(crate) fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Plugins>()?
            .erase_personal_data(component_of(run.category)?, run.account)
            .await
    })
}

/// The plugin of a category, `<component>.data`.
fn component_of(category: &str) -> Result<&str> {
    category
        .split_once('.')
        .map(|(component, _)| component)
        .ok_or_else(|| Error::internal("plugins.category_unknown"))
}

/// A column that holds an account.
struct Personal {
    /// Its table, quoted and with its schema.
    table: String,
    /// The name of the table.
    name: String,
    /// The column, quoted.
    column: String,
    /// Whether a row may be without it.
    optional: bool,
}

impl Plugins {
    /// The columns of an installed plugin that hold an account.
    async fn personal(&self, component: &str) -> Result<Vec<Personal>> {
        let row = sqlx::query(sql(format!(
            "select v.manifest from {} p join {} v on v.plugin_id = p.id and v.state = 'current' where p.component = $1",
            self.table("plugin"),
            self.table("version")
        )))
        .bind(component)
        .fetch_optional(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let Some(row) = row else {
            return Ok(Vec::new());
        };
        let manifest: Manifest = document(&row, "manifest")?;
        let schema = manifest.schema();
        Ok(schema
            .personal()
            .into_iter()
            .map(|(table, column)| Personal {
                table: format!("{}.\"{}\"", self.schema_of(component), table.name),
                name: table.name.clone(),
                column: format!("\"{}\"", column.name),
                optional: column.optional,
            })
            .collect())
    }

    /// Everything a plugin keeps about an account, by table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn personal_data(&self, component: &str, account: uuid::Uuid) -> Result<Value> {
        let mut data: Map<String, Value> = Map::new();
        for personal in self.personal(component).await? {
            let rows: Value = sqlx::query_scalar(sql(format!(
                "select coalesce(jsonb_agg(to_jsonb(t)), '[]'::jsonb) from {} t where t.{} = $1",
                personal.table, personal.column
            )))
            .bind(account)
            .fetch_one(self.0.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            let kept = data.entry(personal.name).or_insert_with(|| json!([]));
            if let (Value::Array(kept), Value::Array(rows)) = (kept, rows) {
                for row in rows {
                    if !kept.contains(&row) {
                        kept.push(row);
                    }
                }
            }
        }
        Ok(Value::Object(data))
    }

    /// Deletes the rows of a plugin that are of an account, and takes the account out of those that may be without it;
    /// returns how many of each.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, component: &str, account: uuid::Uuid) -> Result<Value> {
        let columns = self.personal(component).await?;
        let (mut deleted, mut cleared) = (Map::new(), Map::new());
        let mut tx = self.0.db.begin().await?;
        for personal in columns {
            let Personal {
                table,
                name,
                column,
                optional,
            } = personal;
            let statement = if optional {
                format!("update {table} set {column} = null where {column} = $1")
            } else {
                format!("delete from {table} where {column} = $1")
            };
            let rows = sqlx::query(sql(statement))
                .bind(account)
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?
                .rows_affected();
            let report = if optional { &mut cleared } else { &mut deleted };
            let before = report.get(&name).and_then(Value::as_u64).unwrap_or(0);
            report.insert(name, json!(before + rows));
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(json!({ "deleted": deleted, "cleared": cleared }))
    }
}
