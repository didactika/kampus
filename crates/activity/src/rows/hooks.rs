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

use std::collections::BTreeMap;

use kampus_access::ScopeId;
use kampus_activities::{Activities, ModuleId, PlacedText};
use kampus_common::Result;
use kampus_files::{FileId, Files};
use kampus_module::{ActivityFuture, ModuleChange, ModuleCopy, ModuleExport, ModuleImport, ModuleReset};
use serde_json::{Map, Value};
use uuid::Uuid;

use super::renew::{Origin, Place, Rows, identifier, renew};
use super::store::{quoted, sql};
use super::{Follows, Holds, Instance, KeptColumn, KeptRows, KeptTable};

/// The rows of an export, as its module gave them.
pub(super) fn rows_of(data: &Value) -> Rows {
    data.as_object()
        .into_iter()
        .flatten()
        .map(|(table, rows)| {
            let rows = rows.as_array().into_iter().flatten();
            (
                table.clone(),
                rows.filter_map(Value::as_object).cloned().collect(),
            )
        })
        .collect()
}

/// Rows as an export gives them.
pub(super) fn given(rows: Rows) -> Value {
    rows.into_iter()
        .map(|(table, rows)| (table, rows.into_iter().map(Value::Object).collect::<Value>()))
        .collect()
}

/// The columns of the tables of a plugin that hold something, each with its table.
fn columns(kept: &KeptRows) -> impl Iterator<Item = (&'static KeptTable, &'static KeptColumn)> {
    kept.tables
        .iter()
        .flat_map(|table| table.columns.iter().map(move |column| (table, column)))
}

impl KeptRows {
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
            let rows = self.prepared(&mut *copy.conn, &schema, source).await?;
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

    /// Takes out what teachers prepared, with the files it names.
    pub fn export<'c>(&'static self, export: ModuleExport<'c>) -> ActivityFuture<'c, Value> {
        Box::pin(async move {
            let schema = self.schema(export.services)?;
            let rows = self.prepared(export.conn, &schema, export.module).await?;
            export.files.extend(self.files_of(&rows));
            Ok(given(rows))
        })
    }

    /// The files some rows name.
    pub(super) fn files_of(&self, rows: &Rows) -> Vec<Uuid> {
        columns(self)
            .filter(|(_, column)| matches!(column.holds, Holds::File(_)))
            .filter_map(|(table, column)| Some((column, rows.get(table.name)?)))
            .flat_map(|(column, rows)| rows.iter().filter_map(|row| identifier(row, column.name)))
            .collect()
    }

    /// Brings in what teachers prepared.
    pub fn import<'c>(&'static self, import: ModuleImport<'c>) -> ActivityFuture<'c, ()> {
        Box::pin(async move {
            let mut rows = rows_of(import.data);
            rows.retain(|name, _| self.table(name).is_some_and(|table| !table.people));
            self.bring(import.into, rows, Origin::Export(import.identities))
                .await
        })
    }

    /// Puts rows in a new course module, in the place of the row that was made with it.
    async fn bring(&self, mut into: ModuleChange<'_>, rows: Rows, from: Origin<'_>) -> Result<()> {
        let mut place = Place {
            module: into.module,
            course: into.course,
            actor: into.actor,
            from,
        };
        let rows = self.placed(&mut into, rows, &mut place).await?;
        let schema = self.schema(into.services)?;
        let made = self.instance.map(|i| i.table);
        if made.is_some_and(|made| rows.get(made).is_some_and(|rows| !rows.is_empty())) {
            self.clear(&mut *into.conn, &schema, into.module, true).await?;
        }
        self.write(&mut *into.conn, &schema, rows).await?;
        self.follow(&mut into, &schema, false).await
    }

    /// Rows as they are in their new place, with the files and the texts of each.
    pub(super) async fn placed(
        &self,
        into: &mut ModuleChange<'_>,
        rows: Rows,
        place: &mut Place<'_>,
    ) -> Result<Rows> {
        let mut rows = renew(self, rows, place);
        self.own_files(into, &mut rows, place).await?;
        self.own_texts(into, &mut rows, place).await?;
        Ok(rows)
    }

    /// Gives each row the files it names as files of its own: copied from those of another course module, or attached
    /// when they came with an export. A course module that names many has them in the same number of queries.
    pub(super) async fn own_files(
        &self,
        into: &mut ModuleChange<'_>,
        rows: &mut Rows,
        place: &Place<'_>,
    ) -> Result<()> {
        for (table, column) in columns(self) {
            let (Holds::File(area), Some(rows)) = (column.holds, rows.get_mut(table.name)) else {
                continue;
            };
            let named: Vec<FileId> = rows
                .iter()
                .filter_map(|row| identifier(row, column.name))
                .map(FileId::from_uuid)
                .collect();
            if named.is_empty() {
                continue;
            }
            let files = into.services.service::<Files>()?;
            let own = match place.from {
                Origin::Here(..) => {
                    let scope = ScopeId::from_uuid(into.scope);
                    files
                        .copy_attached_among_in(&mut *into.conn, &named, scope)
                        .await?
                }
                Origin::Export(_) => files.attach_among_in(&mut *into.conn, &named, area, None).await?,
            };
            let own: BTreeMap<Uuid, Uuid> = own
                .into_iter()
                .map(|(named, own)| (named.as_uuid(), own.id.as_uuid()))
                .collect();
            for row in rows {
                if let Some(own) = identifier(row, column.name).and_then(|named| own.get(&named)) {
                    row.insert(column.name.to_owned(), own.to_string().into());
                }
            }
        }
        Ok(())
    }

    /// Keeps the texts of each row in a place of its own in the new course module, with their files.
    pub(super) async fn own_texts(
        &self,
        into: &mut ModuleChange<'_>,
        rows: &mut Rows,
        place: &Place<'_>,
    ) -> Result<()> {
        for (table, column) in columns(self) {
            let (Holds::Content(name), Some(rows)) = (column.holds, rows.get_mut(table.name)) else {
                continue;
            };
            let mut texts: Vec<PlacedText<'_>> = rows
                .iter_mut()
                .filter_map(|row| {
                    let id = identifier(row, "id")?;
                    match row.get_mut(column.name)? {
                        Value::String(html) => Some(PlacedText {
                            place: format!("{name}:{id}"),
                            html,
                        }),
                        _ => None,
                    }
                })
                .collect();
            if texts.is_empty() {
                continue;
            }
            let activities = into.services.service::<Activities>()?;
            let to = ModuleId::from_uuid(into.module);
            match &place.from {
                Origin::Here(..) => {
                    activities
                        .copy_contents_in(&mut *into.conn, to, &mut texts)
                        .await?;
                }
                Origin::Export(identities) => {
                    activities
                        .import_contents_in(&mut *into.conn, to, &mut texts, identities)
                        .await?;
                }
            }
        }
        Ok(())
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
