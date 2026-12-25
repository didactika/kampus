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

//! A native plugin: a crate with the layout of every module of Kampus, which goes in `crates/<type>/plugins/<name>`.

mod api;
mod declarations;
mod kept;
mod root;
mod rows;
mod schema;
mod service;
mod work;

pub(crate) use root::{depends, requires};

use super::text::doc;
use super::{Files, Options, Written, notice, web};
use crate::model::{Model, Note};

/// Writes the crate.
pub(super) fn write(model: &Model, options: &Options) -> Written {
    let mut crate_files = Crate {
        model,
        head: notice::marked(model, options, "//"),
        files: Files::default(),
        hooks: None,
        notes: Vec::new(),
    };
    crate_files.hooks = kept::write(&mut crate_files);
    schema::write(&mut crate_files);
    declarations::write(&mut crate_files);
    if model.has_service() {
        work::write(&mut crate_files);
        api::write(&mut crate_files);
        service::write(&mut crate_files);
        rows::write(&mut crate_files);
    }
    root::write(&mut crate_files, options);
    let mut written = Written {
        plugin: crate_files.files,
        notes: crate_files.notes,
        ..Written::default()
    };
    web::write(model, options, &mut written);
    written
}

/// The files of a crate as they are written.
struct Crate<'m> {
    /// The model.
    model: &'m Model,
    /// The notice of each file.
    head: String,
    /// The files.
    files: Files,
    /// The hooks of the type of an activity that keeps something of its own.
    hooks: Option<String>,
    /// What this form of plugin does another way or cannot do.
    notes: Vec<Note>,
}

impl Crate<'_> {
    /// Adds a file in Rust with its notice and what it is.
    fn rust(&mut self, path: &str, about: &str, body: &str) {
        let about = doc(about, 0).replace("///", "//!");
        self.files.add(path, format!("{}{about}\n{body}", self.head));
    }

    /// Whether the code written so far uses something, by what follows its name.
    fn uses(&self, what: &str) -> bool {
        self.files.iter().any(|(_, text)| {
            text.lines()
                .any(|line| !line.trim_start().starts_with("//") && names(line, what))
        })
    }
}

/// Whether some code has a name, whole.
fn names(code: &str, name: &str) -> bool {
    let inside = |c: char| c.is_ascii_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        let before = code[..at].chars().next_back();
        let after = code[at + name.len()..].chars().next();
        let opens = name.starts_with(inside);
        let closes = name.ends_with(inside);
        !(opens && before.is_some_and(inside) || closes && after.is_some_and(inside))
    })
}
