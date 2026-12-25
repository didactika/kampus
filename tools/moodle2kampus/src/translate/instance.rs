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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The table of an activity with one row for each course module: in the plugin the course module names the row, and in
//! Kampus the row names its course module, and goes with it.

use super::{Context, schema};
use crate::model::{Column, ColumnKind, Emptied, Note, Origin, Reference, Step, Table};

/// The module and the table of course modules.
const MODULE: (&str, &str) = ("activities", "course_module");

/// The column that names the course module of a row.
const COLUMN: &str = "course_module_id";

/// Whether a column names a course module.
fn names_one(column: &Column) -> bool {
    column
        .reference
        .as_ref()
        .is_some_and(|r| r.module == Some(MODULE.0) && r.table == MODULE.1)
}

/// Ties the tables of an activity to its course modules.
pub(super) fn tie(context: &mut Context<'_>, tables: &mut [Table], steps: &mut [Step]) {
    let plugin = &context.analysis.plugin;
    if plugin.kind.target.kind != "activity" {
        return;
    }
    let added = steps.iter_mut().flat_map(|step| {
        let made = step.tables.iter_mut().flat_map(|t| &mut t.columns);
        made.chain(step.columns.iter_mut().map(|(_, column)| column))
    });
    for column in tables.iter_mut().flat_map(|t| &mut t.columns).chain(added) {
        if names_one(column)
            && let Some(reference) = &mut column.reference
        {
            reference.cascade = true;
        }
    }
    let Some(table) = tables.iter_mut().find(|t| t.source == plugin.name) else {
        return;
    };
    if table.columns.iter().any(names_one) {
        return;
    }
    let place = table
        .columns
        .iter()
        .position(|c| c.name == "id")
        .map_or(0, |id| id + 1);
    table.columns.insert(
        place,
        Column {
            source: String::new(),
            name: COLUMN.to_owned(),
            comment: String::new(),
            kind: ColumnKind::Uuid,
            nullable: false,
            default: None,
            reference: Some(Reference {
                module: Some(MODULE.0),
                table: MODULE.1.to_owned(),
                cascade: true,
            }),
            origin: Origin::Row,
            emptied: Emptied::Null,
        },
    );
    table.unique.insert(0, vec![COLUMN.to_owned()]);
    context.notes.push(Note::check(
        schema::FILE,
        0,
        format!(
            "Each row of {} names its course module now, and goes with it: before, the course module named the row. Whoever \
             brings data gives each row the course module whose instance it was.",
            table.source
        ),
    ));
}
