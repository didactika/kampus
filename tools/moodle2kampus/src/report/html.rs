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

//! The report as a page that needs nothing else: its styles and its few lines of script are inside it, every text of the
//! plugin is written as text, and it reads the same without the script.

use std::fmt::Write as _;

use super::markdown::hours;
use super::{Brief, Progress, Report, WRITTEN};
use crate::model::{LogicState, Note};

/// The styles of the page.
const STYLE: &str = include_str!("page.css");

/// The script of the page: it shows the files of one state.
const SCRIPT: &str = include_str!("page.js");

/// How many places of each thing show before the rest.
const PLACES: usize = 3;

/// The report as a page.
#[must_use]
pub fn render(report: &Report) -> String {
    let mut page = String::new();
    let _ = write_page(&mut page, report);
    page
}

/// A text inside HTML.
fn safe(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The whole page.
fn write_page(out: &mut String, report: &Report) -> std::fmt::Result {
    let (plugin, estimate) = (&report.plugin, &report.estimate);
    write!(
        out,
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" \
         content=\"width=device-width, initial-scale=1\">\n<meta http-equiv=\"Content-Security-Policy\" \
         content=\"default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'\">\n<title>{} · \
         conversion</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n<main>\n",
        safe(&plugin.component)
    )?;
    write!(
        out,
        "<header>\n<h1>{}</h1>\n<p class=\"lead\">{}.</p>\n<p class=\"quiet\">Converted on {} from <code>{}</code> {} as {} {} \
         plugin of the type {}. Licence: {}.</p>\n</header>\n",
        safe(&plugin.component),
        safe(plugin.summary.trim_end_matches('.')),
        safe(&plugin.date),
        safe(&plugin.source),
        safe(&plugin.source_version),
        if plugin.form == "native" { "a" } else { "an" },
        plugin.form,
        plugin.kind,
        safe(&plugin.license)
    )?;
    brief(out, &report.brief)?;
    write!(
        out,
        "<section class=\"summary\" aria-label=\"How far it is\">\n<div class=\"done\">\n<p class=\"figure\">{0} %</p>\n<p>of the \
         work is done</p>\n<progress max=\"100\" value=\"{0}\">{0} %</progress>\n</div>\n<div>\n<p class=\"figure\">{1}–{2} \
         h</p>\n<p>of a person are left, more or less</p>\n</div>\n<div>\n<p class=\"figure\">{3} of {4}</p>\n<p>functions are \
         written</p>\n</div>\n</section>\n",
        estimate.done, estimate.hours_from, estimate.hours_to, estimate.functions_written, estimate.functions
    )?;
    if !estimate.left.is_empty() {
        out.push_str("<section>\n<h2>What is left</h2>\n");
        table(out, &["What", "How many", "Hours"], |out| {
            for part in &estimate.left {
                row(
                    out,
                    &[part.what.to_owned(), part.count.to_string(), hours(part.minutes)],
                    None,
                )?;
            }
            Ok(())
        })?;
        out.push_str("</section>\n");
    }
    notes(out, "To do", &report.to_do, true)?;
    platform(out, report)?;
    functions(out, report)?;
    files(out, report)?;
    notes(out, "To check", &report.to_check, false)?;
    notes(out, "Left out", &report.left_out, false)?;
    write!(out, "</main>\n<script>\n{SCRIPT}</script>\n</body>\n</html>\n")
}

/// The conversion in a few sentences.
fn brief(out: &mut String, brief: &Brief) -> std::fmt::Result {
    write!(
        out,
        "<section>\n<p class=\"verdict\">{}</p>\n<div class=\"brief\">\n",
        safe(&brief.verdict)
    )?;
    for (title, items, none) in [
        ("What is ready", &brief.ready, "Only who the plugin is."),
        ("What people lose", &brief.lost, "Nothing that is known."),
        ("What a developer has to do", &brief.developer, "Nothing."),
    ] {
        write!(out, "<div>\n<h2>{title}</h2>\n")?;
        if items.is_empty() {
            writeln!(out, "<p>{none}</p>")?;
        } else {
            out.push_str("<ul>\n");
            for item in items {
                writeln!(out, "<li>{}</li>", safe(item))?;
            }
            out.push_str("</ul>\n");
        }
        out.push_str("</div>\n");
    }
    out.push_str("</div>\n</section>\n");
    Ok(())
}

/// A table with its head.
fn table(
    out: &mut String,
    head: &[&str],
    rows: impl FnOnce(&mut String) -> std::fmt::Result,
) -> std::fmt::Result {
    out.push_str("<div class=\"scroll\">\n<table>\n<thead><tr>");
    for cell in head {
        write!(out, "<th scope=\"col\">{cell}</th>")?;
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    rows(out)?;
    out.push_str("</tbody>\n</table>\n</div>\n");
    Ok(())
}

/// A row, whose cells are HTML already.
fn row(out: &mut String, cells: &[String], state: Option<&str>) -> std::fmt::Result {
    match state {
        Some(state) => write!(out, "<tr data-state=\"{state}\">")?,
        None => out.push_str("<tr>"),
    }
    for cell in cells {
        write!(out, "<td>{cell}</td>")?;
    }
    out.push_str("</tr>\n");
    Ok(())
}

/// A state, as a label.
fn label(code: &str, text: &str) -> String {
    format!("<span class=\"state {code}\">{text}</span>")
}

/// A group of notes, open or folded.
fn notes(out: &mut String, title: &str, notes: &[Note], open: bool) -> std::fmt::Result {
    if notes.is_empty() {
        return Ok(());
    }
    writeln!(
        out,
        "<details{}>\n<summary><h2>{title}</h2> <span class=\"count\">{}</span></summary>\n<ul class=\"notes\">",
        if open { " open" } else { "" },
        notes.len()
    )?;
    for note in notes {
        let place = if note.line == 0 || note.list.iter().any(|i| i.line > 0) {
            note.file.clone()
        } else {
            format!("{}:{}", note.file, note.line)
        };
        write!(
            out,
            "<li><code>{}</code><p>{}</p>",
            safe(&place),
            safe(&note.text)
        )?;
        if !note.list.is_empty() {
            out.push_str("<ul>");
            for item in &note.list {
                let line = if item.line == 0 {
                    String::new()
                } else {
                    format!("<span class=\"quiet\">line {}</span> ", item.line)
                };
                write!(out, "<li>{line}<code>{}</code></li>", safe(&item.text))?;
            }
            out.push_str("</ul>");
        }
        out.push_str("</li>\n");
    }
    out.push_str("</ul>\n</details>\n");
    Ok(())
}

/// What the plugin uses of the platform.
fn platform(out: &mut String, report: &Report) -> std::fmt::Result {
    if report.platform.is_empty() {
        return Ok(());
    }
    writeln!(
        out,
        "<details open>\n<summary><h2>What the platform did for it</h2> <span class=\"count\">{}</span></summary>",
        report.platform.len()
    )?;
    table(
        out,
        &["It used", "In Kampus", "State", "Where", "What to know"],
        |out| {
            for api in &report.platform {
                let mut places: Vec<String> = api
                    .places
                    .iter()
                    .take(PLACES)
                    .map(|p| format!("<code>{}</code>", safe(p)))
                    .collect();
                if api.places.len() > PLACES {
                    places.push(format!("and {} more", api.places.len() - PLACES));
                }
                let target = if api.target.is_empty() {
                    String::new()
                } else {
                    format!("<code>{}</code>", safe(&api.target))
                };
                row(
                    out,
                    &[
                        format!("<code>{}</code>", safe(&api.source)),
                        target,
                        label(api.state, api.state),
                        places.join("<br>"),
                        safe(&api.note),
                    ],
                    None,
                )?;
            }
            Ok(())
        },
    )?;
    out.push_str("</details>\n");
    Ok(())
}

/// The functions.
fn functions(out: &mut String, report: &Report) -> std::fmt::Result {
    if report.functions.is_empty() {
        return Ok(());
    }
    writeln!(
        out,
        "<details>\n<summary><h2>Functions</h2> <span class=\"count\">{}</span></summary>\n<p>{WRITTEN}</p>",
        report.functions.len()
    )?;
    table(out, &["It was", "Where", "It is", "State"], |out| {
        for function in &report.functions {
            row(
                out,
                &[
                    format!("<code>{}</code>", safe(&function.source)),
                    format!("<code>{}</code>", safe(&function.place)),
                    format!(
                        "<code>{}</code><br><code>{}</code>",
                        safe(&function.name),
                        safe(&function.file)
                    ),
                    match function.state {
                        LogicState::Written => label("converted", "Written"),
                        LogicState::Partly => label("partly", "Begun") + ": " + &safe(&function.why),
                        LogicState::Waiting => label("left", "To write") + ": " + &safe(&function.why),
                    },
                ],
                None,
            )?;
        }
        Ok(())
    })?;
    out.push_str("</details>\n");
    Ok(())
}

/// The files, with what shows those of one state.
fn files(out: &mut String, report: &Report) -> std::fmt::Result {
    writeln!(
        out,
        "<section>\n<h2>Files <span class=\"count\">{}</span></h2>\n<div class=\"filters\" role=\"group\" aria-label=\"State of the \
         files\" hidden>\n<button type=\"button\" data-show=\"\" aria-pressed=\"true\">All</button>",
        report.files.len()
    )?;
    for state in Progress::ALL {
        let count = report.estimate.files.get(state.code()).copied().unwrap_or(0);
        if count > 0 {
            writeln!(
                out,
                "<button type=\"button\" data-show=\"{}\" aria-pressed=\"false\">{} ({count})</button>",
                state.code(),
                state.label()
            )?;
        }
    }
    out.push_str("</div>\n");
    table(out, &["File", "State", "Now in", "What to know"], |out| {
        for file in &report.files {
            let into: Vec<String> = file
                .into
                .iter()
                .map(|p| format!("<code>{}</code>", safe(p)))
                .collect();
            row(
                out,
                &[
                    format!("<code>{}</code>", safe(&file.path)),
                    label(file.state.code(), file.state.label()),
                    into.join("<br>"),
                    safe(&file.about),
                ],
                Some(file.state.code()),
            )?;
        }
        Ok(())
    })?;
    out.push_str("</section>\n");
    Ok(())
}
