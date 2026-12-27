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

//! The files of a plugin, from a folder or a zip, read with limits: a package comes from anywhere, so its sizes, its
//! paths and its links are checked before anything else looks at it, and nothing of it is ever run.

mod archive;
mod folder;

use std::io::Cursor;
use std::path::Path;

use crate::failure::{Failure, Result};

/// How much a plugin may hold.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The most files.
    pub files: usize,
    /// The most bytes of one file; the content of a larger one is left out.
    pub file: u64,
    /// The most bytes of all of them.
    pub total: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            files: 20_000,
            file: 8 * 1024 * 1024,
            total: 256 * 1024 * 1024,
        }
    }
}

/// A file of a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Its path inside the plugin, with forward slashes.
    pub path: String,
    /// Its size, in bytes.
    pub size: u64,
    /// Its content; none when it is larger than what is read.
    pub content: Option<Vec<u8>>,
}

impl SourceFile {
    /// Its text; none for a file that is not one.
    #[must_use]
    pub fn text(&self) -> Option<String> {
        let bytes = self.content.as_deref()?;
        if bytes.contains(&0) {
            return None;
        }
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        Some(String::from_utf8_lossy(bytes).replace("\r\n", "\n"))
    }
}

/// The files of a plugin.
#[derive(Debug, Clone, Default)]
pub struct Source {
    /// The name of the folder or the package it came in.
    pub name: String,
    /// Its files, by path.
    pub files: Vec<SourceFile>,
    /// What was left out, and why.
    pub skipped: Vec<String>,
    /// The other plugins it carries, which are not part of it.
    pub carried: Vec<Carried>,
}

/// Another plugin inside the folder of one: a plugin of its own, with its own version file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried {
    /// Its folder inside the plugin.
    pub folder: String,
    /// What it calls itself.
    pub component: String,
}

impl Source {
    /// Reads a plugin from a folder or a zip.
    ///
    /// # Errors
    ///
    /// When it cannot be read, is not one of the two, breaks a limit or holds no plugin.
    pub fn read(path: &Path, limits: Limits) -> Result<Self> {
        let name = path
            .file_stem()
            .map_or_default(|n| n.to_string_lossy().into_owned());
        let gathered = if path.is_dir() {
            folder::read(path, limits)?
        } else if path.is_file() {
            archive::read(path, limits)?
        } else {
            return Err(Failure::at(path.display(), "there is nothing there"));
        };
        Self::rooted(name, gathered)
    }

    /// Reads a plugin from a zip in memory; it takes the name when the zip has no folder for it.
    ///
    /// # Errors
    ///
    /// When it is not a zip, breaks a limit or holds no plugin.
    pub fn from_zip(name: &str, zip: &[u8], limits: Limits) -> Result<Self> {
        let gathered = archive::read_from(Cursor::new(zip), name, limits)?;
        Self::rooted(name.to_owned(), gathered)
    }

    /// A plugin from files in memory.
    ///
    /// # Errors
    ///
    /// When it holds no plugin.
    pub fn from_files(name: &str, files: Vec<SourceFile>) -> Result<Self> {
        Self::rooted(
            name.to_owned(),
            Gathered {
                files,
                skipped: Vec::new(),
            },
        )
    }

    /// Finds the folder of the plugin among what was read: the one of its version file, the least deep.
    fn rooted(name: String, gathered: Gathered) -> Result<Self> {
        let Gathered { mut files, skipped } = gathered;
        let root = files
            .iter()
            .filter_map(|f| {
                f.path
                    .strip_suffix("version.php")
                    .filter(|r| r.is_empty() || r.ends_with('/'))
            })
            .min_by_key(|root| (root.matches('/').count(), root.len()))
            .ok_or_else(|| Failure::new(format!("{name}: there is no version.php, so it is not a plugin")))?
            .to_owned();
        let name = root
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .filter(|n| !n.is_empty())
            .map_or(name, ToOwned::to_owned);
        files.retain_mut(|file| {
            let inside = file.path.strip_prefix(&root).map(ToOwned::to_owned);
            inside.is_some_and(|path| {
                file.path = path;
                true
            })
        });
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let carried = Self::carried(&files);
        files.retain(|file| {
            !carried.iter().any(|other| {
                file.path
                    .strip_prefix(&other.folder)
                    .is_some_and(|rest| rest.starts_with('/'))
            })
        });
        Ok(Self {
            name,
            files,
            skipped,
            carried,
        })
    }

    /// The other plugins among the files of one, without those its tests invent.
    fn carried(files: &[SourceFile]) -> Vec<Carried> {
        files
            .iter()
            .filter_map(|file| {
                let folder = file.path.strip_suffix("/version.php")?;
                if folder.split('/').any(|part| part == "tests") {
                    return None;
                }
                let text = file.text()?;
                let (_, rest) = text.split_once("->component")?;
                let component = rest.split(['\'', '"']).nth(1)?.to_owned();
                Some(Carried {
                    folder: folder.to_owned(),
                    component,
                })
            })
            .collect()
    }

    /// A file by its path.
    #[must_use]
    pub fn file(&self, path: &str) -> Option<&SourceFile> {
        self.files
            .binary_search_by(|f| f.path.as_str().cmp(path))
            .ok()
            .and_then(|i| self.files.get(i))
    }

    /// The text of a file by its path.
    #[must_use]
    pub fn text(&self, path: &str) -> Option<String> {
        self.file(path).and_then(SourceFile::text)
    }
}

/// What a folder or a zip gave.
struct Gathered {
    /// The files.
    files: Vec<SourceFile>,
    /// What was left out, and why.
    skipped: Vec<String>,
}

/// Counts what is read against the limits.
struct Meter {
    /// The limits.
    limits: Limits,
    /// The files so far.
    files: usize,
    /// The bytes so far.
    total: u64,
}

impl Meter {
    /// A meter at zero.
    const fn new(limits: Limits) -> Self {
        Self {
            limits,
            files: 0,
            total: 0,
        }
    }

    /// Counts a file; fails when there are too many.
    fn file(&mut self) -> Result<()> {
        self.files += 1;
        if self.files > self.limits.files {
            return Err(Failure::new(format!(
                "it holds more than {} files",
                self.limits.files
            )));
        }
        Ok(())
    }

    /// Counts bytes; fails when there are too many.
    fn bytes(&mut self, count: u64) -> Result<()> {
        self.total = self.total.saturating_add(count);
        if self.total > self.limits.total {
            return Err(Failure::new(format!(
                "it holds more than {} bytes",
                self.limits.total
            )));
        }
        Ok(())
    }
}

/// The path of a file inside its package, checked: relative, without steps back, drives or odd characters.
fn safe_path(written: &str) -> Option<String> {
    let path = written.replace('\\', "/");
    let absolute = path.starts_with('/') || path.chars().nth(1) == Some(':');
    let sound = path
        .split('/')
        .all(|part| !part.is_empty() && part != "." && part != ".." && !part.contains(['\0', ':']));
    (!absolute && sound && path.len() <= 1024).then_some(path)
}

/// Whether a folder holds nothing of the plugin: what its tools leave behind.
fn ignored(path: &str) -> bool {
    path.split('/')
        .any(|part| matches!(part, ".git" | "node_modules" | "__MACOSX" | ".svn"))
}
