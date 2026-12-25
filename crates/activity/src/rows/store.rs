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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The rows a plugin keeps, read, written and taken away in the transaction of whoever changes a course module.

use std::collections::HashMap;

use kampus_common::{Error, Result, Timestamp};
use kampus_db::Database;
use kampus_module::{ServiceContext, TakingPartAsk};
use serde_json::{Map, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use super::renew::Rows;
use super::{Holds, Instance, KeptRows, KeptTable, TookPart};

/// Wraps SQL built here as audited: only the quoted names of a declaration are in it, and every value is bound.
pub(super) fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}

/// Some names, quoted, with commas.
pub(super) fn quoted<'n>(names: impl IntoIterator<Item = &'n str>) -> String {
    let names: Vec<String> = names.into_iter().map(|n| format!("\"{n}\"")).collect();
    names.join(", ")
}

impl KeptRows {
    /// The quoted name of the schema of the plugin.
    pub(super) fn schema(&self, services: &ServiceContext) -> Result<String> {
        Ok(services.service::<Database>()?.prefix().schema(self.plugin))
    }

    /// A table by its name.
    pub(super) fn table(&self, name: &str) -> Option<&'static KeptTable> {
        self.tables.iter().find(|t| t.name == name)
    }

    /// The rows of a table that go with the course module `$1`, as a condition.
    fn tied(&self, schema: &str, table: &KeptTable) -> String {
        let parent = table.columns.iter().find_map(|c| match c.holds {
            Holds::Row(other) if c.name == table.by => self.table(other),
            _ => None,
        });
        match parent {
            Some(parent) if parent.name != table.name => format!(
                "\"{}\" in (select \"id\" from {schema}.\"{}\" where {})",
                table.by,
                parent.name,
                self.tied(schema, parent)
            ),
            _ => format!("\"{}\" = $1", table.by),
        }
    }

    /// Everybody with a row that says they took part in a course module, with when they last did.
    ///
    /// # Errors
    ///
    /// `internal` (`activity.table_unknown`) for a table the plugin does not keep, `unavailable` when the database fails.
    pub async fn took_part(
        &self,
        which: &TookPart,
        ask: TakingPartAsk<'_>,
    ) -> Result<Option<HashMap<Uuid, Timestamp>>> {
        let table = self
            .table(which.table)
            .ok_or_else(|| Error::internal("activity.table_unknown"))?;
        let schema = self.schema(ask.services)?;
        let only = which
            .only
            .map_or_else(String::new, |(column, _)| format!(" and \"{column}\" = $2"));
        let query = format!(
            "select \"{account}\", max(\"{at}\") from {schema}.\"{}\"
             where {} and \"{account}\" is not null and \"{at}\" is not null{only} group by \"{account}\"",
            table.name,
            self.tied(&schema, table),
            account = which.account,
            at = which.at,
        );
        let mut query = sqlx::query_as::<_, (Uuid, time::OffsetDateTime)>(sql(query)).bind(ask.module);
        if let Some((_, value)) = which.only {
            query = query.bind(value);
        }
        let found = query
            .fetch_all(ask.services.service::<Database>()?.pool())
            .await
            .map_err(kampus_db::classify)?;
        Ok(Some(
            found
                .into_iter()
                .map(|(account, at)| (account, Timestamp::from_offset_date_time(at)))
                .collect(),
        ))
    }

    /// The rows teachers prepared in a course module.
    pub(super) async fn prepared(&self, conn: &mut PgConnection, schema: &str, module: Uuid) -> Result<Rows> {
        let mut found = Rows::new();
        for table in self.tables.iter().filter(|t| !t.people) {
            let rows = self
                .read(&mut *conn, (schema, table), module, (Uuid::nil(), None))
                .await?;
            found.insert(table.name.to_owned(), rows);
        }
        Ok(found)
    }

    /// The rows of a table that go with a course module, after one of them, by their identifiers.
    pub(super) async fn read(
        &self,
        conn: &mut PgConnection,
        (schema, table): (&str, &KeptTable),
        module: Uuid,
        (after, most): (Uuid, Option<i64>),
    ) -> Result<Vec<Map<String, Value>>> {
        let exact: Vec<String> = table
            .columns
            .iter()
            .filter(|c| c.holds == Holds::Decimal)
            .map(|c| format!("'{0}', t.\"{0}\"::text", c.name))
            .collect();
        let exact = if exact.is_empty() {
            String::new()
        } else {
            format!(" || jsonb_build_object({})", exact.join(", "))
        };
        let rows: Vec<Value> = sqlx::query_scalar(sql(format!(
            "select to_jsonb(t){exact} from (select {} from {schema}.\"{}\" where {} and \"id\" > $2
             order by \"id\" limit $3) t order by t.\"id\"",
            quoted(std::iter::once("id").chain(table.columns.iter().map(|c| c.name))),
            table.name,
            self.tied(schema, table)
        )))
        .bind(module)
        .bind(after)
        .bind(most)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let rows = rows.into_iter().filter_map(|row| match row {
            Value::Object(columns) => Some(columns),
            _ => None,
        });
        Ok(rows.collect())
    }

    /// Takes away the rows that go with a course module: those of people alone, or every one.
    pub(super) async fn clear(
        &self,
        conn: &mut PgConnection,
        schema: &str,
        module: Uuid,
        all: bool,
    ) -> Result<()> {
        for table in self.tables.iter().rev().filter(|t| all || t.people) {
            sqlx::query(sql(format!(
                "delete from {schema}.\"{}\" where {}",
                table.name,
                self.tied(schema, table)
            )))
            .bind(module)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(())
    }

    /// Writes rows that have their place. What names a row of a later table is written when both are there.
    pub(super) async fn write(&self, conn: &mut PgConnection, schema: &str, mut rows: Rows) -> Result<()> {
        let mut later = Vec::new();
        for (position, table) in self.tables.iter().enumerate() {
            let Some(rows) = rows.get_mut(table.name).filter(|rows| !rows.is_empty()) else {
                continue;
            };
            for column in table.columns {
                let Holds::Row(other) = column.holds else {
                    continue;
                };
                if self.tables.iter().skip(position + 1).any(|t| t.name == other) {
                    let named: Vec<Value> = rows
                        .iter_mut()
                        .filter_map(|row| {
                            let named = row.insert(column.name.to_owned(), Value::Null)?;
                            let mut link = Map::new();
                            link.insert("id".to_owned(), row.get("id")?.clone());
                            link.insert(column.name.to_owned(), named);
                            Some(Value::Object(link))
                        })
                        .collect();
                    later.push((table, column.name, named));
                }
            }
            let there = |name: &str| rows.iter().all(|row| row.contains_key(name));
            let columns = quoted(
                std::iter::once("id").chain(table.columns.iter().map(|c| c.name).filter(|name| there(name))),
            );
            let rows: Vec<Value> = std::mem::take(rows).into_iter().map(Value::Object).collect();
            sqlx::query(sql(format!(
                "insert into {schema}.\"{0}\" ({columns}) select {columns} from \
                 json_populate_recordset(null::{schema}.\"{0}\", $1::text::json)",
                table.name
            )))
            .bind(Value::Array(rows).to_string())
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        for (table, column, named) in later {
            sqlx::query(sql(format!(
                "update {schema}.\"{0}\" t set \"{column}\" = v.\"{column}\" from \
                 json_populate_recordset(null::{schema}.\"{0}\", $1::text::json) v where t.\"id\" = v.\"id\"",
                table.name
            )))
            .bind(Value::Array(named).to_string())
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(())
    }

    /// The table with a row for each course module.
    pub(super) fn instance_table(&self) -> Option<(&Instance, &'static KeptTable)> {
        let instance = self.instance.as_ref()?;
        Some((instance, self.table(instance.table)?))
    }
}
