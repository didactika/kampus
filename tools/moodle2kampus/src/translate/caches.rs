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

//! From the definitions of caches to namespaces of the cache of the process.

use super::Context;
use super::declared::entries;
use crate::model::{Cache, Note, name};
use crate::php::Value;

/// The file of the caches.
const FILE: &str = "db/caches.php";

/// How long an entry lives when the plugin does not say it, in seconds.
const DAY: u64 = 86_400;

/// Reads the definitions.
pub(super) fn read(context: &mut Context<'_>) -> Vec<Cache> {
    let Some(file) = context.parsed.php.get(FILE) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries(file, "definitions") {
        let mode = entry.value.get("mode").map_or_default(Value::show);
        let personal = !mode.ends_with("MODE_APPLICATION") && mode != "1";
        let seconds = entry
            .value
            .get("ttl")
            .and_then(Value::int)
            .and_then(|s| u64::try_from(s).ok())
            .filter(|s| *s > 0);
        if personal {
            context.notes.push(Note::to_do(
                FILE,
                entry.line,
                format!(
                    "The cache {} was of one person or of one request: put who reads it in its keys, or read it once and keep \
                     it in the function.",
                    entry.key
                ),
            ));
        }
        if seconds.is_none() {
            context.notes.push(Note::check(
                FILE,
                entry.line,
                format!(
                    "The entries of the cache {} had no end, and live a day at most.",
                    entry.key
                ),
            ));
        }
        for asked in ["datasource", "invalidationevents"] {
            if entry.value.get(asked).is_some() {
                context.notes.push(Note::to_do(
                    FILE,
                    entry.line,
                    format!(
                        "The cache {} had {asked}: fill it, or empty it, in the code.",
                        entry.key
                    ),
                ));
            }
        }
        found.push(Cache {
            source: entry.key.clone(),
            name: name::snake(&entry.key),
            seconds: seconds.unwrap_or(DAY),
            personal,
        });
    }
    found
}
