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

//! Reads a plugin from a zip: what it says of its sizes is not believed, so each file is read up to its limit.

use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

use zip::ZipArchive;

use super::{Gathered, Limits, Meter, SourceFile, ignored, safe_path};
use crate::failure::{Failure, Result};

/// Reads every file of a zip.
pub(super) fn read(package: &Path, limits: Limits) -> Result<Gathered> {
    let name = package.display().to_string();
    let file = File::open(package).map_err(|e| Failure::at(&name, e))?;
    read_from(file, &name, limits)
}

/// Reads every file of a zip wherever it is; failures call it by the name.
pub(super) fn read_from(package: impl Read + Seek, name: &str, limits: Limits) -> Result<Gathered> {
    let mut archive = ZipArchive::new(package)
        .map_err(|e| Failure::at(name, format!("it is not a folder nor a zip ({e})")))?;
    let mut meter = Meter::new(limits);
    if archive.len() > limits.files.saturating_mul(2) {
        return Err(Failure::new(format!("it holds more than {} files", limits.files)));
    }
    let mut gathered = Gathered {
        files: Vec::new(),
        skipped: Vec::new(),
    };
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|e| Failure::at(name, e))?;
        let written = entry.name().map_err(|e| Failure::at(name, e))?.into_owned();
        if entry.is_dir() || ignored(&written) {
            continue;
        }
        let Some(path) = safe_path(&written) else {
            return Err(Failure::at(
                name,
                format!("the path {written:?} leaves the plugin"),
            ));
        };
        if entry.is_symlink() {
            gathered.skipped.push(format!("{path}: it is a link"));
            continue;
        }
        meter.file()?;
        let room = limits.file.min(limits.total.saturating_sub(meter.total));
        let mut content = Vec::new();
        entry
            .take(room.saturating_add(1))
            .read_to_end(&mut content)
            .map_err(|e| Failure::at(&path, e))?;
        let size = content.len() as u64;
        meter.bytes(size)?;
        let content = if size > limits.file {
            gathered
                .skipped
                .push(format!("{path}: it takes more than {} bytes", limits.file));
            None
        } else {
            Some(content)
        };
        gathered.files.push(SourceFile { path, size, content });
    }
    let mut paths: Vec<&str> = gathered.files.iter().map(|f| f.path.as_str()).collect();
    paths.sort_unstable();
    if paths.windows(2).any(|pair| pair.first() == pair.get(1)) {
        return Err(Failure::at(name, "it holds the same file twice"));
    }
    Ok(gathered)
}
