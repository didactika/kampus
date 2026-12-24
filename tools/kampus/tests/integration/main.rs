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
// @package   tools/kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The tool as whoever writes a plugin runs it, from a new plugin to its signed package.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a failing test stops on the first error"
)]

use std::path::Path;
use std::process::{Command, Output};

/// Runs the tool in a folder.
fn kampus(folder: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kampus"))
        .current_dir(folder)
        .arg("plugin")
        .args(arguments)
        .output()
        .unwrap()
}

/// What it said, once it went well.
fn said(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn a_new_plugin_becomes_a_signed_package() {
    let folder = tempfile::tempdir().unwrap();
    let folder = folder.path();
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let near = repository.to_str().unwrap();
    said(&kampus(
        folder,
        &["new", "local", "notes", "--title", "Notes", "--kampus", near],
    ));
    std::fs::copy(
        repository.join("Cargo.lock"),
        folder.join("local_notes/Cargo.lock"),
    )
    .unwrap();

    let made = said(&kampus(folder, &["key", "publisher.key"]));
    assert!(made.contains("The public key"));
    let again = kampus(folder, &["key", "publisher.key"]);
    assert!(!again.status.success(), "a key is never written over");

    let packed = said(&kampus(
        folder,
        &["pack", "local_notes", "--key", "publisher.key"],
    ));
    assert!(
        packed.contains("local_notes 0.1.0 of org.example, signed"),
        "{packed}"
    );
    let shown = said(&kampus(folder, &["show", "local_notes-0.1.0.kplugin"]));
    assert!(
        shown.contains("read:people (high risk): Shows who left each one."),
        "{shown}"
    );
    let wrong = kampus(folder, &["show", "publisher.key"]);
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("is not a package"));
}
