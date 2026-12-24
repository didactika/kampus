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

//! The analysis as text, for whoever reads it in a terminal.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::{Analysis, Role, TargetState};
use crate::equivalence::State;

/// How many places of each use the text shows.
const PLACES: usize = 3;

/// The analysis as text.
#[must_use]
pub fn render(analysis: &Analysis) -> String {
    let mut text = String::new();
    let _ = write_plugin(&mut text, analysis);
    let _ = write_files(&mut text, analysis);
    let _ = write_uses(&mut text, analysis);
    text
}

/// What the plugin says of itself.
fn write_plugin(out: &mut String, analysis: &Analysis) -> std::fmt::Result {
    let plugin = &analysis.plugin;
    writeln!(
        out,
        "{}{}",
        plugin.component,
        plugin.title.as_ref().map_or_default(|t| format!(" ({t})"))
    )?;
    let mut line = |name: &str, value: Option<String>| match value {
        Some(value) if !value.is_empty() => writeln!(out, "  {name:<14}{value}"),
        _ => Ok(()),
    };
    let target = &plugin.kind.target;
    line(
        "becomes",
        Some(format!(
            "a plugin of type {}{}",
            target.kind,
            if target.state == TargetState::AsLocal {
                format!(". {}", target.note)
            } else {
                String::new()
            }
        )),
    )?;
    line(
        "version",
        plugin.version.map(|v| {
            format!(
                "{v}{}",
                plugin.release.as_ref().map_or_default(|r| format!(" ({r})"))
            )
        }),
    )?;
    line("requires", plugin.requires.clone())?;
    line(
        "supported",
        plugin.supported.map(|(from, to)| format!("{from} to {to}")),
    )?;
    line("maturity", plugin.maturity.map(ToOwned::to_owned))?;
    line("licence", plugin.license.clone())?;
    line(
        "needs",
        Some(
            plugin
                .dependencies
                .iter()
                .map(|d| d.component.clone())
                .collect::<Vec<_>>()
                .join(", "),
        ),
    )
}

/// The files, by what they are for.
fn write_files(out: &mut String, analysis: &Analysis) -> std::fmt::Result {
    let mut roles: BTreeMap<Role, (usize, usize)> = BTreeMap::new();
    for file in &analysis.files {
        let entry = roles.entry(file.role).or_default();
        entry.0 += 1;
        entry.1 += file.lines;
    }
    writeln!(out, "\nFiles: {}", analysis.files.len())?;
    for (role, (files, lines)) in roles {
        let role = format!("{role:?}").to_lowercase();
        writeln!(out, "  {role:<14}{files:>5} files {lines:>8} lines")?;
    }
    for file in analysis.files.iter().filter(|f| !f.broken_lines.is_empty()) {
        writeln!(out, "  not understood: {} at {:?}", file.path, file.broken_lines)?;
    }
    for skipped in &analysis.skipped {
        writeln!(out, "  left out: {skipped}")?;
    }
    writeln!(
        out,
        "\nFunctions: {}, classes: {}, methods: {}",
        analysis.functions.len(),
        analysis.classes.len(),
        analysis.classes.iter().map(|c| c.methods.len()).sum::<usize>()
    )
}

/// What it uses of the platform, by the work it leaves.
fn write_uses(out: &mut String, analysis: &Analysis) -> std::fmt::Result {
    for state in State::ALL {
        let uses: Vec<_> = analysis.uses.iter().filter(|u| u.state == state).collect();
        if uses.is_empty() {
            continue;
        }
        writeln!(out, "\n{} ({})", state.as_str(), uses.len())?;
        for one in uses {
            let places: Vec<String> = one
                .places
                .iter()
                .take(PLACES)
                .map(|p| format!("{}:{}", p.file, p.line))
                .collect();
            let target = if one.known {
                one.target.as_str()
            } else {
                "not in the table"
            };
            writeln!(
                out,
                "  {:<48} x{:<4} {:<44} {}{}",
                one.api,
                one.places.len(),
                target,
                places.join(", "),
                if one.places.len() > PLACES { ", …" } else { "" }
            )?;
        }
    }
    Ok(())
}
