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

//! The hooks of a course module over the rows a plugin keeps, each in the transaction of the change.

use kampus_access::ScopeId;
use kampus_common::Result;
use kampus_db::Database;
use kampus_files::{FileId, Files};
use kampus_module::{
    ActivityFuture, ModuleChange, ModuleCopy, ModuleExport, ModuleImport, ModuleReset, ServiceContext,
};
use serde_json::{Map, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use super::renew::{Origin, Place, Rows, identifier, renew};
use super::{Follows, Holds, Instance, KeptRows, KeptTable};

/// Wraps SQL built here as audited: only the quoted names of a declaration are in it, and every value is bound.
fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}

/// Some names, quoted, with commas.
fn quoted<'n>(names: impl IntoIterator<Item = &'n str>) -> String {
    let names: Vec<String> = names.into_iter().map(|n| format!("\"{n}\"")).collect();
    names.join(", ")
}

impl KeptRows {
    /// The quoted name of the schema of the plugin.
    fn schema(&self, services: &ServiceContext) -> Result<String> {
        Ok(services.service::<Database>()?.prefix().schema(self.plugin))
    }

    /// A table by its name.
    fn table(&self, name: &str) -> Option<&'static KeptTable> {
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

    /// The rows that go with a course module, those of people only when asked.
    async fn read(&self, conn: &mut PgConnection, schema: &str, module: Uuid, people: bool) -> Result<Rows> {
        let mut found = Rows::new();
        for table in self.tables.iter().filter(|t| people || !t.people) {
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
                "select to_jsonb(t){exact} from (select {} from {schema}.\"{}\" where {}) t order by t.\"id\"",
                quoted(std::iter::once("id").chain(table.columns.iter().map(|c| c.name))),
                table.name,
                self.tied(schema, table)
            )))
            .bind(module)
            .fetch_all(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            let rows = rows.into_iter().filter_map(|row| match row {
                Value::Object(columns) => Some(columns),
                _ => None,
            });
            found.insert(table.name.to_owned(), rows.collect());
        }
        Ok(found)
    }

    /// Takes away the rows that go with a course module: those of people alone, or every one.
    async fn clear(&self, conn: &mut PgConnection, schema: &str, module: Uuid, all: bool) -> Result<()> {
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
    async fn write(&self, conn: &mut PgConnection, schema: &str, mut rows: Rows) -> Result<()> {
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

    /// Makes the row of a new course module.
    pub fn created<'c>(&'static self, change: ModuleChange<'c>) -> ActivityFuture<'c, ()> {
        Box::pin(async move {
            let Some((instance, table)) = self.instance_table() else {
                return Ok(());
            };
            let schema = self.schema(change.services)?;
            let mut row = instance.followed(&change);
            row.insert("id".to_owned(), Uuid::now_v7().to_string().into());
            row.insert(table.by.to_owned(), change.module.to_string().into());
            for column in table.columns {
                let value = match column.holds {
                    Holds::Course => Some(change.course),
                    Holds::Author => change.actor,
                    _ => None,
                };
                if let Some(value) = value {
                    row.insert(column.name.to_owned(), value.to_string().into());
                }
            }
            for (column, start) in instance.starts {
                row.entry(*column).or_insert_with(|| (*start).into());
            }
            row.retain(|_, value| !value.is_null());
            let columns = quoted(row.keys().map(String::as_str));
            sqlx::query(sql(format!(
                "insert into {schema}.\"{0}\" ({columns}) select {columns} from \
                 json_populate_record(null::{schema}.\"{0}\", $1::text::json)",
                table.name
            )))
            .bind(Value::Object(row).to_string())
            .execute(&mut *change.conn)
            .await
            .map_err(kampus_db::classify)?;
            Ok(())
        })
    }

    /// Follows the title and the settings of a course module in its row.
    pub fn updated<'c>(&'static self, mut change: ModuleChange<'c>) -> ActivityFuture<'c, ()> {
        Box::pin(async move {
            let schema = self.schema(change.services)?;
            self.follow(&mut change, &schema, true).await
        })
    }

    /// Writes in the row of a course module what it follows, and that it changed when it did.
    async fn follow(&self, change: &mut ModuleChange<'_>, schema: &str, changed: bool) -> Result<()> {
        let Some((instance, table)) = self.instance_table() else {
            return Ok(());
        };
        let row = instance.followed(change);
        let assigned: Vec<String> = instance
            .follows
            .iter()
            .filter_map(|(column, follows)| match follows {
                Follows::Change => changed.then(|| format!("\"{column}\" = now()")),
                _ => row
                    .contains_key(*column)
                    .then(|| format!("\"{column}\" = v.\"{column}\"")),
            })
            .collect();
        if assigned.is_empty() {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "update {schema}.\"{0}\" t set {1} from json_populate_record(null::{schema}.\"{0}\", $2::text::json) v \
             where t.\"{2}\" = $1",
            table.name,
            assigned.join(", "),
            table.by
        )))
        .bind(change.module)
        .bind(Value::Object(row).to_string())
        .execute(&mut *change.conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    }

    /// Copies what teachers prepared.
    pub fn copied<'c>(&'static self, copy: ModuleCopy<'c>) -> ActivityFuture<'c, ()> {
        Box::pin(async move {
            let ModuleCopy {
                source,
                source_course,
                copy,
            } = copy;
            let schema = self.schema(copy.services)?;
            let rows = self.read(&mut *copy.conn, &schema, source, false).await?;
            self.bring(copy, rows, Origin::Here(source, source_course)).await
        })
    }

    /// Takes away what people did.
    pub fn reset<'c>(&'static self, reset: ModuleReset<'c>) -> ActivityFuture<'c, ()> {
        Box::pin(async move {
            let schema = self.schema(reset.services)?;
            self.clear(reset.conn, &schema, reset.module, false).await
        })
    }

    /// Takes away every row, for tables a foreign key does not take away with the course module.
    pub fn deleted<'c>(&'static self, change: ModuleChange<'c>) -> ActivityFuture<'c, ()> {
        Box::pin(async move {
            let schema = self.schema(change.services)?;
            self.clear(change.conn, &schema, change.module, true).await
        })
    }

    /// Takes the rows out, those of people only when asked, with the files they name.
    pub fn export<'c>(&'static self, export: ModuleExport<'c>) -> ActivityFuture<'c, Value> {
        Box::pin(async move {
            let schema = self.schema(export.services)?;
            let rows = self
                .read(export.conn, &schema, export.module, export.people)
                .await?;
            for table in self.tables {
                for column in table.columns {
                    if !matches!(column.holds, Holds::File(_)) {
                        continue;
                    }
                    let named = rows.get(table.name).into_iter().flatten();
                    export
                        .files
                        .extend(named.filter_map(|row| row.get(column.name)?.as_str()?.parse::<Uuid>().ok()));
                }
            }
            Ok(rows
                .into_iter()
                .map(|(table, rows)| (table, rows.into_iter().map(Value::Object).collect::<Value>()))
                .collect())
        })
    }

    /// Brings rows that were taken out.
    pub fn import<'c>(&'static self, import: ModuleImport<'c>) -> ActivityFuture<'c, ()> {
        Box::pin(async move {
            let rows: Rows = import
                .data
                .as_object()
                .into_iter()
                .flatten()
                .map(|(table, rows)| {
                    let rows = rows.as_array().into_iter().flatten();
                    (
                        table.clone(),
                        rows.filter_map(Value::as_object).cloned().collect(),
                    )
                })
                .collect();
            self.bring(import.into, rows, Origin::Export(import.identities))
                .await
        })
    }

    /// Puts rows in a new course module, in the place of the row that was made with it.
    async fn bring(&self, mut into: ModuleChange<'_>, rows: Rows, from: Origin<'_>) -> Result<()> {
        let place = Place {
            module: into.module,
            course: into.course,
            actor: into.actor,
            from,
        };
        let mut rows = renew(self, rows, &place);
        self.own_files(&mut into, &mut rows, &place).await?;
        let schema = self.schema(into.services)?;
        let made = self.instance.map(|i| i.table);
        if made.is_some_and(|made| rows.get(made).is_some_and(|rows| !rows.is_empty())) {
            self.clear(&mut *into.conn, &schema, into.module, true).await?;
        }
        self.write(&mut *into.conn, &schema, rows).await?;
        self.follow(&mut into, &schema, false).await
    }

    /// Gives each row the files it names as files of its own: copied from those of another course module, or attached
    /// when they came with an export.
    async fn own_files(&self, into: &mut ModuleChange<'_>, rows: &mut Rows, place: &Place<'_>) -> Result<()> {
        for table in self.tables {
            for column in table.columns {
                let Holds::File(area) = column.holds else {
                    continue;
                };
                let files = into.services.service::<Files>()?;
                for row in rows.get_mut(table.name).into_iter().flatten() {
                    let Some(named) = identifier(row, column.name) else {
                        continue;
                    };
                    let named = FileId::from_uuid(named);
                    let own = match place.from {
                        Origin::Here(..) => {
                            let scope = ScopeId::from_uuid(into.scope);
                            files.copy_attached_in(&mut *into.conn, named, scope).await?
                        }
                        Origin::Export(_) => files.attach_in(&mut *into.conn, named, area, None).await?,
                    };
                    row.insert(column.name.to_owned(), own.id.to_string().into());
                }
            }
        }
        Ok(())
    }

    /// The table with a row for each course module.
    fn instance_table(&self) -> Option<(&Instance, &'static KeptTable)> {
        let instance = self.instance.as_ref()?;
        Some((instance, self.table(instance.table)?))
    }
}

impl Instance {
    /// What its row says of a course module now.
    fn followed(&self, change: &ModuleChange<'_>) -> Map<String, Value> {
        self.follows
            .iter()
            .filter_map(|(column, follows)| {
                let value = match follows {
                    Follows::Title(longest) => change.title.chars().take(*longest).collect::<String>().into(),
                    Follows::Setting(key) => change.settings.get(*key)?.clone(),
                    Follows::Instant(key) => match change.settings.get(*key)? {
                        Value::String(text) if text.is_empty() => Value::Null,
                        instant => instant.clone(),
                    },
                    Follows::Change => return None,
                };
                Some(((*column).to_owned(), value))
            })
            .collect()
    }
}
