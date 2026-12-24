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

//! From observers to listeners of the events of Kampus.

use super::Context;
use super::declared::entries;
use crate::equivalence::State;
use crate::model::{Listener, Note, name};
use crate::php::Value;

/// The file of the observers.
const FILE: &str = "db/events.php";

/// Reads the observers.
pub(super) fn read(context: &mut Context<'_>) -> Vec<Listener> {
    let Some(file) = context.parsed.php.get(FILE) else {
        return Vec::new();
    };
    let mut found: Vec<Listener> = Vec::new();
    for entry in entries(file, "observers") {
        let Some(event) = entry
            .text("eventname")
            .map(|e| e.trim_start_matches('\\').to_owned())
        else {
            continue;
        };
        let handler = handler(entry.value.get("callback")).unwrap_or_default();
        let short = event.rsplit('\\').next().unwrap_or(&event);
        let own = context.class(&event).is_some();
        let targets: Vec<String> = if own {
            vec![format!(
                "{}.{}",
                context.analysis.plugin.component_now(),
                name::snake(short)
            )]
        } else {
            match context.equivalences.find(&format!("event:{event}")) {
                Some(row) if !row.target.is_empty() => {
                    if row.state != State::Direct {
                        context.notes.push(
                            Note::check(
                                FILE,
                                entry.line,
                                "These are other events now: check that they come at the same moment.",
                            )
                            .of(format!("{event} is {}. {}", row.target, row.note)),
                        );
                    }
                    row.target.split(", ").map(ToOwned::to_owned).collect()
                }
                Some(row) => {
                    context
                        .notes
                        .push(Note::left(FILE, entry.line, "Nothing publishes these.").of(
                            if row.note.is_empty() {
                                event.clone()
                            } else {
                                format!("{event}: {}", row.note)
                            },
                        ));
                    Vec::new()
                }
                None => {
                    context.notes.push(Note::to_do(FILE, entry.line, "These have no known equal: find the event of Kampus that says it, or do it where it happens.").of(format!("{event}, for {handler}")));
                    Vec::new()
                }
            }
        };
        let base = name::snake(handler.rsplit("::").next().unwrap_or(&handler));
        for event in targets {
            let mut unique = base.clone();
            let mut number = 2;
            while found.iter().any(|l| l.name == unique) {
                unique = format!("{base}_{number}");
                number += 1;
            }
            found.push(Listener {
                source: entry
                    .text("eventname")
                    .unwrap_or_default()
                    .trim_start_matches('\\')
                    .to_owned(),
                event,
                name: unique,
                handler: handler.clone(),
            });
        }
    }
    if !found.is_empty() {
        context.notes.push(Note::check(
            FILE,
            0,
            "Listeners run after the change is kept, in the background and perhaps more than once: what they do twice has to be \
             the same as once.",
        ));
    }
    found
}

/// What an observer calls: `class::method` or a function.
fn handler(callback: Option<&Value>) -> Option<String> {
    let text = match callback? {
        Value::Text(text) => text.clone(),
        Value::List(items) => {
            let parts: Vec<&str> = items.iter().filter_map(|(_, v)| v.text()).collect();
            parts.join("::")
        }
        _ => return None,
    };
    Some(text.trim_start_matches('\\').to_owned())
}
