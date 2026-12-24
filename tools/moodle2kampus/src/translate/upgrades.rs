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

//! From the steps of `db/upgrade.php` to upgrade steps. A plugin that is new in a campus has no old tables, so its first
//! step makes the tables as they are now; the changes are told, and become steps of their own from a version on when
//! somebody already converted that version.

use std::collections::BTreeMap;

use super::schema::{Field, Key, Source, Translator};
use crate::model::{Note, Step};
use crate::php::{Argument, Block, Expr, ExprKind, Function, Resolver, StmtKind, Value, expressions};

/// The file of the changes.
pub(super) const FILE: &str = "db/upgrade.php";

/// A change of a table.
#[derive(Debug, Clone)]
pub(super) enum Change {
    /// A new table.
    Table(String),
    /// A new field.
    Field(String, String),
    /// A new key or index.
    Key(String, Vec<String>),
    /// Any other change of the tables, as it is written.
    Other(String),
    /// A change of the rows, as it is written.
    Data(String),
}

/// What one version changed.
#[derive(Debug, Clone)]
pub(super) struct Version {
    /// The version.
    pub(super) number: i64,
    /// Its line.
    pub(super) line: usize,
    /// Its changes, each with its line.
    pub(super) changes: Vec<(usize, Change)>,
}

/// Reads the versions of the function of the changes.
pub(super) fn read(function: &Function) -> Vec<Version> {
    let mut versions = Vec::new();
    let Some(body) = &function.body else {
        return versions;
    };
    let mut objects = Objects::default();
    for statement in body {
        if let StmtKind::If(choice) = &statement.kind {
            for (condition, block) in &choice.branches {
                let Some(number) = compared(condition) else {
                    continue;
                };
                let mut version = Version {
                    number,
                    line: statement.span.line,
                    changes: Vec::new(),
                };
                objects.follow(block, &mut version.changes);
                versions.push(version);
            }
        } else {
            objects.follow(&vec![statement.clone()], &mut Vec::new());
        }
    }
    versions
}

/// The version a condition compares the old one with.
fn compared(condition: &Expr) -> Option<i64> {
    match &condition.kind {
        ExprKind::Binary(operator, left, right) if operator == "<" || operator == "<=" => {
            match (&left.kind, &right.kind) {
                (ExprKind::Var(_), ExprKind::Int(number)) => Some(*number),
                (ExprKind::Var(_), ExprKind::Float(number)) => number.split('.').next()?.parse().ok(),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The objects of tables, fields, keys and indexes the code names.
#[derive(Default)]
struct Objects {
    /// The table each variable names.
    tables: BTreeMap<String, String>,
    /// The field, or the fields of a key or an index, each variable names.
    parts: BTreeMap<String, Vec<String>>,
}

impl Objects {
    /// Reads the changes of a block.
    fn follow(&mut self, block: &Block, changes: &mut Vec<(usize, Change)>) {
        let mut found: Vec<&Expr> = Vec::new();
        expressions(block, &mut |e| found.push(e));
        for expression in found {
            match &expression.kind {
                ExprKind::Assign(target, None, value) => {
                    if let (ExprKind::Var(variable), ExprKind::New(class, arguments)) =
                        (&target.kind, &value.kind)
                    {
                        self.made(variable, class, arguments);
                    }
                }
                ExprKind::MethodCall(object, method, arguments) => {
                    if let Some(change) = self.called(object, method, arguments, expression) {
                        changes.push((expression.span.line, change));
                    }
                }
                _ => {}
            }
        }
    }

    /// Keeps an object that was made.
    fn made(&mut self, variable: &str, class: &str, arguments: &[Argument]) {
        let texts: Vec<Value> = arguments
            .iter()
            .map(|a| Resolver::default().value(&a.value))
            .collect();
        let first = texts
            .first()
            .and_then(Value::text)
            .unwrap_or("")
            .to_ascii_lowercase();
        match class.rsplit('\\').next().unwrap_or(class) {
            "xmldb_table" => {
                self.tables.insert(variable.to_owned(), first);
            }
            "xmldb_field" => {
                self.parts.insert(variable.to_owned(), vec![first]);
            }
            "xmldb_key" | "xmldb_index" => {
                let fields = texts
                    .get(2)
                    .map_or_default(|v| v.items().iter().map(|(_, f)| f.show()).collect());
                self.parts.insert(variable.to_owned(), fields);
            }
            _ => {}
        }
    }

    /// The change a call makes.
    fn called(&self, object: &Expr, method: &str, arguments: &[Argument], call: &Expr) -> Option<Change> {
        let ExprKind::Var(variable) = &object.kind else {
            return None;
        };
        let named = |at: usize| match arguments.get(at).map(|a| &a.value.kind) {
            Some(ExprKind::Var(name)) => Some(name.as_str()),
            _ => None,
        };
        if variable == "DB" {
            let changes = ["insert", "update", "delete", "set_field", "execute"];
            return changes
                .iter()
                .any(|start| method.starts_with(start))
                .then(|| Change::Data(crate::php::unparse(call)));
        }
        let table = named(0).and_then(|v| self.tables.get(v));
        let part = named(1).and_then(|v| self.parts.get(v));
        match (method, table, part) {
            ("create_table", Some(table), _) => Some(Change::Table(table.clone())),
            ("add_field", Some(table), Some(part)) => {
                Some(Change::Field(table.clone(), part.first()?.clone()))
            }
            ("add_key" | "add_index", Some(table), Some(fields)) => {
                Some(Change::Key(table.clone(), fields.clone()))
            }
            (
                "create_table"
                | "add_field"
                | "add_key"
                | "add_index"
                | "drop_table"
                | "drop_field"
                | "drop_key"
                | "drop_index"
                | "rename_table"
                | "rename_field"
                | "change_field_type"
                | "change_field_precision"
                | "change_field_notnull"
                | "change_field_default"
                | "install_one_table_from_xmldb_file",
                ..,
            ) => Some(Change::Other(crate::php::unparse(call))),
            _ => None,
        }
    }
}

/// Tells what each version changed, and finds the steps after a version.
pub(super) fn steps(
    versions: &[Version],
    from: Option<i64>,
    translator: &mut Translator<'_>,
) -> (Vec<Source>, Vec<Step>) {
    let mut before: Vec<Source> = translator.sources.to_vec();
    let mut steps = Vec::new();
    for version in versions {
        let later = from.is_some_and(|from| version.number > from);
        if later {
            let step = step(version, translator);
            for table in &step.tables {
                before.retain(|t| t.name != table.source);
            }
            for (table, column) in &step.columns {
                if let Some(source) = source_of(&mut before, translator, table) {
                    source.fields.retain(|f| f.name != column.source);
                    source.keys.retain(|k| !k.fields.contains(&column.source));
                }
            }
            for (_, change) in &version.changes {
                if let Change::Key(table, fields) = change
                    && let Some(source) = before.iter_mut().find(|t| t.name == *table)
                {
                    source.keys.retain(|k: &Key| k.fields != *fields);
                }
            }
            if !(step.tables.is_empty() && step.columns.is_empty() && step.indexes.is_empty()) {
                steps.push(step);
            }
        }
        for (line, change) in &version.changes {
            match change {
                Change::Data(what) => translator.notes.push(Note::to_do(
                    FILE,
                    *line,
                    format!(
                        "Version {} changes rows: {what}. A new campus has none; whoever brings data from a version before it \
                         does the same with it.",
                        version.number
                    ),
                )),
                Change::Other(what) if later => translator.notes.push(Note::to_do(
                    FILE,
                    *line,
                    format!("Version {} makes a change with no step of its own: {what}.", version.number),
                )),
                _ => {}
            }
        }
    }
    let quiet: Vec<String> = versions
        .iter()
        .filter(|v| from.is_none_or(|from| v.number <= from))
        .map(|v| v.number.to_string())
        .collect();
    if let (Some(first), false) = (versions.first(), quiet.is_empty()) {
        translator.notes.push(Note::check(
            FILE,
            first.line,
            format!(
                "The first upgrade step has the tables as they are now, with what these versions changed: {}.",
                quiet.join(", ")
            ),
        ));
    }
    (before, steps)
}

/// The table of the plugin that has a name now.
fn source_of<'b>(
    before: &'b mut [Source],
    translator: &Translator<'_>,
    name: &str,
) -> Option<&'b mut Source> {
    before.iter_mut().find(|t| translator.table_name(&t.name) == name)
}

/// The step of a version.
fn step(version: &Version, translator: &mut Translator<'_>) -> Step {
    let mut step = Step {
        version: version.number,
        name: format!("version {}", version.number),
        tables: Vec::new(),
        columns: Vec::new(),
        indexes: Vec::new(),
    };
    for (line, change) in &version.changes {
        let (Change::Table(table) | Change::Field(table, _) | Change::Key(table, _)) = change else {
            continue;
        };
        let Some(source) = translator.sources.iter().find(|s| s.name == *table) else {
            translator.notes.push(Note::check(
                FILE,
                *line,
                format!("{table} is not among the tables of now, so its change is left out."),
            ));
            continue;
        };
        let name = translator.table_name(table);
        match change {
            Change::Table(_) => {
                let table = translator.table(source);
                step.tables.push(table);
            }
            Change::Field(_, field) => {
                let found: Option<&Field> = source.fields.iter().find(|f| f.name == *field);
                if let Some(field) = found {
                    let mut column = translator.column(source, field);
                    if column.default.is_none() {
                        column.nullable = true;
                    }
                    step.columns.push((name, column));
                }
            }
            Change::Key(_, fields) => {
                let whole = translator.table(source);
                let columns: Option<Vec<String>> = fields
                    .iter()
                    .map(|f| whole.column_from(f).map(|c| c.name.clone()))
                    .collect();
                if let Some(columns) = columns {
                    step.indexes.push((name, columns));
                }
            }
            Change::Other(_) | Change::Data(_) => {}
        }
    }
    step
}
