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

//! The pieces of logic that what is declared calls: the function of each operation, job and listener.

use super::Context;
use crate::model::{Caller, Job, Listener, Operation, Piece, name};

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
    found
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
    while found.iter().any(|p| p.name == name) {
        name = format!("{}_{name}", wanted.module.trim_end_matches('s'));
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
    });
}
