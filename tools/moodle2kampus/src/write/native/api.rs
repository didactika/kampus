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

//! What the API of the plugin takes and answers, as types, and its routes, which only read the request, call the service
//! and write the answer.

use super::Crate;
use crate::model::{Caller, Field, Operation, Shape, Verb, name};
use crate::write::text::{doc, quoted, whole};

/// Writes `src/model/messages.rs` and `src/http`.
pub(super) fn write(files: &mut Crate<'_>) {
    if files.model.operations.is_empty() {
        return;
    }
    messages(files);
    routes(files);
}

/// The type in Rust of a shape, with the way to the types of the messages before the names of objects.
pub(super) fn rust_type(shape: &Shape, way: &str) -> String {
    match shape {
        Shape::Nothing => "()".to_owned(),
        Shape::Uuid => "Uuid".to_owned(),
        Shape::Text => "String".to_owned(),
        Shape::Integer => "i64".to_owned(),
        Shape::Decimal => "Decimal".to_owned(),
        Shape::Boolean => "bool".to_owned(),
        Shape::Timestamp => "Timestamp".to_owned(),
        Shape::List { of } => format!("Vec<{}>", rust_type(of, way)),
        Shape::Object { name, .. } => format!("{way}{name}"),
        Shape::Any => "serde_json::Value".to_owned(),
    }
}

/// Writes `src/model/messages.rs`.
fn messages(files: &mut Crate<'_>) {
    let model = files.model;
    let mut body = String::new();
    let mut written: Vec<String> = Vec::new();
    for operation in &model.operations {
        let takes = format!("What `{}` takes", operation.name);
        object(&operation.takes, &takes, true, &mut body, &mut written);
        let answers = format!("What `{}` answers", operation.name);
        object(&operation.answers, &answers, false, &mut body, &mut written);
    }
    let mut uses = String::new();
    for (import, mark) in [
        ("use kampus_common::Timestamp;\n", "Timestamp"),
        ("use rust_decimal::Decimal;\n", "Decimal"),
        ("use schemars::JsonSchema;\n", "JsonSchema"),
        ("use serde::", "#["),
        ("use uuid::Uuid;\n", "Uuid"),
    ] {
        let written = body
            .lines()
            .any(|line| !line.trim_start().starts_with("///") && line.contains(mark));
        if !written {
            continue;
        }
        if import.ends_with("::") {
            let names: Vec<&str> = ["Deserialize", "Serialize"]
                .into_iter()
                .filter(|n| body.contains(&format!(" {n},")))
                .collect();
            uses.push_str(&format!("use serde::{{{}}};\n", names.join(", ")));
        } else {
            uses.push_str(import);
        }
    }
    files.rust(
        "src/model/messages.rs",
        "What the operations of the plugin take and answer",
        &format!("{uses}\n{}", body.trim_end().to_owned() + "\n"),
    );
    files.rust(
        "src/model/mod.rs",
        "What the plugin is about: the messages of its operations",
        "pub mod messages;\n",
    );
}

/// Writes the type of an object, after those of the objects inside it.
fn object(shape: &Shape, about: &str, read: bool, body: &mut String, written: &mut Vec<String>) {
    match shape {
        Shape::List { of } => object(
            of,
            &format!("One of the entries of: {about}"),
            read,
            body,
            written,
        ),
        Shape::Object { name: named, fields } => {
            if written.contains(named) {
                return;
            }
            written.push(named.clone());
            for field in fields {
                let about = if field.summary.is_empty() {
                    format!("The {} of `{named}`", field.name.replace('_', " "))
                } else {
                    field.summary.clone()
                };
                object(&field.shape, &about, read, body, written);
            }
            let mut defaults = String::new();
            let way = if read { "Deserialize" } else { "Serialize" };
            let entries: String = fields
                .iter()
                .map(|f| entry(named, f, read, &mut defaults))
                .collect();
            body.push_str(&doc(about, 0));
            let flags = fields
                .iter()
                .filter(|f| f.shape == Shape::Boolean && !(f.optional && f.default.is_none()));
            if flags.count() > 3 {
                body.push_str(
                    "#[allow(clippy::struct_excessive_bools, reason = \"the plugin asks for them so\")]\n",
                );
            }
            body.push_str(&format!(
                "#[derive(Debug, Clone, PartialEq, {way}, JsonSchema)]\npub struct {named} {{ {entries} }}\n\n{defaults}"
            ));
        }
        _ => {}
    }
}

/// A field of an object.
fn entry(object: &str, field: &Field, read: bool, defaults: &mut String) -> String {
    let ty = rust_type(&field.shape, "");
    let about = if field.summary.is_empty() {
        name::sentence(&field.name.replace('_', " "))
    } else {
        field.summary.clone()
    };
    let mut text = doc(&about, 4);
    match (&field.default, field.optional, read) {
        (Some(default), _, true) => {
            let function = format!("{}_{}", name::snake(object), field.name);
            let value = match (default, &field.shape) {
                (serde_json::Value::String(text), Shape::Text) if text.is_empty() => {
                    "String::new()".to_owned()
                }
                (serde_json::Value::String(text), Shape::Text) => format!("{}.to_owned()", quoted(text)),
                (serde_json::Value::Number(n), Shape::Integer) => whole(n),
                (serde_json::Value::Number(n), Shape::Boolean) => (n.as_i64() != Some(0)).to_string(),
                (serde_json::Value::Bool(b), Shape::Boolean) => b.to_string(),
                (serde_json::Value::Number(n), Shape::Decimal) => format!("Decimal::from({n})"),
                _ => {
                    text.push_str(&format!("#[serde(default)] pub {}: Option<{ty}>,\n", field.name));
                    return text;
                }
            };
            let signature = if value != "String::new()" && matches!(field.shape, Shape::Text | Shape::Decimal)
            {
                "fn"
            } else {
                "const fn"
            };
            defaults.push_str(&doc(
                &format!("The `{}` of `{object}` when nobody says it", field.name),
                0,
            ));
            defaults.push_str(&format!("{signature} {function}() -> {ty} {{ {value} }}\n\n"));
            text.push_str(&format!(
                "#[serde(default = {})] pub {}: {ty},\n",
                quoted(&function),
                field.name
            ));
        }
        (_, true, true) => text.push_str(&format!("#[serde(default)] pub {}: Option<{ty}>,\n", field.name)),
        (_, true, false) => text.push_str(&format!("pub {}: Option<{ty}>,\n", field.name)),
        _ => text.push_str(&format!("pub {}: {ty},\n", field.name)),
    }
    text
}

/// Writes `src/http/mod.rs`.
fn routes(files: &mut Crate<'_>) {
    let model = files.model;
    let service = &model.identity.service;
    let mut declared = String::new();
    let mut handlers = String::new();
    let mut paths: Vec<(&str, Vec<String>)> = Vec::new();
    for operation in &model.operations {
        let caller = Caller::Operation {
            name: operation.name.clone(),
        };
        let Some(piece) = model.pieces.iter().find(|p| p.caller == caller) else {
            continue;
        };
        declared.push_str(&declaration(operation));
        handlers.push_str(&handler(operation, &piece.name));
        let method = format!(
            "{}({})",
            if operation.verb == Verb::Get {
                "get"
            } else {
                "post"
            },
            operation.name
        );
        match paths.iter_mut().find(|(path, _)| *path == operation.path) {
            Some((_, methods)) => methods.push(method),
            None => paths.push((&operation.path, vec![method])),
        }
    }
    let table: String = paths
        .iter()
        .map(|(path, methods)| format!(".route({}, {})", quoted(path), methods.join(".")))
        .collect();
    let has = |verb: Verb| model.operations.iter().any(|o| o.verb == verb);
    let asks = |verb: Verb| {
        model
            .operations
            .iter()
            .any(|o| o.verb == verb && o.takes != Shape::Nothing)
    };
    let routing: Vec<&str> = [("get", Verb::Get), ("post", Verb::Post)]
        .into_iter()
        .filter(|(_, verb)| has(*verb))
        .map(|(name, _)| name)
        .collect();
    let answers_json = model.operations.iter().any(|o| o.answers != Shape::Nothing);
    let answers_nothing = model.operations.iter().any(|o| o.answers == Shape::Nothing);
    files.rust(
        "src/http/mod.rs",
        &format!(
            "The routes of the plugin, under `/api/v1/{}`",
            model.identity.component
        ),
        &format!(
            "use axum::extract::{{{}State}};\n{}use axum::response::{{IntoResponse, Response}};\nuse \
             axum::routing::{{{}}};\nuse axum::{{Extension, {}Router}};\nuse kampus_common::{{Error, Result}};\nuse \
             kampus_identity::http::Caller;\nuse kampus_module::http::{{ApiResult{}}};\nuse kampus_module::{{Operation, \
             ServiceContext}};\n\nuse crate::{service};\n{}\n/// The operations of the routes, one list per file of \
             routes.\npub const OPERATIONS: &[&[Operation]] = &[ALL];\n\n/// The operations of this plugin.\nconst ALL: \
             &[Operation] = &[{declared}];\n\n/// The routes of this plugin.\npub fn routes(context: &ServiceContext) -> Router \
             {{\n    Router::new(){table}.with_state(Shared {{ service: context.service().ok() }})\n}}\n\n/// What the routes \
             share.\n#[derive(Debug, Clone)]\nstruct Shared {{\n    /// The service.\n    service: \
             Option<{service}>,\n}}\n\nimpl Shared {{\n    /// The service.\n    fn service(&self) -> Result<&{service}> {{\n        \
             self.service.as_ref().ok_or_else(|| Error::internal({}))\n    }}\n}}\n\n{}",
            if asks(Verb::Get) { "Query, " } else { "" },
            if answers_nothing { "use axum::http::StatusCode;\n" } else { "" },
            routing.join(", "),
            if answers_json { "Json, " } else { "" },
            if asks(Verb::Post) { ", Body" } else { "" },
            if model
                .operations
                .iter()
                .any(|o| matches!(o.takes, Shape::Object { .. }) || named(&o.answers))
            {
                "use crate::model::messages;\n"
            } else {
                ""
            },
            quoted(&format!("{}.service_missing", model.identity.component)),
            handlers.trim_end().to_owned() + "\n"
        ),
    );
}

/// Whether a shape has a type of its own.
fn named(shape: &Shape) -> bool {
    match shape {
        Shape::Object { .. } => true,
        Shape::List { of } => named(of),
        _ => false,
    }
}

/// The declaration of an operation.
fn declaration(operation: &Operation) -> String {
    let mut summary = operation.summary.clone();
    let fields = crate::translate::operations::fields(&operation.takes);
    if operation.verb == Verb::Get && !fields.is_empty() {
        let names: Vec<String> = fields.iter().map(|f| format!("`{}`", f.name)).collect();
        summary.push_str(&format!(" (query {})", names.join(", ")));
    }
    let mut text = format!(
        "Operation::{}({}, {})",
        if operation.verb == Verb::Get {
            "get"
        } else {
            "post"
        },
        quoted(&operation.path),
        quoted(&summary)
    );
    if operation.verb == Verb::Post && operation.takes != Shape::Nothing {
        text.push_str(&format!(
            ".body::<{}>()",
            rust_type(&operation.takes, "messages::")
        ));
    }
    if operation.answers == Shape::Nothing {
        text.push_str(".no_content()");
    } else {
        text.push_str(&format!(".returns::<{}>()", qualified(&operation.answers)));
    }
    if operation.reads && operation.verb == Verb::Post {
        text.push_str(".while_viewing()");
    }
    text + ","
}

/// The type of an answer, by its whole name.
fn qualified(shape: &Shape) -> String {
    match shape {
        Shape::Uuid => "uuid::Uuid".to_owned(),
        Shape::Decimal => "rust_decimal::Decimal".to_owned(),
        Shape::Timestamp => "kampus_common::Timestamp".to_owned(),
        Shape::List { of } => format!("Vec<{}>", qualified(of)),
        _ => rust_type(shape, "messages::"),
    }
}

/// The handler of an operation.
fn handler(operation: &Operation, piece: &str) -> String {
    let asks = operation.takes != Shape::Nothing;
    let ty = rust_type(&operation.takes, "messages::");
    let asked = match (asks, operation.verb) {
        (false, _) => String::new(),
        (true, Verb::Get) => format!(", Query(asked): Query<{ty}>"),
        (true, Verb::Post) => format!(", Body(asked): Body<{ty}>"),
    };
    let call = format!(
        "shared.service()?.{piece}(&caller.actor{}).await?",
        if asks { ", &asked" } else { "" }
    );
    let answer = if operation.answers == Shape::Nothing {
        format!("{call};\n    Ok(StatusCode::NO_CONTENT.into_response())")
    } else {
        format!("Ok(Json({call}).into_response())")
    };
    format!(
        "{}async fn {}(State(shared): State<Shared>, Extension(caller): Extension<Caller>{asked}) -> ApiResult<Response> \
         {{\n    {answer}\n}}\n\n",
        doc(&operation.summary, 0),
        operation.name
    )
}
