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

//! From the XML of the tables to the tables of Kampus: identifiers instead of numbers, instants instead of seconds, real
//! foreign keys, a natural key where there was a unique one, and one format for rich text.

use std::collections::BTreeSet;

use roxmltree::{Document, Node};

use super::flags::Flags;
use crate::failure::{Failure, Result};
use crate::model::{Column, ColumnDefault, ColumnKind, Emptied, Note, Origin, Reference, Table, name};

/// The file of the tables.
pub(super) const FILE: &str = "db/install.xml";

/// The tables of the platform a plugin refers to, with their module and table in Kampus.
const CORE: &[(&str, &str, &str)] = &[
    ("user", "identity", "account"),
    ("course", "courses", "course"),
    ("course_sections", "courses", "section"),
    ("course_categories", "courses", "category"),
    ("course_modules", "activities", "course_module"),
    ("groups", "courses", "group"),
    ("groupings", "courses", "group_set"),
    ("cohort", "users", "system_group"),
    ("context", "access", "scope"),
    ("role", "access", "role"),
    ("files", "files", "file"),
    ("enrol", "enrol", "instance"),
    ("user_enrolments", "enrol", "enrolment"),
    ("grade_items", "records", "record"),
    ("grade_categories", "records", "category"),
    ("scale", "records", "scale"),
];

/// The table a column refers to when its name says it and no key does.
const BY_NAME: &[(&str, &str)] = &[
    ("userid", "user"),
    ("usermodified", "user"),
    ("modifierid", "user"),
    ("createdby", "user"),
    ("usercreated", "user"),
    ("creatorid", "user"),
    ("relateduserid", "user"),
    ("courseid", "course"),
    ("course", "course"),
    ("cmid", "course_modules"),
    ("coursemodule", "course_modules"),
    ("coursemoduleid", "course_modules"),
    ("contextid", "context"),
    ("groupid", "groups"),
    ("groupingid", "groupings"),
    ("cohortid", "cohort"),
    ("roleid", "role"),
    ("sectionid", "course_sections"),
    ("categoryid", "course_categories"),
];

/// A field as the XML writes it.
#[derive(Debug, Clone)]
pub(super) struct Field {
    /// Its name.
    pub(super) name: String,
    /// Its type: `int`, `char`, `text`, `number`, `float` or `binary`.
    pub(super) kind: String,
    /// Its length, with its decimals.
    pub(super) length: Option<(u32, u32)>,
    /// Whether a row always has it.
    pub(super) required: bool,
    /// Its default.
    pub(super) default: Option<String>,
    /// What it is.
    pub(super) comment: String,
    /// Its line.
    pub(super) line: usize,
}

/// A key or an index.
#[derive(Debug, Clone)]
pub(super) struct Key {
    /// `primary`, `unique`, `foreign`, `foreign-unique` or `index`.
    pub(super) kind: String,
    /// Its fields.
    pub(super) fields: Vec<String>,
    /// The table and the fields it refers to.
    pub(super) target: Option<(String, Vec<String>)>,
}

/// A table as the XML writes it.
#[derive(Debug, Clone)]
pub(super) struct Source {
    /// Its name.
    pub(super) name: String,
    /// What it is.
    pub(super) comment: String,
    /// Its fields.
    pub(super) fields: Vec<Field>,
    /// Its keys and its indexes.
    pub(super) keys: Vec<Key>,
    /// Its line.
    pub(super) line: usize,
}

/// The names in a list with commas.
pub(super) fn list(text: &str) -> Vec<String> {
    text.split(',')
        .map(|part| part.trim().to_ascii_lowercase())
        .filter(|part| !part.is_empty())
        .collect()
}

/// Reads the XML.
pub(super) fn read(text: &str) -> Result<Vec<Source>> {
    let document = Document::parse(text).map_err(|e| Failure::at(FILE, e))?;
    let line = |node: Node<'_, '_>| document.text_pos_at(node.range().start).row as usize;
    let of = |node: Node<'_, '_>, name: &str| node.attribute(name).unwrap_or("").trim().to_owned();
    let mut tables = Vec::new();
    for table in document.descendants().filter(|n| n.has_tag_name("TABLE")) {
        let fields = table
            .descendants()
            .filter(|n| n.has_tag_name("FIELD"))
            .map(|field| Field {
                name: of(field, "NAME").to_ascii_lowercase(),
                kind: of(field, "TYPE").to_ascii_lowercase(),
                length: of(field, "LENGTH")
                    .split(',')
                    .next()
                    .and_then(|l| l.trim().parse().ok())
                    .map(|length| {
                        let inside = field.attribute("LENGTH").unwrap_or("").split(',').nth(1);
                        let decimals = field.attribute("DECIMALS").or(inside);
                        (length, decimals.and_then(|d| d.trim().parse().ok()).unwrap_or(0))
                    }),
                required: of(field, "NOTNULL") == "true",
                default: field.attribute("DEFAULT").map(ToOwned::to_owned),
                comment: of(field, "COMMENT"),
                line: line(field),
            })
            .collect();
        let mut keys: Vec<Key> = table
            .descendants()
            .filter(|n| n.has_tag_name("KEY"))
            .map(|key| Key {
                kind: of(key, "TYPE").to_ascii_lowercase(),
                fields: list(&of(key, "FIELDS")),
                target: key
                    .attribute("REFTABLE")
                    .map(|table| (table.to_ascii_lowercase(), list(&of(key, "REFFIELDS")))),
            })
            .collect();
        keys.extend(
            table
                .descendants()
                .filter(|n| n.has_tag_name("INDEX"))
                .map(|index| {
                    let unique = of(index, "UNIQUE") == "true";
                    Key {
                        kind: if unique { "unique" } else { "index" }.to_owned(),
                        fields: list(&of(index, "FIELDS")),
                        target: None,
                    }
                }),
        );
        tables.push(Source {
            name: of(table, "NAME").to_ascii_lowercase(),
            comment: of(table, "COMMENT"),
            fields,
            keys,
            line: line(table),
        });
    }
    Ok(tables)
}

/// Turns the tables of a plugin into those of Kampus.
pub(super) struct Translator<'s> {
    /// The tables of the plugin.
    pub(super) sources: &'s [Source],
    /// The prefixes a table of the plugin has and does not need, the longest first.
    pub(super) prefixes: Vec<String>,
    /// Which columns say yes or no.
    pub(super) flags: &'s Flags,
    /// What there is to know.
    pub(super) notes: Vec<Note>,
}

impl Translator<'_> {
    /// The name of a table without that of its plugin.
    pub(super) fn table_name(&self, source: &str) -> String {
        let short = self
            .prefixes
            .iter()
            .find_map(|prefix| source.strip_prefix(prefix.as_str()))
            .map_or(source, |rest| rest.trim_start_matches('_'));
        let last = self.prefixes.last().map_or(source, |p| p.trim_end_matches('_'));
        name::free(name::snake(if short.is_empty() { last } else { short }))
    }

    /// Every table, each after those it refers to as far as they allow it.
    pub(super) fn tables(&mut self) -> Vec<Table> {
        let mut found: Vec<Table> = self.sources.iter().map(|source| self.table(source)).collect();
        let mut ordered: Vec<Table> = Vec::with_capacity(found.len());
        while !found.is_empty() {
            let ready = found.iter().position(|table| {
                table.columns.iter().all(|column| {
                    column.reference.as_ref().is_none_or(|r| {
                        r.module.is_some()
                            || r.table == table.name
                            || ordered.iter().any(|done| done.name == r.table)
                    })
                })
            });
            ordered.push(found.remove(ready.unwrap_or(0)));
        }
        ordered
    }

    /// A table.
    pub(super) fn table(&mut self, source: &Source) -> Table {
        let mut columns: Vec<Column> = Vec::new();
        let mut dropped = Vec::new();
        for field in &source.fields {
            if is_format(field, source) {
                dropped.push(field.name.clone());
                self.notes.push(
                    Note::check(
                        FILE,
                        field.line,
                        "These said the format of a text and are left out: a text is kept as HTML, the one \
                     format of rich text, and what was written in another one is turned into it when it \
                     is brought.",
                    )
                    .of(format!("{}.{}", source.name, field.name)),
                );
                continue;
            }
            let mut column = self.column(source, field);
            while columns.iter().any(|c| c.name == column.name) {
                column.name.push_str("_2");
            }
            columns.push(column);
        }
        if !columns.iter().any(|c| c.name == "id") {
            self.notes.push(Note::check(
                FILE,
                source.line,
                format!("{} had no id, and has one now.", source.name),
            ));
            columns.insert(0, identifier("id"));
        }
        let mut table = Table {
            source: source.name.clone(),
            name: self.table_name(&source.name),
            comment: source.comment.clone(),
            columns,
            unique: Vec::new(),
            indexes: Vec::new(),
            dropped,
        };
        self.keys(source, &mut table);
        table
    }

    /// Gives a table its natural keys and its indexes, one for each reference among them.
    fn keys(&mut self, source: &Source, table: &mut Table) {
        for key in &source.keys {
            let Some(columns) = names(table, &key.fields) else {
                if key.kind != "primary" {
                    self.notes.push(Note::check(
                        FILE,
                        source.line,
                        format!(
                            "The key of {} on {} is left out: it has a column that is not there now.",
                            source.name,
                            key.fields.join(", ")
                        ),
                    ));
                }
                continue;
            };
            if columns == ["id"] {
                continue;
            }
            if matches!(key.kind.as_str(), "unique" | "foreign-unique" | "primary") {
                if !table.unique.contains(&columns) {
                    let empty: Vec<&str> = columns
                        .iter()
                        .filter(|c| table.column(c).is_some_and(|c| c.nullable))
                        .map(String::as_str)
                        .collect();
                    if !empty.is_empty() {
                        self.notes.push(Note::check(
                            FILE,
                            source.line,
                            format!(
                                "Two rows of {} may share {} when {} is empty: the database does not compare what is not \
                                 there.",
                                table.name,
                                columns.join(", "),
                                empty.join(", ")
                            ),
                        ));
                    }
                    table.unique.push(columns);
                }
            } else if key.kind == "index" && !table.indexes.contains(&columns) {
                table.indexes.push(columns);
            }
        }
        let references: Vec<String> = table
            .columns
            .iter()
            .filter(|c| c.reference.is_some())
            .map(|c| c.name.clone())
            .collect();
        for column in references {
            let covered = table
                .unique
                .iter()
                .chain(&table.indexes)
                .any(|columns| columns.first() == Some(&column));
            if !covered {
                table.indexes.push(vec![column]);
            }
        }
        let unique = table.unique.clone();
        table.indexes.retain(|columns| !unique.contains(columns));
    }

    /// A column.
    #[allow(clippy::too_many_lines, reason = "one arm for each type of field")]
    pub(super) fn column(&mut self, source: &Source, field: &Field) -> Column {
        if field.name == "id" {
            return Column {
                comment: field.comment.clone(),
                ..identifier("id")
            };
        }
        if let Some(column) = self.reference(source, field) {
            return column;
        }
        let whole = field
            .default
            .as_deref()
            .and_then(|d| d.trim().parse::<i64>().ok());
        let (length, decimals) = field.length.unwrap_or((10, 0));
        let mut column = Column {
            source: field.name.clone(),
            name: name::column(&field.name),
            comment: field.comment.clone(),
            kind: ColumnKind::Text { rich: false },
            nullable: !field.required,
            default: None,
            reference: None,
            origin: Origin::Same,
            emptied: emptied(field),
        };
        match field.kind.as_str() {
            "int" | "integer" if length >= 10 && name::is_instant(&field.name) => {
                column.kind = ColumnKind::Timestamp;
                column.origin = Origin::Seconds;
                if matches!(column.name.as_str(), "created_at" | "updated_at") {
                    column.nullable = false;
                    column.default = Some(ColumnDefault::Now);
                } else if whole == Some(0) {
                    column.nullable = true;
                    self.notes.push(Note::check(FILE, field.line, "These were 0 when there was no instant, and are empty now: compare them as such.").of(format!("{}.{}", source.name, field.name)));
                }
            }
            "int" | "integer"
                if length == 1 && self.flags.says(&field.name) && matches!(whole, None | Some(0 | 1)) =>
            {
                column.kind = ColumnKind::Boolean;
                column.origin = Origin::Flag;
                column.default = whole.map(|d| ColumnDefault::Bool(d != 0));
                self.notes.push(Note::check(FILE, field.line, "These are yes or no now; make a number again any that took more values than 0 and 1.").of(format!("{}.{}", source.name, field.name)));
            }
            "int" | "integer" => {
                column.kind = ColumnKind::Integer { big: length >= 10 };
                column.default = whole.map(ColumnDefault::Int);
                if length == 1 {
                    self.notes.push(Note::check(FILE, field.line, "These have one digit and are numbers still, because the code of the plugin does not show that they only say yes or no; make them a boolean if they do.").of(format!("{}.{}", source.name, field.name)));
                }
                plain(&mut column.name);
            }
            "char" => {
                let max = u16::try_from(length.max(1)).unwrap_or(u16::MAX);
                column.kind = ColumnKind::Varchar { max };
                column.default = field.default.clone().map(ColumnDefault::Text);
                plain(&mut column.name);
            }
            "number" | "float" => {
                let (precision, scale) = if field.kind == "float" {
                    self.notes.push(
                        Note::check(
                            FILE,
                            field.line,
                            "These were inexact numbers and are exact ones, with six decimals.",
                        )
                        .of(format!("{}.{}", source.name, field.name)),
                    );
                    (20, 6)
                } else {
                    (length.clamp(1, 38), decimals)
                };
                let precision = u8::try_from(precision).unwrap_or(38);
                let scale = u8::try_from(scale).unwrap_or(0).min(precision);
                column.kind = ColumnKind::Decimal { precision, scale };
                match (whole, field.default.is_some()) {
                    (Some(value), _) => column.default = Some(ColumnDefault::Int(value)),
                    (None, true) => self.notes.push(Note::to_do(FILE, field.line, "These had a default that the schema does not take: give it where the row is made.").of(format!("{}.{}: {}", source.name, field.name, field.default.as_deref().unwrap_or("")))),
                    _ => {}
                }
                plain(&mut column.name);
            }
            "binary" => {
                column.kind = ColumnKind::Bytes;
                plain(&mut column.name);
            }
            _ => {
                let rich = source
                    .fields
                    .iter()
                    .any(|f| f.name == format!("{}format", field.name));
                column.kind = ColumnKind::Text { rich };
                plain(&mut column.name);
            }
        }
        column
    }

    /// The table of the plugin a field has the name of, with or without `id` after it, when no key says which one it is.
    fn called(&self, source: &Source, field: &Field) -> Option<String> {
        if field.length.is_some_and(|(length, _)| length < 9) {
            return None;
        }
        let whole = field.name.as_str();
        let short = whole.strip_suffix("id").map(|name| name.trim_end_matches('_'));
        self.sources
            .iter()
            .filter(|other| other.name != source.name)
            .find(|other| {
                other.name == whole
                    || short.is_some_and(|name| {
                        !name.is_empty() && (other.name == name || self.table_name(&other.name) == name)
                    })
            })
            .map(|other| other.name.clone())
    }

    /// A column that names a row of another table; none when the field is not one.
    fn reference(&mut self, source: &Source, field: &Field) -> Option<Column> {
        if !matches!(field.kind.as_str(), "int" | "integer") {
            return None;
        }
        let target = target(source, field).or_else(|| self.called(source, field));
        let looks = name::is_reference(&field.name) && field.length.is_none_or(|(l, _)| l >= 9);
        let whole = field
            .default
            .as_deref()
            .and_then(|d| d.trim().parse::<i64>().ok());
        let mut column = Column {
            source: field.name.clone(),
            name: name::reference(&field.name),
            comment: field.comment.clone(),
            kind: ColumnKind::Uuid,
            nullable: !field.required || whole.is_some(),
            default: None,
            reference: None,
            origin: Origin::Row,
            emptied: emptied(field),
        };
        let Some(target) = target else {
            if !looks {
                return None;
            }
            column.name = unbound(&column.name);
            self.notes.push(Note::to_do(FILE, field.line, "These name a row and do not say of which table: give them a foreign key, or keep them as they are.").of(format!("{}.{}", source.name, field.name)));
            return Some(column);
        };
        if whole.is_some() && field.required {
            self.notes.push(
                Note::check(
                    FILE,
                    field.line,
                    "These had a number when they named nothing, and are empty now.",
                )
                .of(format!(
                    "{}.{} ({})",
                    source.name,
                    field.name,
                    field.default.as_deref().unwrap_or("0")
                )),
            );
        }
        let cascade = !column.nullable;
        if let Some((_, module, table)) = CORE.iter().find(|(s, _, _)| *s == target) {
            column.reference = Some(Reference {
                module: Some(module),
                table: (*table).to_owned(),
                cascade,
            });
        } else if self.sources.iter().any(|s| s.name == target) {
            column.reference = Some(Reference {
                module: None,
                table: self.table_name(&target),
                cascade,
            });
        } else {
            column.name = unbound(&column.name);
            self.notes.push(
                Note::to_do(
                    FILE,
                    field.line,
                    "These refer to a table that is not of this plugin nor of the core: a plugin refers to \
                 neither, so they are kept without a foreign key.",
                )
                .of(format!("{}.{}: {target}", source.name, field.name)),
            );
            return Some(column);
        }
        self.notes.push(Note::check(FILE, field.line, "These have a foreign key now, and no row may name what is not there. Before bringing data, \
             each query lists the rows that do.").of(format!("{0}.{1}: select t.id from {{{0}}} t left join {{{target}}} r on r.id = t.{1} where r.id is null{2}", source.name, field.name, if column.nullable { format!(" and t.{} <> 0", field.name) } else { String::new() })));
        Some(column)
    }
}

/// What a field has when it has no value: nothing when the database takes it so, zero when that is its default.
fn emptied(field: &Field) -> Emptied {
    match (field.required, field.default.as_deref().map(str::trim)) {
        (true, Some("0")) => Emptied::Zero,
        (false, None | Some("")) => Emptied::Null,
        _ => Emptied::Either,
    }
}

/// A column of identifiers.
fn identifier(called: &str) -> Column {
    Column {
        source: called.to_owned(),
        name: called.to_owned(),
        comment: String::new(),
        kind: ColumnKind::Uuid,
        nullable: false,
        default: None,
        reference: None,
        origin: Origin::Row,
        emptied: Emptied::Null,
    }
}

/// The table a field names a row of: the one its foreign key says, or the one its name does.
fn target(source: &Source, field: &Field) -> Option<String> {
    let key = source.keys.iter().find_map(|key| {
        let (table, fields) = key.target.as_ref()?;
        (key.kind.starts_with("foreign")
            && key.fields == [field.name.clone()]
            && fields == &["id".to_owned()])
            .then(|| table.clone())
    });
    let by_name = || {
        BY_NAME
            .iter()
            .find(|(n, _)| *n == field.name)
            .map(|(_, table)| (*table).to_owned())
    };
    key.or_else(by_name)
}

/// The name of an identifier without a foreign key.
fn unbound(name: &str) -> String {
    format!("{}_ref", name.strip_suffix("_id").unwrap_or(name))
}

/// Takes the endings that say what a column is not.
fn plain(name: &mut String) {
    if let Some(base) = name.strip_suffix("_at").or_else(|| name.strip_suffix("_id")) {
        *name = format!("{base}_value");
    }
    if let Some(base) = name.strip_prefix("is_").or_else(|| name.strip_prefix("has_")) {
        *name = base.to_owned();
    }
}

/// Whether a field says the format of a text of its table.
fn is_format(field: &Field, source: &Source) -> bool {
    field.name.strip_suffix("format").is_some_and(|text| {
        let text = text.trim_end_matches('_');
        source.fields.iter().any(|f| f.name == text && f.kind == "text")
    })
}

/// The names now of some fields; none when one is not there.
fn names(table: &Table, fields: &[String]) -> Option<Vec<String>> {
    let mut seen = BTreeSet::new();
    let columns: Option<Vec<String>> = fields
        .iter()
        .map(|f| table.column_from(f).map(|c| c.name.clone()))
        .collect();
    columns.filter(|c| !c.is_empty() && c.iter().all(|name| seen.insert(name.clone())))
}
