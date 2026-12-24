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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! The rules of what a type keeps of its own: its tables go with the course module, what is in them is copied, taken out
//! and brought in with it, and what people did in it starts again with it and has a privacy handler.

use std::collections::BTreeSet;

use kampus_db::schema::{Change, OnDelete, Table};
use kampus_module::{ActivityTypeDeclaration, Module, feature};

/// The tables a plugin makes.
fn tables(plugin: &Module) -> impl Iterator<Item = &'static Table> {
    plugin
        .steps
        .iter()
        .flat_map(|step| step.changes)
        .filter_map(|change| match change {
            Change::CreateTable(table) => Some(table),
            _ => None,
        })
}

/// Whether a table points to a table of another module.
fn points_to(table: &Table, module: &str, other: &str) -> bool {
    table
        .foreign_keys
        .iter()
        .any(|key| key.module == Some(module) && key.table == other)
}

/// The names of the tables that keep what people did: those that name an account, and those that belong to one of them.
fn of_people(plugin: &Module) -> BTreeSet<&'static str> {
    let mut found: BTreeSet<_> = tables(plugin)
        .filter(|table| points_to(table, "identity", "account"))
        .map(|table| table.name)
        .collect();
    loop {
        let before = found.len();
        let more: Vec<_> = tables(plugin)
            .filter(|table| {
                table
                    .foreign_keys
                    .iter()
                    .any(|key| key.module.is_none() && found.contains(key.table))
            })
            .map(|table| table.name)
            .collect();
        found.extend(more);
        if found.len() == before {
            return found;
        }
    }
}

/// What is wrong with how a type keeps what is its own.
pub(super) fn problems(plugin: &Module, activity: &ActivityTypeDeclaration) -> Vec<String> {
    let mut problems = Vec::new();
    let of_people = of_people(plugin);
    for table in tables(plugin) {
        let left = table.foreign_keys.iter().any(|key| {
            key.module == Some("activities")
                && key.table == "course_module"
                && key.on_delete != OnDelete::Cascade
        });
        if left {
            problems.push(format!(
                "the table {} of {} does not go with its course module",
                table.name, plugin.name
            ));
        }
    }
    if tables(plugin).next().is_some() {
        let hooks = &activity.hooks;
        let missing = [
            (
                "copied",
                activity.has(feature::COPY)
                    && hooks.copied.is_none()
                    && tables(plugin).any(|table| !of_people.contains(table.name)),
            ),
            ("taken out", hooks.export.is_none()),
            ("brought in", hooks.import.is_none()),
        ];
        for (what, _) in missing.iter().filter(|(_, missing)| *missing) {
            problems.push(format!(
                "what {} keeps in its tables is not {what} with a course module",
                activity.code
            ));
        }
    }
    if !of_people.is_empty() {
        if activity.hooks.reset.is_none() {
            problems.push(format!(
                "what people did in {} stays when a course module starts again",
                activity.code
            ));
        }
        if activity.hooks.people.is_none() {
            problems.push(format!(
                "what people did in {} does not go with them when a course module is taken out",
                activity.code
            ));
        }
        if plugin.privacy_handlers.is_empty() {
            problems.push(format!(
                "{} keeps something of people and has no privacy handler",
                plugin.name
            ));
        }
    }
    for area in plugin.file_areas.iter().filter(|area| area.owner.is_none()) {
        problems.push(format!("{} does not say what owns its files", area.code));
    }
    problems
}
