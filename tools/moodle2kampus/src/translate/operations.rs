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

//! From external functions to the operations of the API: what each takes and answers, from its own structures, as JSON.

use super::Context;
use super::declared::entries;
use crate::model::{Field, Note, Operation, Shape, Verb, name};
use crate::php::{Argument, Expr, ExprKind, Resolver, StmtKind, Value};

/// The file of the services.
const FILE: &str = "db/services.php";

/// The beginnings of a function that reads, which its path does not need.
const READS: &[&str] = &["get_", "list_", "fetch_", "read_", "load_", "find_"];

/// Reads the external functions.
pub(super) fn read(context: &mut Context<'_>) -> Vec<Operation> {
    let Some(file) = context.parsed.php.get(FILE) else {
        return Vec::new();
    };
    let mut found: Vec<Operation> = Vec::new();
    for entry in entries(file, "functions") {
        let plugin = &context.analysis.plugin;
        let short = [format!("{}_", plugin.component), format!("{}_", plugin.name)]
            .iter()
            .find_map(|prefix| entry.key.strip_prefix(prefix.as_str()))
            .unwrap_or(&entry.key)
            .to_owned();
        let named = name::free(name::snake(&short));
        let class = entry
            .text("classname")
            .unwrap_or("")
            .trim_start_matches('\\')
            .to_owned();
        let method = entry.text("methodname").unwrap_or("execute").to_owned();
        let reads = entry.text("type").unwrap_or("read") == "read";
        let mut structures = Structures {
            context,
            unread: Vec::new(),
        };
        let base = name::pascal(&named);
        let takes = structures.answered(&class, &format!("{method}_parameters"), &base);
        let answers = structures.answered(&class, &format!("{method}_returns"), &format!("{base}Answer"));
        let unread = structures.unread;
        for what in unread {
            context.notes.push(Note::to_do(
                FILE,
                entry.line,
                format!("{}: {what}, so its type is any JSON. Write the type.", entry.key),
            ));
        }
        let takes = if fields(&takes).is_empty() {
            Shape::Nothing
        } else {
            takes
        };
        let simple = fields(&takes)
            .iter()
            .all(|f| !matches!(f.shape, Shape::List { .. } | Shape::Object { .. } | Shape::Any));
        let verb = if reads && simple { Verb::Get } else { Verb::Post };
        if reads && !simple {
            context.notes.push(Note::check(
                FILE,
                entry.line,
                format!(
                    "{} reads and takes a list or an object, which an address does not hold: it is a POST that whoever sees a \
                     course as another role may call.",
                    entry.key
                ),
            ));
        }
        let path = path(&named, reads, |path| {
            found.iter().any(|o| o.path == path && o.verb == verb)
        });
        let summary = entry
            .text("description")
            .filter(|d| !d.trim().is_empty())
            .map_or_else(
                || name::sentence(&named.replace('_', " ")),
                |d| d.trim().trim_end_matches('.').to_owned(),
            );
        let permissions: Vec<String> = entry.text("capabilities").map_or_default(|c| {
            c.split(',')
                .map(|p| p.trim().to_owned())
                .filter(|p| !p.is_empty())
                .collect()
        });
        if entry.value.get("loginrequired").is_some_and(|v| !v.truthy()) {
            context.notes.push(Note::check(
                FILE,
                entry.line,
                format!(
                    "{} answered without signing in: check that its operation does too, and what it shows.",
                    entry.key
                ),
            ));
        }
        found.push(Operation {
            source: entry.key.clone(),
            handler: (class, method),
            name: named,
            verb,
            reads,
            path,
            summary,
            takes,
            answers,
            permissions,
        });
    }
    services(context);
    found
}

/// The path of an operation: its name, without the word that says it reads unless another one has that path.
fn path(named: &str, reads: bool, taken: impl Fn(&str) -> bool) -> String {
    let noun = READS
        .iter()
        .filter(|_| reads)
        .find_map(|start| named.strip_prefix(start))
        .unwrap_or(named);
    let mut path = format!("/{}", name::kebab(noun));
    if taken(&path) {
        path = format!("/{}", name::kebab(named));
    }
    while taken(&path) {
        path.push_str("-2");
    }
    path
}

/// Tells what became of the lists of functions.
fn services(context: &mut Context<'_>) {
    let Some(file) = context.parsed.php.get(FILE) else {
        return;
    };
    for entry in entries(file, "services") {
        context.notes.push(Note::check(
            FILE,
            entry.line,
            format!(
                "The service {:?} was a list of functions with its own tokens: an account of a service has a token with the \
                 permissions it needs.",
                entry.key
            ),
        ));
    }
}

/// The fields of an object; none for anything else.
pub(crate) fn fields(shape: &Shape) -> &[Field] {
    match shape {
        Shape::Object { fields, .. } => fields,
        _ => &[],
    }
}

/// Reads the structures functions describe their values with.
struct Structures<'c, 'p> {
    /// The plugin.
    context: &'c Context<'p>,
    /// What could not be read.
    unread: Vec<String>,
}

impl Structures<'_, '_> {
    /// The structure a method answers.
    fn answered(&mut self, class: &str, method: &str, named: &str) -> Shape {
        let Some((_, function)) = self.context.method(class, method) else {
            self.unread.push(format!("{class}::{method} was not found"));
            return Shape::Any;
        };
        let Some(body) = &function.body else {
            return Shape::Any;
        };
        let mut resolver: Vec<(&str, &Expr)> = Vec::new();
        for statement in body {
            match &statement.kind {
                StmtKind::Expr(Expr {
                    kind: ExprKind::Assign(target, None, value),
                    ..
                }) => {
                    if let ExprKind::Var(variable) = &target.kind {
                        resolver.push((variable, value));
                    }
                }
                StmtKind::Return(answer) => {
                    return answer.as_ref().map_or(Shape::Nothing, |answer| {
                        self.structure(class, &resolver, answer, named).0
                    });
                }
                _ => {}
            }
        }
        Shape::Nothing
    }

    /// A structure, with what whoever wrote it says of it.
    fn structure(
        &mut self,
        class: &str,
        known: &[(&str, &Expr)],
        written: &Expr,
        named: &str,
    ) -> (Shape, Said) {
        match &written.kind {
            ExprKind::Null => (Shape::Nothing, Said::default()),
            ExprKind::Var(variable) => match known.iter().rev().find(|(n, _)| n == variable) {
                Some((_, value)) => self.structure(class, &[], value, named),
                None => self.unknown(written),
            },
            ExprKind::StaticCall(of, method, _) => {
                let of = if of == "self" || of == "static" { class } else { of };
                (self.answered(of, method, named), Said::default())
            }
            ExprKind::New(structure, arguments) => match structure.rsplit('\\').next().unwrap_or(structure) {
                "external_value" => value(arguments),
                "external_multiple_structure" => {
                    let entry = format!("{named}Entry");
                    let of = arguments.first().map_or((Shape::Any, Said::default()), |a| {
                        self.structure(class, known, &a.value, &entry)
                    });
                    let of = Shape::List { of: Box::new(of.0) };
                    (of, said(arguments, 1))
                }
                "external_single_structure" | "external_function_parameters" => {
                    let items = arguments.first().map(|a| match &a.value.kind {
                        ExprKind::Var(variable) => known
                            .iter()
                            .rev()
                            .find(|(n, _)| n == variable)
                            .map_or(&a.value, |(_, value)| *value),
                        _ => &a.value,
                    });
                    let shape = self.object(class, known, items, named);
                    (shape, said(arguments, 1))
                }
                "external_warnings" => {
                    let text = |n: &str| Field {
                        source: n.to_owned(),
                        name: name::snake(n),
                        summary: String::new(),
                        optional: true,
                        default: None,
                        shape: Shape::Text,
                    };
                    let of = Shape::Object {
                        name: "Warning".to_owned(),
                        fields: ["item", "warningcode", "message"].map(text).to_vec(),
                    };
                    (Shape::List { of: Box::new(of) }, Said::default())
                }
                _ => self.unknown(written),
            },
            _ => self.unknown(written),
        }
    }

    /// What is not a structure.
    fn unknown(&mut self, written: &Expr) -> (Shape, Said) {
        self.unread.push(format!(
            "{} is not a fixed structure",
            crate::php::unparse(written)
        ));
        (Shape::Any, Said::default())
    }

    /// An object.
    fn object(&mut self, class: &str, known: &[(&str, &Expr)], items: Option<&Expr>, named: &str) -> Shape {
        let resolver = Resolver::default();
        let Some(Expr {
            kind: ExprKind::Array(items),
            ..
        }) = items
        else {
            if let Some(items) = items {
                return self.unknown(items).0;
            }
            return Shape::Object {
                name: named.to_owned(),
                fields: Vec::new(),
            };
        };
        let mut fields: Vec<Field> = Vec::new();
        for item in items {
            let Some(key) = item.key.as_ref().map(|k| resolver.value(k).show()) else {
                self.unread.push("a field has no name".to_owned());
                continue;
            };
            let inside = format!("{named}{}", name::pascal(&key));
            let (shape, said) = self.structure(class, known, &item.value, &inside);
            let shape = whole(&key, shape);
            let mut field = name::field(&key, shape == Shape::Uuid);
            while fields.iter().any(|f| f.name == field) {
                field.push_str("_2");
            }
            fields.push(Field {
                name: field,
                source: key,
                summary: said.summary,
                optional: said.optional,
                default: said.default,
                shape,
            });
        }
        Shape::Object {
            name: named.to_owned(),
            fields,
        }
    }
}

/// A value.
fn value(arguments: &[Argument]) -> (Shape, Said) {
    let ty = arguments
        .first()
        .map_or_default(|a| Resolver::default().value(&a.value).show());
    let shape = match ty.as_str() {
        "PARAM_INT" | "PARAM_INTEGER" | "PARAM_PERMISSION" => Shape::Integer,
        "PARAM_BOOL" => Shape::Boolean,
        "PARAM_FLOAT" | "PARAM_LOCALISEDFLOAT" => Shape::Decimal,
        _ => Shape::Text,
    };
    (shape, said(arguments, 1))
}

/// What a whole number is by its name: what names a row, an instant or a number.
fn whole(key: &str, shape: Shape) -> Shape {
    if shape != Shape::Integer {
        return shape;
    }
    if key == "id" || name::is_reference(key) {
        Shape::Uuid
    } else if name::is_instant(key) {
        Shape::Timestamp
    } else {
        Shape::Integer
    }
}

/// What a structure says of a value.
#[derive(Debug, Default)]
struct Said {
    /// What it is.
    summary: String,
    /// Whether it may be left out.
    optional: bool,
    /// Its value then.
    default: Option<serde_json::Value>,
}

/// Reads the description, whether it is asked for, the default and whether it may be null, from an argument on.
fn said(arguments: &[Argument], from: usize) -> Said {
    let resolver = Resolver::default();
    let at = |position: usize, called: &str| {
        arguments
            .iter()
            .find(|a| a.name.as_deref() == Some(called))
            .or_else(|| arguments.get(position).filter(|a| a.name.is_none()))
            .map(|a| resolver.value(&a.value))
    };
    let asked = at(from + 1, "required").map_or_default(|v| v.show());
    let null =
        at(from + 3, "allownull").is_some_and(|v| v.show() == "NULL_ALLOWED" || v == Value::Bool(true));
    let default = at(from + 2, "default").filter(|_| asked == "VALUE_DEFAULT");
    Said {
        summary: at(from, "desc")
            .and_then(|v| v.text().map(ToOwned::to_owned))
            .unwrap_or_default(),
        optional: null || matches!(asked.as_str(), "VALUE_OPTIONAL" | "VALUE_DEFAULT"),
        default: default.and_then(|v| match v {
            Value::Bool(b) => Some(b.into()),
            Value::Int(n) => Some(n.into()),
            Value::Text(t) => Some(t.into()),
            _ => None,
        }),
    }
}
