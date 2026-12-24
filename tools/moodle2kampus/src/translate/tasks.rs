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

//! From tasks to jobs with their schedules.

use super::declared::entries;
use super::{Context, apart, named_text, texts::Texts};
use crate::model::{Job, Note, name};
use crate::php::Value;

/// The file of the scheduled tasks.
const FILE: &str = "db/tasks.php";

/// The classes a task that runs once extends.
const ONCE: &[&str] = &["core\\task\\adhoc_task"];

/// The parts of a schedule in their order, with the first value and how many are chosen from when it was at random: the
/// night for the hours, and a day every month has.
const PARTS: [(&str, usize, usize); 5] = [
    ("minute", 0, 60),
    ("hour", 0, 6),
    ("day", 1, 28),
    ("month", 1, 12),
    ("dayofweek", 0, 7),
];

/// Reads the tasks.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts) -> Vec<Job> {
    let mut jobs: Vec<Job> = Vec::new();
    if let Some(file) = context.parsed.php.get(FILE) {
        for entry in entries(file, "tasks") {
            let class = entry
                .text("classname")
                .unwrap_or(&entry.key)
                .trim_start_matches('\\')
                .to_owned();
            let mut job = job(context, texts, &class, &jobs);
            let seed: usize = class.bytes().map(usize::from).sum();
            let mut chosen = false;
            let rule = PARTS
                .map(|(name, first, many)| {
                    let written = entry
                        .value
                        .get(name)
                        .map_or_else(|| "*".to_owned(), Value::show)
                        .replace(' ', "");
                    if written == "R" {
                        chosen = true;
                        (first + seed % many).to_string()
                    } else {
                        written
                    }
                })
                .join(" ");
            if chosen {
                context.notes.push(
                    Note::check(
                        FILE,
                        entry.line,
                        "These ran at a time chosen at random, and have one now.",
                    )
                    .of(format!("{class}: {rule}")),
                );
            }
            context.notes.push(
                Note::check(
                    FILE,
                    entry.line,
                    "These run in UTC, and not in the time zone of the server.",
                )
                .of(format!("{class}: {rule}")),
            );
            if entry.value.get("disabled").is_some_and(Value::truthy) {
                context.notes.push(
                    Note::check(
                        FILE,
                        entry.line,
                        "These were off until somebody turned them on, so their jobs have no schedule.",
                    )
                    .of(class.clone()),
                );
            } else {
                job.schedule = Some(rule);
            }
            jobs.push(job);
        }
    }
    let once: Vec<String> = context
        .analysis
        .classes
        .iter()
        .filter(|c| c.extends.as_deref().is_some_and(|e| ONCE.contains(&e)))
        .map(|c| c.name.clone())
        .collect();
    for class in once {
        let job = job(context, texts, &class, &jobs);
        jobs.push(job);
    }
    jobs
}

/// A job from the class of its task.
fn job(context: &Context<'_>, texts: &mut Texts, class: &str, jobs: &[Job]) -> Job {
    let short = class.rsplit('\\').next().unwrap_or(class);
    let taken = |name: &str| jobs.iter().any(|j| j.name == name);
    let name = apart(name::snake(short.trim_end_matches("_task")), class, taken);
    let (key, text) = named_text(context, texts, class, "get_name");
    let summary = text.unwrap_or_else(|| context.summary_of(class));
    texts.name(&key.unwrap_or_default(), &format!("{name}.job"), &summary);
    Job {
        source: class.to_owned(),
        name,
        summary,
        schedule: None,
    }
}
