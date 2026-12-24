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

//! From the classes of events to declarations: what they mean, what their payload holds and whether they are written in
//! the activity log.

use super::{Context, apart, named_text, texts::Texts};
use crate::model::{Event, Note, Table, name};
use crate::php::{Argument, Expr, ExprKind, Resolver, Value, expressions};

/// The namespace of the events of the platform.
const PLATFORM: &str = "core\\event\\";

/// Reads the classes of events.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts, tables: &[Table]) -> Vec<Event> {
    let parsed = context.parsed;
    let mut found: Vec<Event> = Vec::new();
    let mut raised = raised(context);
    for (path, file) in &parsed.php {
        for class in &file.classes {
            let extends = class.extends.as_deref().unwrap_or("");
            let is_event = extends.starts_with(PLATFORM)
                || (extends.contains("\\event\\") && class.full_name.contains("\\event\\"));
            if !is_event || class.is_abstract {
                continue;
            }
            let mut resolver = Resolver::default();
            if let Some((_, method)) = context.method(&class.full_name, "init")
                && let Some(body) = &method.body
            {
                resolver.follow(body);
            }
            let data = resolver.variables.remove("this->data").unwrap_or(Value::Null);
            let taken = |code: &str| found.iter().any(|e| e.name == code);
            let code = apart(name::snake(&class.name), &class.full_name, taken);
            let (key, text) = named_text(context, texts, &class.full_name, "get_name");
            let summary = text.unwrap_or_else(|| context.summary_of(&class.full_name));
            texts.name(&key.unwrap_or_default(), &format!("{code}.event"), &summary);
            let mut carried = raised
                .remove(&class.full_name.to_ascii_lowercase())
                .unwrap_or_default();
            read_inside(class, &mut carried);
            let object = data.get("objecttable").and_then(Value::text).unwrap_or("");
            if object.is_empty() {
                context.notes.push(Note::check(
                    path,
                    class.span.line,
                    format!(
                        "{} says no table of what it is about: its object is what the code gives it.",
                        class.name
                    ),
                ));
            } else if !tables.iter().any(|t| t.source == object) {
                context.notes.push(Note::check(
                    path,
                    class.span.line,
                    format!(
                        "{} is about a row of {object}, which is not a table of the plugin.",
                        class.name
                    ),
                ));
            }
            let mut fields: Vec<String> = Vec::new();
            for key in &carried.keys {
                let field = field(key);
                if !fields.contains(&field) {
                    fields.push(field);
                }
            }
            let mut personal = Vec::new();
            if carried.person {
                personal.push("account".to_owned());
                if !fields.contains(&"account".to_owned()) {
                    fields.push("account".to_owned());
                }
            }
            found.push(Event {
                source: class.full_name.clone(),
                name: code,
                summary,
                fields,
                personal,
                audited: data.get("crud").and_then(Value::text).is_some_and(|c| c != "r"),
            });
        }
    }
    found
}

/// The name of a field of a payload: what it names, without `_id`.
pub(crate) fn field(key: &str) -> String {
    let named = name::field(key, true);
    named.strip_suffix("_id").map_or(named.clone(), ToOwned::to_owned)
}

/// What an event carries besides what every event has.
#[derive(Default)]
struct Carried {
    /// The keys of its other data.
    keys: Vec<String>,
    /// Whether it is about a person who is not who did it.
    person: bool,
}

impl Carried {
    /// Adds a key once.
    fn key(&mut self, key: &str) {
        if !self.keys.iter().any(|k| k == key) {
            self.keys.push(key.to_owned());
        }
    }
}

/// What each event is raised with, by its class in lower case.
fn raised(context: &Context<'_>) -> std::collections::BTreeMap<String, Carried> {
    let mut found: std::collections::BTreeMap<String, Carried> = std::collections::BTreeMap::new();
    let mut see = |e: &Expr| {
        if let ExprKind::StaticCall(class, method, arguments) = &e.kind
            && method == "create"
            && class.contains("\\event\\")
        {
            let entry = found
                .entry(class.trim_start_matches('\\').to_ascii_lowercase())
                .or_default();
            given(arguments, entry);
        }
    };
    for file in context.parsed.php.values() {
        expressions(&file.statements, &mut see);
        let methods = file.classes.iter().flat_map(|c| &c.methods);
        for function in file.functions.iter().chain(methods) {
            if let Some(body) = &function.body {
                expressions(body, &mut see);
            }
        }
    }
    found
}

/// Reads what an event is made with.
fn given(arguments: &[Argument], carried: &mut Carried) {
    let resolver = Resolver::default();
    let Some(first) = arguments.first() else { return };
    let value = resolver.value(&first.value);
    carried.person |= value.get("relateduserid").is_some();
    for (key, _) in value.get("other").map_or(&[][..], Value::items) {
        carried.key(key);
    }
}

/// Reads what the class of an event says it carries: in its documentation, and by reading it.
fn read_inside(class: &crate::php::ClassDecl, carried: &mut Carried) {
    if let Some(doc) = &class.doc {
        for (_, text) in doc.tags.iter().filter(|(tag, _)| tag == "property-read") {
            let Some((_, list)) = text.split_once('{') else {
                continue;
            };
            for entry in list.split("- ").skip(1) {
                let mut words = entry.split_whitespace();
                if let (Some(_), Some(named)) = (words.next(), words.next())
                    && let Some(key) = named.strip_suffix(':')
                {
                    carried.key(key.trim_start_matches('$'));
                }
            }
        }
    }
    for body in class.methods.iter().filter_map(|m| m.body.as_ref()) {
        expressions(body, &mut |e| match &e.kind {
            ExprKind::Property(object, name) if matches!(&object.kind, ExprKind::Var(v) if v == "this") => {
                carried.person |= name == "relateduserid";
            }
            ExprKind::Index(base, Some(index)) => {
                if let (ExprKind::Property(object, name), ExprKind::Text(key)) = (&base.kind, &index.kind)
                    && name == "other"
                    && matches!(&object.kind, ExprKind::Var(v) if v == "this")
                {
                    carried.key(key);
                }
            }
            _ => {}
        });
    }
}
