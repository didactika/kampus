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

//! What an activity keeps in its tables, and how it goes with its course modules: which rows are of which one, whose
//! they are and what their columns name, for the hooks of its type.

use super::Crate;
use crate::model::{Column, ColumnKind, Model, Note, Setting, SettingKind, Table};
use crate::write::text::{constant, quoted};

/// The file of the tables of the plugin.
const FILE: &str = "db/install.xml";

/// A table whose rows go with a course module.
struct Kept {
    /// The table.
    table: Table,
    /// The column that says which one.
    by: String,
    /// Whether its rows are what people did.
    people: bool,
}

/// What an activity keeps.
struct Life {
    /// The tables that go with a course module, each after those it refers to as far as they allow it.
    kept: Vec<Kept>,
    /// The names of the others.
    others: Vec<String>,
    /// The row of each course module, as it is declared.
    instance: Option<String>,
    /// Whether that row can be made with the course module.
    made: bool,
}

/// Whether a column names a row of a table of the core.
fn names(column: &Column, module: &str, table: &str) -> bool {
    column
        .reference
        .as_ref()
        .is_some_and(|r| r.module == Some(module) && r.table == table)
}

/// The table of the plugin a column names a row of.
fn own(column: &Column) -> Option<&str> {
    let reference = column.reference.as_ref()?;
    reference.module.is_none().then_some(reference.table.as_str())
}

/// The column of a table that says which course module its rows go with, among those that need one or not.
fn tie<'t>(table: &'t Table, kept: &[(String, String)], needed: bool) -> Option<&'t Column> {
    let module = |c: &&Column| names(c, "activities", "course_module");
    let row = |c: &&Column| {
        c.nullable != needed
            && own(c).is_some_and(|other| other != table.name && kept.iter().any(|(name, _)| name == other))
    };
    let mut columns = table.columns.iter();
    columns
        .clone()
        .find(|c| module(c) && !c.nullable)
        .or_else(|| columns.clone().find(module))
        .or_else(|| columns.find(row))
}

/// The tables that go with a course module, with the column that says so, and the names of the others.
fn tied(tables: Vec<Table>) -> (Vec<(Table, String)>, Vec<String>) {
    let mut by: Vec<(String, String)> = Vec::new();
    loop {
        let next = [true, false].into_iter().find_map(|needed| {
            tables
                .iter()
                .filter(|t| by.iter().all(|(name, _)| *name != t.name))
                .find_map(|t| Some((t.name.clone(), tie(t, &by, needed)?.name.clone())))
        });
        let Some(next) = next else { break };
        by.push(next);
    }
    let mut kept = Vec::new();
    let mut others = Vec::new();
    for table in tables {
        match by.iter().find(|(name, _)| *name == table.name) {
            Some((_, column)) => kept.push((table, column.clone())),
            None => others.push(table.name),
        }
    }
    (kept, others)
}

/// The names of the tables that hold what people did: those that name whom, and those that need one of them.
fn of_people(kept: &[(Table, String)]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    loop {
        let next = kept.iter().find(|(table, by)| {
            !found.contains(&table.name)
                && table.columns.iter().any(|c| {
                    (names(c, "identity", "account") && !c.names_its_writer())
                        || own(c).is_some_and(|other| {
                            (!c.nullable || c.name == *by) && found.iter().any(|name| name == other)
                        })
                })
        });
        let Some((table, _)) = next else { return found };
        found.push(table.name.clone());
    }
}

/// What a column holds, as it is declared.
fn holds(column: &Column, people: bool, kept: &[String]) -> String {
    let known = |kind: &str| format!("Holds::Known(Identities::{kind})");
    let Some(reference) = &column.reference else {
        return match column.kind {
            ColumnKind::Decimal { .. } => "Holds::Decimal".to_owned(),
            _ => "Holds::Value".to_owned(),
        };
    };
    match (reference.module, reference.table.as_str()) {
        (None, table) if kept.iter().any(|name| name == table) => format!("Holds::Row({})", quoted(table)),
        (Some("identity"), "account") if !people && column.names_its_writer() => "Holds::Author".to_owned(),
        (Some("identity"), "account") => known("ACCOUNT"),
        (Some("courses"), "course") if column.name == "course_id" => "Holds::Course".to_owned(),
        (Some("courses"), "group") => known("GROUP"),
        (Some("files"), "file") => known("FILE"),
        (Some("activities"), "course_module") => known("MODULE"),
        _ => "Holds::Campus".to_owned(),
    }
}

/// Whether a column can keep any value of a setting.
fn fits(setting: &SettingKind, column: &ColumnKind) -> bool {
    let whole = |big: bool, value: i64| big || i32::try_from(value).is_ok();
    let short = |options: &[String], max: u16| options.iter().all(|o| o.chars().count() <= max.into());
    match (setting, column) {
        (SettingKind::Boolean { .. }, ColumnKind::Boolean)
        | (
            SettingKind::Choice { .. }
            | SettingKind::Text { .. }
            | SettingKind::RichText { .. }
            | SettingKind::Content { .. },
            ColumnKind::Text { .. },
        )
        | (SettingKind::Integer { .. } | SettingKind::Decimal { .. }, ColumnKind::Decimal { .. }) => true,
        (SettingKind::Integer { min, max, .. }, ColumnKind::Integer { big }) => {
            whole(*big, *min) && whole(*big, *max)
        }
        (SettingKind::Choice { options, .. }, ColumnKind::Integer { big }) => options
            .iter()
            .all(|o| o.parse().is_ok_and(|value| whole(*big, value))),
        (SettingKind::Choice { options, .. }, ColumnKind::Boolean) => {
            options.iter().all(|o| matches!(o.as_str(), "0" | "1"))
        }
        (SettingKind::Choice { options, .. }, ColumnKind::Varchar { max }) => short(options, *max),
        (SettingKind::Text { max: longest, .. }, ColumnKind::Varchar { max }) => *longest <= (*max).into(),
        _ => false,
    }
}

/// What a column starts with when nothing gives it a value, as PostgreSQL reads it; none when it has to be given.
const fn start(kind: &ColumnKind) -> Option<&'static str> {
    match kind {
        ColumnKind::Uuid => None,
        ColumnKind::Varchar { .. } | ColumnKind::Text { .. } => Some(""),
        ColumnKind::Integer { .. } | ColumnKind::Decimal { .. } => Some("0"),
        ColumnKind::Boolean => Some("false"),
        ColumnKind::Timestamp => Some("now"),
        ColumnKind::Bytes => Some("\\x"),
    }
}

/// What a column of the row of a course module follows, as it is declared.
fn follows(column: &Column, settings: &[Setting], notes: &mut Vec<Note>) -> Option<String> {
    if column.source == "name" {
        match column.kind {
            ColumnKind::Varchar { max } => return Some(format!("Follows::Title({max})")),
            ColumnKind::Text { .. } => return Some("Follows::Title(255)".to_owned()),
            _ => {}
        }
    }
    if column.name == "updated_at" && column.kind == ColumnKind::Timestamp {
        return Some("Follows::Change".to_owned());
    }
    let setting = settings.iter().find(|s| s.source == column.source)?;
    if setting.kind == SettingKind::Instant && column.kind == ColumnKind::Timestamp && column.nullable {
        return Some(format!("Follows::Instant({})", quoted(&setting.name)));
    }
    if fits(&setting.kind, &column.kind) {
        return Some(format!("Follows::Setting({})", quoted(&setting.name)));
    }
    notes.push(Note::to_do(
        FILE,
        0,
        format!(
            "The column {} of the row of a course module does not keep every value of its setting {}: write it when the course \
             module is made and changed, or read the setting instead.",
            column.name, setting.name
        ),
    ));
    None
}

/// The row of each course module, as it is declared, and whether it can be made with it.
fn instance(model: &Model, kept: &[Kept], notes: &mut Vec<Note>) -> Option<(String, bool)> {
    let row = kept
        .iter()
        .find(|k| k.table.source == model.identity.source_name())?;
    let table = &row.table;
    let settings = model.shown.as_ref().map_or(&[][..], |s| &s.fields);
    let mut follow = String::new();
    let mut starts = String::new();
    let mut missing: Vec<&str> = Vec::new();
    for column in &table.columns {
        if column.name == "id" || column.name == row.by {
            continue;
        }
        let followed = follows(column, settings, notes);
        if let Some(followed) = &followed {
            follow.push_str(&format!("({}, {followed}),", quoted(&column.name)));
        }
        let given = column.nullable
            || column.default.is_some()
            || followed
                .as_deref()
                .is_some_and(|f| f.starts_with("Follows::Title"))
            || names(column, "courses", "course") && column.name == "course_id"
            || names(column, "identity", "account") && column.names_its_writer();
        if !given {
            match start(&column.kind) {
                Some(start) => {
                    starts.push_str(&format!("({}, {}),", quoted(&column.name), quoted(start)));
                }
                None => missing.push(&column.name),
            }
        }
    }
    if !missing.is_empty() {
        notes.push(Note::to_do(
            FILE,
            0,
            format!(
                "A row of {} is not made with its course module, because nothing says what it has in {}: make it in the hook \
                 `created` of its type.",
                table.name,
                missing.join(", ")
            ),
        ));
    }
    Some((
        format!(
            "Instance {{ table: {}, follows: &[{follow}], starts: &[{starts}] }}",
            quoted(&table.name)
        ),
        missing.is_empty(),
    ))
}

/// Finds what an activity keeps; none for another type of plugin, or for one without tables.
fn life(model: &Model, notes: &mut Vec<Note>) -> Option<Life> {
    let tables = model.tables_now();
    if model.identity.kind != "activity" || tables.is_empty() {
        return None;
    }
    let (kept, others) = tied(tables);
    let people = of_people(&kept);
    let kept: Vec<Kept> = kept
        .into_iter()
        .map(|(table, by)| Kept {
            people: people.contains(&table.name),
            table,
            by,
        })
        .collect();
    let instance = instance(model, &kept, notes);
    Some(Life {
        made: instance.as_ref().is_some_and(|(_, made)| *made),
        instance: instance.map(|(declared, _)| declared),
        kept,
        others,
    })
}

/// Tells what goes with a course module and what does not.
fn tell(life: &Life, notes: &mut Vec<Note>) {
    let listed = |people: bool| -> Vec<&str> {
        life.kept
            .iter()
            .filter(|k| k.people == people)
            .map(|k| k.table.name.as_str())
            .collect()
    };
    let (prepared, did) = (listed(false), listed(true));
    if !did.is_empty() {
        notes.push(Note::check(
            FILE,
            0,
            format!(
                "The rows of {} are taken as what people did: they stay out of a copy and go away when the course module starts \
                 again.{} If one is the other, change it in `src/db/kept.rs`.",
                did.join(", "),
                if prepared.is_empty() {
                    String::new()
                } else {
                    format!(
                        " Those of {} are taken as what teachers prepared, and go with every copy.",
                        prepared.join(", ")
                    )
                }
            ),
        ));
    }
    for table in &life.others {
        notes.push(Note::to_do(
            FILE,
            0,
            format!(
                "Nothing says which course module a row of {table} goes with, so its rows stay when one is copied, taken out or \
                 brought in: give the table a foreign key to what they go with, unless they are of the whole campus."
            ),
        ));
    }
    let names: Vec<String> = life.kept.iter().map(|k| k.table.name.clone()).collect();
    for kept in &life.kept {
        for column in &kept.table.columns {
            if holds(column, kept.people, &names) != "Holds::Campus" {
                continue;
            }
            notes.push(Note::check(
                FILE,
                0,
                format!(
                    "{}.{} names something only its campus has: a copy names the same, and a row that goes to another campus {}.",
                    kept.table.name,
                    column.name,
                    if column.nullable {
                        "forgets it"
                    } else {
                        "is left out"
                    }
                ),
            ));
        }
    }
}

/// Writes `src/db/kept.rs`, and answers the hooks of the type.
pub(super) fn write(files: &mut Crate<'_>) -> Option<String> {
    let model = files.model;
    let mut notes = Vec::new();
    let life = life(model, &mut notes)?;
    tell(&life, &mut notes);
    files.notes.append(&mut notes);
    let names: Vec<String> = life.kept.iter().map(|k| k.table.name.clone()).collect();
    let mut body = String::new();
    for kept in &life.kept {
        let columns: String = kept
            .table
            .columns
            .iter()
            .filter(|c| c.name != "id")
            .map(|c| {
                let name = quoted(&c.name);
                let holds = holds(c, kept.people, &names);
                let column = if holds == "Holds::Value" {
                    format!("KeptColumn::value({name})")
                } else {
                    format!("KeptColumn::of({name}, {holds})")
                };
                format!("{column}{},", if c.nullable { ".optional()" } else { "" })
            })
            .collect();
        body.push_str(&format!(
            "/// `{}`: {}.\nconst {}: KeptTable = KeptTable {{ name: {}, by: {}, people: {}, \
             columns: &[{columns}] }};\n\n",
            kept.table.name,
            if kept.people {
                "what people did"
            } else {
                "what teachers prepared"
            },
            constant(&kept.table.name),
            quoted(&kept.table.name),
            quoted(&kept.by),
            kept.people
        ));
    }
    let tables: Vec<String> = names.iter().map(|name| constant(name)).collect();
    let instance = life
        .instance
        .as_ref()
        .map_or_else(|| "None".to_owned(), |declared| format!("Some({declared})"));
    body.push_str(&format!(
        "/// What goes with a course module.\npub const KEPT: KeptRows = KeptRows {{ plugin: crate::module::NAME, tables: \
         &[{}], instance: {instance} }};\n",
        tables.join(", ")
    ));
    let mut used = Vec::new();
    for (name, mark) in [
        ("Follows", "Follows::"),
        ("Holds", "Holds::"),
        ("Instance", "Instance {"),
        ("KeptColumn", "KeptColumn::"),
        ("KeptRows", "KeptRows"),
        ("KeptTable", "KeptTable {"),
    ] {
        if body.contains(mark) {
            used.push(name);
        }
    }
    let identities = if body.contains("Identities::") {
        "use kampus_activity::Identities;\n"
    } else {
        ""
    };
    files.rust(
        "src/db/kept.rs",
        "What the plugin keeps in its tables and how it goes with a course module: copied, started again, taken out and \
         brought in",
        &format!(
            "{identities}use kampus_activity::rows::{{{}}};\n\n{body}",
            used.join(", ")
        ),
    );
    Some(hooks(model, &life))
}

/// The hooks of the type.
fn hooks(model: &Model, life: &Life) -> String {
    let mut named = model.tables_now().into_iter().flat_map(|t| t.columns);
    let people = named.any(|c| names(&c, "identity", "account"));
    let stays = life.kept.iter().any(|k| {
        let by = k.table.column(&k.by).and_then(|c| c.reference.as_ref());
        by.is_some_and(|reference| !reference.cascade)
    });
    let follows = life.instance.as_ref().is_some_and(|i| i.contains("Follows::"));
    let mut hooks: String = [
        ("created", "change", life.made),
        ("updated", "change", follows),
        ("copied", "copy", true),
        ("reset", "reset", people),
        ("deleted", "change", stays),
        ("export", "export", true),
        ("import", "import", true),
    ]
    .into_iter()
    .filter(|(.., there)| *there)
    .map(|(hook, given, _)| format!("{hook}: Some(|{given}| KEPT.{hook}({given})),"))
    .collect();
    if people {
        hooks.push_str(
            "people: Some(PeopleHooks { export: |export| KEPT.export_people(export), import: |import| \
             KEPT.import_people(import), }),",
        );
    }
    format!("hooks: CourseModuleHooks {{ {hooks} ..CourseModuleHooks::NONE }},")
}
