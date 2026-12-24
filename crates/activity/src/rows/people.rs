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

//! What people did, out of the tables of a plugin and into them a part at a time: a part has the rows of one table, by
//! their identifiers, and each part notes what its rows are in the new place for those that name them.

use kampus_module::{ActivityFuture, ModuleImport, PeopleExport, PeoplePart};
use serde_json::{Value, json};
use uuid::Uuid;

use super::hooks::{given, rows_of};
use super::renew::{Origin, Place, Rows, identifier};
use super::{KeptRows, KeptTable};

/// How many rows go in a part.
const PART: usize = 2_000;

/// Where a part starts: a table and the last of its rows that was taken out.
fn place(after: Option<&Value>) -> Option<(&str, Uuid)> {
    let after = after?;
    let row = after["after"].as_str().and_then(|id| id.parse().ok());
    Some((after["table"].as_str()?, row.unwrap_or(Uuid::nil())))
}

impl KeptRows {
    /// The tables of people.
    fn of_people(&self) -> impl Iterator<Item = &'static KeptTable> + use<> {
        self.tables.iter().filter(|table| table.people)
    }

    /// Takes a part of what people did out, with the files it names.
    pub fn export_people<'c>(&'static self, export: PeopleExport<'c>) -> ActivityFuture<'c, PeoplePart> {
        Box::pin(async move {
            let schema = self.schema(export.services)?;
            let start = place(export.after);
            let mut tables = self
                .of_people()
                .skip_while(|table| start.is_some_and(|(name, _)| name != table.name));
            let Some(table) = tables.next() else {
                return Ok(PeoplePart {
                    data: json!({}),
                    next: None,
                });
            };
            let after = start.map_or(Uuid::nil(), |(_, row)| row);
            let most = i64::try_from(PART).ok();
            let rows = self
                .read(export.conn, (&schema, table), export.module, (after, most))
                .await?;
            let last = rows.last().filter(|_| rows.len() == PART);
            let next = match last.and_then(|row| identifier(row, "id")) {
                Some(last) => Some(json!({ "table": table.name, "after": last })),
                None => tables.next().map(|table| json!({ "table": table.name })),
            };
            let rows = Rows::from([(table.name.to_owned(), rows)]);
            export.files.extend(self.files_of(&rows));
            Ok(PeoplePart {
                data: given(rows),
                next,
            })
        })
    }

    /// Brings a part of what people did in.
    pub fn import_people<'c>(&'static self, import: ModuleImport<'c>) -> ActivityFuture<'c, ()> {
        Box::pin(async move {
            let mut into = import.into;
            let mut rows = rows_of(import.data);
            rows.retain(|name, _| self.of_people().any(|table| table.name == name));
            let mut place = Place {
                module: into.module,
                course: into.course,
                actor: into.actor,
                from: Origin::Export(import.identities),
            };
            let rows = self.placed(&mut into, rows, &mut place).await?;
            let schema = self.schema(into.services)?;
            self.write(into.conn, &schema, rows).await
        })
    }
}
