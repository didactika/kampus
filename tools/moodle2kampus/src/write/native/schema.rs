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

//! The upgrade steps: the tables as they are now, and those a later version added.

use super::Crate;
use crate::model::{Column, ColumnDefault, ColumnKind, Table};
use crate::write::text::{constant, doc, list, quoted, whole};

/// Writes `src/db`.
pub(super) fn write(files: &mut Crate<'_>) {
    let model = files.model;
    let kept = if model.tables.is_empty() {
        "it keeps nothing of its own, so it has no steps"
    } else {
        "the upgrade steps of its schema. Its queries live with the service that runs them"
    };
    let kept_life = files.hooks.as_ref().map_or("", |_| "pub mod kept;\n");
    let rows = if super::rows::read(model).is_empty() {
        ""
    } else {
        "pub mod rows;\n"
    };
    files.rust(
        "src/db/mod.rs",
        &format!("The database of the plugin: {kept}"),
        &format!("{kept_life}{rows}pub mod steps;\n\npub use steps::STEPS;\n"),
    );
    if model.tables.is_empty() && model.steps.is_empty() {
        files.rust(
            "src/db/steps.rs",
            "The upgrade steps of the plugin: none",
            "use kampus_db::Step;\n\n/// The upgrade steps of this plugin.\npub const STEPS: &[Step] = &[];\n",
        );
        return;
    }
    let mut body = String::new();
    let mut steps = String::new();
    let mut made: Vec<String> = Vec::new();
    let mut references = false;
    if !model.tables.is_empty() {
        steps.push_str(&step(
            1,
            "what the plugin keeps",
            &changes(&model.tables, &mut made, &mut body),
        ));
        references |= model
            .tables
            .iter()
            .any(|t| t.columns.iter().any(|c| c.reference.is_some()));
    }
    for (position, later) in model.steps.iter().enumerate() {
        let mut inside = changes(&later.tables, &mut made, &mut body);
        for (table, column) in &later.columns {
            inside.push_str(&format!(
                "Change::AddColumn {{ table: {}, column: {} }},",
                quoted(table),
                self::column(column)
            ));
            if let Some(key) = foreign_key(column) {
                references = true;
                inside.push_str(&format!(
                    "Change::AddForeignKey {{ table: {}, foreign_key: {key} }},",
                    quoted(table)
                ));
            }
        }
        for (table, columns) in &later.indexes {
            inside.push_str(&format!(
                "Change::AddIndex {{ table: {}, index: Index {{ columns: &[{}], unique: false }} }},",
                quoted(table),
                list(columns)
            ));
        }
        references |= later
            .tables
            .iter()
            .any(|t| t.columns.iter().any(|c| c.reference.is_some()));
        steps.push_str(&step(position + 2, &later.name, &inside));
    }
    let used = used(&format!("{body}{steps}"));
    let helper = if references {
        "/// A foreign key to the `id` of a table; without a module, of this plugin.\nconst fn refers(columns: &'static \
         [&'static str], module: Option<&'static str>, table: &'static str, on_delete: OnDelete) -> ForeignKey {\n    \
         ForeignKey { columns, module, table, references: &[\"id\"], on_delete }\n}\n\n"
    } else {
        ""
    };
    files.rust(
        "src/db/steps.rs",
        "The upgrade steps of the plugin. A step that was published never changes: a change of the tables is a step after \
         the last",
        &format!(
            "use kampus_db::Step;\nuse kampus_db::schema::{{{}}};\n\n{helper}{body}/// The upgrade steps of this plugin.\npub \
             const STEPS: &[Step] = &[{steps}];\n",
            used.join(", ")
        ),
    );
}

/// What the steps use of the crate of the database.
fn used(steps: &str) -> Vec<&'static str> {
    let mut used = vec!["Change", "Column"];
    for (name, mark) in [
        ("ColumnDefault", "ColumnDefault::"),
        ("ForeignKey", "refers("),
        ("Index", "Index {"),
        ("OnDelete", "OnDelete::"),
        ("Table", "Table {"),
        ("Type", "Type::"),
    ] {
        if steps.contains(mark) {
            used.push(name);
        }
    }
    used
}

/// A step.
fn step(sequence: usize, name: &str, changes: &str) -> String {
    format!(
        "Step {{ sequence: {sequence}, name: {}, revert: &[], action: None, changes: &[{changes}] }},",
        quoted(name)
    )
}

/// The changes that make some tables, each a constant of its own; a table that refers to a later one gets that foreign
/// key after both, which brings its index.
fn changes(tables: &[Table], made: &mut Vec<String>, body: &mut String) -> String {
    let mut changes = String::new();
    let mut later = String::new();
    for table in tables {
        made.push(table.name.clone());
        let columns: String = table.columns.iter().map(|c| column(c) + ",").collect();
        let mut keys = String::new();
        let mut waits: Vec<&str> = Vec::new();
        for column in &table.columns {
            let Some(key) = foreign_key(column) else { continue };
            let ready = column
                .reference
                .as_ref()
                .is_some_and(|r| r.module.is_some() || made.contains(&r.table));
            if ready {
                keys.push_str(&key);
                keys.push(',');
            } else {
                waits.push(&column.name);
                later.push_str(&format!(
                    "Change::AddForeignKey {{ table: {}, foreign_key: {key} }},",
                    quoted(&table.name)
                ));
            }
        }
        let constant = constant(&table.name);
        let about = if table.comment.is_empty() {
            format!("The table {}", table.name)
        } else {
            table.comment.clone()
        };
        body.push_str(&doc(&about, 0));
        body.push_str(&format!(
            "const {constant}: Table = Table {{ name: {}, columns: &[{columns}], primary_key: &[\"id\"],",
            quoted(&table.name)
        ));
        if table.unique.is_empty() {
            body.push_str("without_natural_key: Some(\"the plugin it comes from gave it none\"),");
        } else {
            let unique: String = table.unique.iter().map(|u| format!("&[{}],", list(u))).collect();
            body.push_str(&format!("unique: &[{unique}],"));
        }
        if !keys.is_empty() {
            body.push_str(&format!("foreign_keys: &[{keys}],"));
        }
        let indexes: Vec<&Vec<String>> = table
            .indexes
            .iter()
            .filter(|i| !matches!(i.as_slice(), [only] if waits.contains(&only.as_str())))
            .collect();
        if !indexes.is_empty() {
            let indexes: String = indexes
                .iter()
                .map(|i| format!("Index {{ columns: &[{}], unique: false }},", list(*i)))
                .collect();
            body.push_str(&format!("indexes: &[{indexes}],"));
        }
        body.push_str("..Table::EMPTY };\n\n");
        changes.push_str(&format!("Change::CreateTable({constant}),"));
    }
    changes + &later
}

/// A column.
fn column(column: &Column) -> String {
    let ty = match &column.kind {
        ColumnKind::Uuid => "Uuid".to_owned(),
        ColumnKind::Varchar { max } => format!("Varchar({max})"),
        ColumnKind::Text { .. } => "Text".to_owned(),
        ColumnKind::Integer { big: true } => "BigInt".to_owned(),
        ColumnKind::Integer { big: false } => "Integer".to_owned(),
        ColumnKind::Decimal { precision, scale } => format!("Numeric({precision}, {scale})"),
        ColumnKind::Boolean => "Boolean".to_owned(),
        ColumnKind::Timestamp => "Timestamptz".to_owned(),
        ColumnKind::Bytes => "Bytes".to_owned(),
    };
    let mut text = format!("Column::new({}, Type::{ty})", quoted(&column.name));
    if column.nullable {
        text.push_str(".nullable()");
    }
    match &column.default {
        Some(ColumnDefault::Now) => text.push_str(".default(ColumnDefault::Now)"),
        Some(ColumnDefault::Bool(value)) => text.push_str(&format!(".default(ColumnDefault::Bool({value}))")),
        Some(ColumnDefault::Int(value)) => {
            text.push_str(&format!(".default(ColumnDefault::Int({}))", whole(value)));
        }
        Some(ColumnDefault::Text(value)) => {
            text.push_str(&format!(".default(ColumnDefault::Text({}))", quoted(value)));
        }
        None => {}
    }
    text
}

/// The foreign key of a column.
fn foreign_key(column: &Column) -> Option<String> {
    let reference = column.reference.as_ref()?;
    Some(format!(
        "refers(&[{}], {}, {}, OnDelete::{})",
        quoted(&column.name),
        reference
            .module
            .map_or_else(|| "None".to_owned(), |m| format!("Some({})", quoted(m))),
        quoted(&reference.table),
        if reference.cascade { "Cascade" } else { "SetNull" }
    ))
}
