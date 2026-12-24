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
// @package   kampus-settings
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! Taking the settings of a scope to another: what a course, a section or an activity sets of its own goes with its
//! copy. The module that copies has checked who does it, and its own event tells of it.

use std::collections::BTreeMap;

use kampus_access::ScopeId;
use kampus_common::Result;
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::{Settings, sql};

impl Settings {
    /// What a scope sets of its own, by key.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn set_in(&self, conn: &mut PgConnection, scope: ScopeId) -> Result<BTreeMap<String, Value>> {
        let rows: Vec<(String, Value)> = sqlx::query_as(sql(format!(
            "select definition_key, value from {} where scope_id = $1",
            self.table("value")
        )))
        .bind(scope.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.into_iter().collect())
    }

    /// Sets in a scope that was just made what another had set. A setting this build does not declare, or whose value
    /// it no longer takes, is left out, and one locked above keeps the value of above.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn carry_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        values: &BTreeMap<String, Value>,
    ) -> Result<()> {
        if values.is_empty() {
            return Ok(());
        }
        let keys: Vec<&str> = values.keys().map(String::as_str).collect();
        let kinds: Vec<(String, Value)> = sqlx::query_as(sql(format!(
            "select key, kind from {} where key = any($1) and retired_at is null",
            self.table("definition")
        )))
        .bind(&keys)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let rows: Vec<Value> = kinds
            .iter()
            .filter_map(|(key, kind)| {
                let value = values.get(key)?;
                kampus_module::ValueKind::stored_accepts(kind, value)
                    .then(|| json!({ "id": uuid::Uuid::now_v7(), "key": key, "value": value }))
            })
            .collect();
        sqlx::query(sql(format!(
            "insert into {} (id, definition_key, scope_id, value, locked)
             select r.id, r.key, $1, r.value, false from jsonb_to_recordset($2) as r(id uuid, key text, value jsonb)
             on conflict (definition_key, scope_id) do nothing",
            self.table("value")
        )))
        .bind(scope.as_uuid())
        .bind(json!(rows))
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
