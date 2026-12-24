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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a folder does when its course module is copied, taken out or brought in: its files and folders go with it, the
//! files as files of their own.

use kampus_activity::rows::{Holds, KeptColumn, KeptRows, KeptTable};
use kampus_activity::{ActivityFuture, Identities, ModuleImport};
use serde_json::Value;

use super::MAX_ENTRIES;
use super::path::checked;
use crate::settings::files::AREA;

/// The table with what is inside every folder.
const ENTRY: &str = "entry";

/// What goes with the course module of a folder. A file that did not come is left out with its entry, as one without its
/// file would be a folder.
pub(crate) const KEPT: KeptRows = KeptRows {
    plugin: crate::module::NAME,
    tables: &[KeptTable {
        name: ENTRY,
        by: "course_module_id",
        people: false,
        columns: &[
            KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
            KeptColumn::value("path"),
            KeptColumn::of("file_id", Holds::File(AREA)),
        ],
    }],
    instance: None,
};

/// Whether an entry that is brought in has a path a folder may have.
fn has_a_path(entry: &Value) -> bool {
    entry["path"].as_str().is_some_and(|path| checked(path).is_ok())
}

/// Brings in what was inside. It is not only the rows: what no folder may have, by its path or because there is too much,
/// is left out first, as an export may be written by anybody.
pub(crate) fn import(import: ModuleImport<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let ModuleImport {
            into,
            data,
            format,
            identities,
        } = import;
        let most = usize::try_from(MAX_ENTRIES).unwrap_or(usize::MAX);
        let inside = data[ENTRY].as_array().into_iter().flatten();
        let inside: Vec<Value> = inside
            .filter(|entry| has_a_path(entry))
            .take(most)
            .cloned()
            .collect();
        let data = Value::Object([(ENTRY.to_owned(), Value::Array(inside))].into_iter().collect());
        KEPT.import(ModuleImport {
            into,
            data: &data,
            format,
            identities,
        })
        .await
    })
}
