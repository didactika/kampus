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

//! The pieces of logic of a plugin: the function of each operation, job and listener, and the rest of its own code.

use super::Context;
use crate::analysis::Role;
use crate::model::{Caller, Job, Listener, Logic, Operation, Piece, name};
use crate::php::{ClassKind, Function};

/// The names the service keeps for what it asks Kampus for.
const TAKEN: &[&str] = &[
    "access",
    "cache",
    "clock",
    "clone",
    "course_scope",
    "courses",
    "db",
    "enter",
    "erase",
    "forget",
    "held",
    "keep",
    "kept",
    "may",
    "new",
    "notify",
    "now",
    "platform",
    "publish",
    "publish_in",
    "require",
    "setting",
    "setting_number",
    "setting_on",
    "setting_text",
    "table",
    "takes_part",
    "tell",
];

/// Names the piece each declaration calls.
pub(super) fn read(
    context: &Context<'_>,
    operations: &[Operation],
    jobs: &[Job],
    listeners: &[Listener],
) -> Vec<Piece> {
    let mut found: Vec<Piece> = Vec::new();
    for operation in operations {
        let (class, method) = &operation.handler;
        add(
            context,
            &mut found,
            Wanted {
                class,
                method,
                module: "operations",
                name: operation.name.clone(),
                summary: operation.summary.clone(),
                caller: Caller::Operation {
                    name: operation.name.clone(),
                },
            },
        );
    }
    for job in jobs {
        add(
            context,
            &mut found,
            Wanted {
                class: &job.source,
                method: "execute",
                module: "jobs",
                name: job.name.clone(),
                summary: job.summary.clone(),
                caller: Caller::Job {
                    name: job.name.clone(),
                },
            },
        );
    }
    for listener in listeners {
        if found
            .iter()
            .any(|p| p.source == listener.handler && p.caller == Caller::Listener)
        {
            continue;
        }
        let (class, method) = listener
            .handler
            .rsplit_once("::")
            .unwrap_or(("", listener.handler.as_str()));
        let summary = context
            .method(class, method)
            .and_then(|(_, m)| m.doc.as_ref())
            .map_or_default(|d| d.first_sentence().trim_end_matches('.').to_owned());
        add(
            context,
            &mut found,
            Wanted {
                class,
                method,
                module: "listeners",
                name: name::snake(method),
                summary: if summary.is_empty() {
                    format!("What is done after {}", listener.event)
                } else {
                    summary
                },
                caller: Caller::Listener,
            },
        );
    }
    code(context, &mut found);
    found
}

/// Names the pieces nothing declares: the functions and the methods of the code of the plugin that the platform does not
/// call by its name.
fn code(context: &Context<'_>, found: &mut Vec<Piece>) {
    let analysis = context.analysis;
    let is_logic = |path: &str| {
        analysis
            .files
            .iter()
            .any(|f| f.path == path && f.role == Role::Logic)
    };
    let prefixes = analysis.plugin.function_prefixes();
    for (path, file) in context.parsed.php.iter().filter(|(path, _)| is_logic(path)) {
        for function in &file.functions {
            let called = analysis
                .functions
                .iter()
                .any(|f| f.file == *path && f.name == function.name && f.callback.is_some());
            if called || found.iter().any(|p| p.source == function.name) {
                continue;
            }
            let short = prefixes
                .iter()
                .find_map(|p| function.name.strip_prefix(p.as_str()))
                .unwrap_or(&function.name);
            let module = module_of_file(path);
            add(context, found, own("", function, &module, short));
        }
        for class in &file.classes {
            let foreign = class.extends.as_ref().is_some_and(|e| context.class(e).is_none());
            if class.kind != ClassKind::Class || foreign {
                continue;
            }
            let module = module(&class.name);
            for method in &class.methods {
                let source = format!("{}::{}", class.full_name, method.name);
                let is_magic = method.name.starts_with("__");
                if method.is_abstract
                    || is_magic
                    || found.iter().any(|p| p.source.eq_ignore_ascii_case(&source))
                {
                    continue;
                }
                add(
                    context,
                    found,
                    own(&class.full_name, method, &module, &method.name),
                );
            }
        }
    }
}

/// A piece of the code of the plugin.
fn own<'w>(class: &'w str, function: &'w Function, module: &'w str, named: &str) -> Wanted<'w> {
    let summary = function
        .doc
        .as_ref()
        .map_or_default(|d| d.first_sentence().trim_end_matches('.').to_owned());
    let named = name::snake(named);
    Wanted {
        class,
        method: &function.name,
        module,
        summary: if summary.is_empty() {
            name::sentence(&named.replace('_', " "))
        } else {
            summary
        },
        name: named,
        caller: Caller::Plugin,
    }
}

/// The file of the service for the functions of a file: its name without the word that says it is a library.
fn module_of_file(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.split('.').next().unwrap_or(file);
    let stem = match stem {
        "lib" | "locallib" => "library",
        other => other.strip_suffix("lib").unwrap_or(other).trim_end_matches('_'),
    };
    module(stem)
}

/// The file of the service with a name, which is not one of those that are there already.
fn module(named: &str) -> String {
    let named = name::free(name::snake(named));
    if matches!(named.as_str(), "operations" | "jobs" | "listeners" | "service") {
        named + "_code"
    } else {
        named
    }
}

/// The name of the piece a listener calls.
pub(crate) fn of_listener<'m>(pieces: &'m [Piece], listener: &Listener) -> Option<&'m Piece> {
    pieces
        .iter()
        .find(|p| p.source == listener.handler && p.caller == Caller::Listener)
}

/// A piece somebody asks for.
struct Wanted<'w> {
    /// Its class; empty for a function.
    class: &'w str,
    /// Its method or function.
    method: &'w str,
    /// The file that holds it.
    module: &'w str,
    /// Its name.
    name: String,
    /// What it does.
    summary: String,
    /// What calls it.
    caller: Caller,
}

/// Adds a piece with a name of its own.
fn add(context: &Context<'_>, found: &mut Vec<Piece>, wanted: Wanted<'_>) {
    let mut name = name::free(wanted.name);
    let before = match wanted.module {
        "operations" => "operation",
        "jobs" => "job",
        "listeners" => "listener",
        other => other,
    };
    while TAKEN.contains(&name.as_str()) || found.iter().any(|p| p.name == name) {
        name = format!("{before}_{name}");
    }
    let place = context
        .method(wanted.class, wanted.method)
        .map(|(file, method)| (file.to_owned(), method.span.line))
        .or_else(|| {
            context.parsed.php.iter().find_map(|(path, file)| {
                file.functions
                    .iter()
                    .find(|f| f.name == wanted.method)
                    .map(|f| (path.clone(), f.span.line))
            })
        });
    let (file, line) = place.unwrap_or_default();
    found.push(Piece {
        source: if wanted.class.is_empty() {
            wanted.method.to_owned()
        } else {
            format!("{}::{}", wanted.class, wanted.method)
        },
        file,
        line,
        module: wanted.module.to_owned(),
        name,
        summary: wanted.summary,
        caller: wanted.caller,
        logic: Logic::default(),
    });
}
