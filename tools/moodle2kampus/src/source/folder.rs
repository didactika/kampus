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

//! Reads a plugin from a folder; links are never followed.

use std::fs;
use std::path::Path;

use super::{Gathered, Limits, Meter, SourceFile, ignored, safe_path};
use crate::failure::{Failure, Result};

/// Reads every file of a folder.
pub(super) fn read(root: &Path, limits: Limits) -> Result<Gathered> {
    let mut meter = Meter::new(limits);
    let mut gathered = Gathered {
        files: Vec::new(),
        skipped: Vec::new(),
    };
    let mut pending = vec![(root.to_path_buf(), String::new())];
    while let Some((folder, prefix)) = pending.pop() {
        let entries = fs::read_dir(&folder).map_err(|e| Failure::at(folder.display(), e))?;
        for entry in entries {
            let entry = entry.map_err(|e| Failure::at(folder.display(), e))?;
            let kind = entry
                .file_type()
                .map_err(|e| Failure::at(entry.path().display(), e))?;
            let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
            if ignored(&path) {
                continue;
            }
            if kind.is_dir() {
                pending.push((entry.path(), format!("{path}/")));
                continue;
            }
            let Some(path) = safe_path(&path).filter(|_| kind.is_file()) else {
                gathered.skipped.push(format!("{path}: it is not a plain file"));
                continue;
            };
            meter.file()?;
            let size = entry
                .metadata()
                .map_err(|e| Failure::at(entry.path().display(), e))?
                .len();
            let content = if size > limits.file {
                gathered.skipped.push(format!("{path}: it takes {size} bytes"));
                None
            } else {
                meter.bytes(size)?;
                Some(fs::read(entry.path()).map_err(|e| Failure::at(entry.path().display(), e))?)
            };
            gathered.files.push(SourceFile { path, size, content });
        }
    }
    Ok(gathered)
}
