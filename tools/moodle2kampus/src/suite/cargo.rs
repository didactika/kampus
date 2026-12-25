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

//! What Cargo says of the plugins it builds and tests.

use std::collections::{BTreeMap, BTreeSet};

use super::campus::PLUGINS;

/// The packages that do not build.
pub(super) fn broken(output: &str) -> BTreeSet<String> {
    output
        .lines()
        .filter_map(|line| line.split_once("could not compile `"))
        .filter_map(|(_, rest)| rest.split('`').next())
        .map(str::to_owned)
        .collect()
}

/// What the compiler or the linter tells of each plugin: each place once.
pub(super) fn places(output: &str) -> BTreeMap<String, Vec<String>> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in output.lines() {
        let line = line.trim_start_matches("./");
        let Some(rest) = line.strip_prefix(PLUGINS).and_then(|rest| rest.strip_prefix('/')) else {
            continue;
        };
        let tells = [": warning", ": error"].iter().any(|level| rest.contains(level));
        if let (true, Some((plugin, place))) = (tells, rest.split_once('/')) {
            let told = found.entry(plugin.to_owned()).or_default();
            if !told.iter().any(|t| t == place) {
                told.push(place.to_owned());
            }
        }
    }
    found
}

/// Whether each test passed, by its name.
pub(super) fn tests(output: &str) -> BTreeMap<String, bool> {
    output
        .lines()
        .filter_map(|line| line.strip_prefix("test ")?.split_once(" ... "))
        .map(|(name, end)| (name.to_owned(), end.starts_with("ok")))
        .collect()
}

/// What the tests of each plugin say when they do not pass.
pub(super) fn failures(output: &str) -> BTreeMap<String, Vec<String>> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut of = None;
    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("---- ") {
            of = rest.split_once("::").map(|(plugin, _)| plugin);
        } else if line == "failures:" {
            of = None;
        } else if let Some(plugin) = of
            && !line.is_empty()
        {
            found.entry(plugin.to_owned()).or_default().push(line.to_owned());
        }
    }
    found
}
