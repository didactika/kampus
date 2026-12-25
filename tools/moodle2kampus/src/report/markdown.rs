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

//! The report as Markdown, for a pull request or a task.

use std::fmt::Write as _;

use super::{Progress, Report, WRITTEN};
use crate::model::{LogicState, Note};

/// How many places of each thing the text says.
const PLACES: usize = 3;

/// The report as Markdown.
#[must_use]
pub fn render(report: &Report) -> String {
    let mut text = String::new();
    let _ = summary(&mut text, report);
    let _ = detail(&mut text, report);
    let _ = notes(&mut text, "To do", &report.to_do, true);
    let _ = platform(&mut text, report);
    let _ = functions(&mut text, report);
    let _ = files(&mut text, report);
    let _ = notes(&mut text, "To check", &report.to_check, true);
    let _ = notes(&mut text, "Left out", &report.left_out, false);
    text.trim_end().to_owned() + "\n"
}

/// What the plugin was and is, and how far it is.
fn summary(out: &mut String, report: &Report) -> std::fmt::Result {
    let plugin = &report.plugin;
    writeln!(out, "# {}\n", plugin.component)?;
    writeln!(out, "{}.\n", plugin.summary.trim_end_matches('.'))?;
    writeln!(
        out,
        "Converted on {} from `{}` {} as {} {} plugin of the type {}. Licence: {}.\n",
        plugin.date,
        plugin.source,
        plugin.source_version,
        if plugin.form == "native" { "a" } else { "an" },
        plugin.form,
        plugin.kind,
        plugin.license
    )?;
    let brief = &report.brief;
    writeln!(out, "**{}**\n", brief.verdict)?;
    for (title, items, none) in [
        ("What is ready", &brief.ready, "Only who the plugin is."),
        ("What people lose", &brief.lost, "Nothing that is known."),
        ("What a developer has to do", &brief.developer, "Nothing."),
    ] {
        writeln!(out, "### {title}\n")?;
        if items.is_empty() {
            writeln!(out, "{none}")?;
        }
        for item in items {
            writeln!(out, "- {item}")?;
        }
        writeln!(out)?;
    }
    Ok(())
}

/// The numbers behind it.
fn detail(out: &mut String, report: &Report) -> std::fmt::Result {
    let estimate = &report.estimate;
    writeln!(out, "## In detail\n")?;
    if !estimate.left.is_empty() {
        writeln!(out, "| What is left | How many | Hours |\n| --- | ---: | ---: |")?;
        for part in &estimate.left {
            writeln!(
                out,
                "| {} | {} | {} |",
                part.what,
                part.count,
                hours(part.minutes)
            )?;
        }
        writeln!(out)?;
    }
    writeln!(out, "| Files | How many |\n| --- | ---: |")?;
    for state in Progress::ALL {
        let count = estimate.files.get(state.code()).unwrap_or(&0);
        writeln!(out, "| {} | {count} |", state.label())?;
    }
    writeln!(out)
}

/// Some minutes as hours, with half an hour at least.
pub(super) fn hours(minutes: usize) -> String {
    let halves = (minutes + 15) / 30;
    match (halves / 2, halves % 2) {
        (0, _) => "½".to_owned(),
        (whole, 0) => whole.to_string(),
        (whole, _) => format!("{whole}½"),
    }
}

/// The place of a note.
fn place(note: &Note) -> String {
    if note.line == 0 || note.list.iter().any(|i| i.line > 0) {
        format!("`{}`", note.file)
    } else {
        format!("`{}:{}`", note.file, note.line)
    }
}

/// Some notes, as things to cross out or as a list.
fn notes(out: &mut String, title: &str, notes: &[Note], crossed: bool) -> std::fmt::Result {
    if notes.is_empty() {
        return Ok(());
    }
    writeln!(out, "## {title}\n")?;
    let mark = if crossed { "- [ ]" } else { "-" };
    for note in notes {
        writeln!(out, "{mark} {}: {}", place(note), one_line(&note.text))?;
        for item in &note.list {
            let line = if item.line == 0 {
                String::new()
            } else {
                format!("line {}: ", item.line)
            };
            writeln!(out, "  - {line}{}", one_line(&item.text))?;
        }
    }
    writeln!(out)
}

/// A text on one line.
fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "\\|")
}

/// What the plugin uses of the platform.
fn platform(out: &mut String, report: &Report) -> std::fmt::Result {
    let asked: Vec<_> = report.platform.iter().filter(|a| a.state != "adapted").collect();
    if asked.is_empty() {
        return Ok(());
    }
    writeln!(out, "## What the platform did for it\n")?;
    writeln!(
        out,
        "| It used | In Kampus | State | Where | What to know |\n| --- | --- | --- | --- | --- |"
    )?;
    for api in asked {
        let mut places: Vec<String> = api.places.iter().take(PLACES).map(|p| format!("`{p}`")).collect();
        if api.places.len() > PLACES {
            places.push(format!("and {} more", api.places.len() - PLACES));
        }
        let target = if api.target.is_empty() {
            String::new()
        } else {
            format!("`{}`", one_line(&api.target))
        };
        writeln!(
            out,
            "| `{}` | {target} | {} | {} | {} |",
            one_line(&api.source),
            api.state,
            places.join(", "),
            one_line(&api.note)
        )?;
    }
    writeln!(out)
}

/// The functions.
fn functions(out: &mut String, report: &Report) -> std::fmt::Result {
    if report.functions.is_empty() {
        return Ok(());
    }
    writeln!(out, "## Functions\n\n{WRITTEN}\n")?;
    writeln!(out, "| It was | It is | State |\n| --- | --- | --- |")?;
    for function in &report.functions {
        writeln!(
            out,
            "| `{}` (`{}`) | `{}` in `{}` | {} |",
            function.source,
            function.place,
            function.name,
            function.file,
            match function.state {
                LogicState::Written => "written".to_owned(),
                LogicState::Partly => format!("begun: {}", function.why),
                LogicState::Waiting => format!("to write: {}", function.why),
            }
        )?;
    }
    writeln!(out)
}

/// The files.
fn files(out: &mut String, report: &Report) -> std::fmt::Result {
    writeln!(out, "## Files\n")?;
    writeln!(
        out,
        "| File | State | Now in | What to know |\n| --- | --- | --- | --- |"
    )?;
    for file in &report.files {
        let into: Vec<String> = file.into.iter().map(|p| format!("`{p}`")).collect();
        writeln!(
            out,
            "| `{}` | {} | {} | {} |",
            file.path,
            file.state.label(),
            into.join(", "),
            one_line(&file.about)
        )?;
    }
    writeln!(out)
}
