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

//! From the privacy provider to handlers: what the plugin keeps about people, table by table, whether it said so or not.

use super::{Context, texts::Texts};
use crate::model::{Note, PersonColumn, PersonalData, Table};
use crate::php::{ExprKind, Resolver, Value, expressions};

/// The file of the provider.
const FILE: &str = "classes/privacy/provider.php";

/// Reads the provider and the tables.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts, tables: &[Table]) -> Vec<PersonalData> {
    let mut said: Vec<(String, Option<String>)> = Vec::new();
    let class = format!("{}\\privacy\\provider", context.analysis.plugin.component);
    if let Some((path, method)) = context.method(&class, "get_metadata")
        && let Some(body) = &method.body
    {
        let resolver = Resolver::default();
        let mut others = Vec::new();
        expressions(body, &mut |e| {
            if let ExprKind::MethodCall(_, name, arguments) = &e.kind {
                let texts: Vec<Value> = arguments.iter().map(|a| resolver.value(&a.value)).collect();
                let first = texts.first().map_or_default(Value::show);
                match name.as_str() {
                    "add_database_table" => {
                        said.push((first, texts.get(2).and_then(Value::text).map(ToOwned::to_owned)));
                    }
                    "add_external_location_link" | "link_external_location" => others.push((
                        e.span.line,
                        format!("It sends personal data to {first}: say it to whoever runs the campus, and to people."),
                    )),
                    "add_subsystem_link" | "link_subsystem" => others.push((
                        e.span.line,
                        format!("It keeps personal data in {first}, which exports and erases its own."),
                    )),
                    "add_user_preference" => others.push((
                        e.span.line,
                        format!("The preference {first} is of the person: declare it, and `users` exports and erases it."),
                    )),
                    _ => {}
                }
            }
        });
        for (line, text) in others {
            context.notes.push(Note::check(path, line, text));
        }
        context.notes.push(Note::check(
            path,
            method.span.line,
            "People are exported and erased by the tables that name them. If the plugin exported or erased anything else, such \
             as files, add it to `src/privacy`.",
        ));
    }
    let mut found = Vec::new();
    for table in tables {
        let columns: Vec<PersonColumn> = table
            .columns
            .iter()
            .filter_map(|c| {
                let reference = c.reference.as_ref().filter(|r| r.module == Some("identity"))?;
                Some(PersonColumn {
                    name: c.name.clone(),
                    deletes: reference.cascade,
                })
            })
            .collect();
        let declared = said.iter().find(|(name, _)| *name == table.source);
        if columns.is_empty() {
            if declared.is_some() {
                context.notes.push(Note::to_do(
                    FILE,
                    0,
                    format!(
                        "{} holds personal data and no column of it names a person: export and erase it by what it belongs to.",
                        table.name
                    ),
                ));
            }
            continue;
        }
        if declared.is_none() {
            context.notes.push(Note::check(
                super::schema::FILE,
                0,
                format!(
                    "{} names people in {} and the plugin did not say it: it is exported and erased with the rest.",
                    table.name,
                    columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")
                ),
            ));
        }
        let key = declared.and_then(|(_, key)| key.clone()).unwrap_or_default();
        let otherwise = if table.comment.is_empty() {
            format!("What {} keeps of each person", table.name.replace('_', " "))
        } else {
            table.comment.clone()
        };
        let purpose = texts.english(&key).unwrap_or_else(|| otherwise.clone());
        texts.name(&key, &format!("{}.data", table.name), &otherwise);
        found.push(PersonalData {
            table: table.name.clone(),
            columns,
            purpose,
        });
    }
    found
}
