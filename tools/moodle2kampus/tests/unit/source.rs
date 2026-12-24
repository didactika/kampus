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

//! How a plugin is read from a folder or a zip.

use std::fs;
use std::io::Write as _;
use std::path::Path;

use moodle2kampus::source::{Limits, Source};
use zip::write::SimpleFileOptions;

/// A version file.
const VERSION: &str = "<?php $plugin->component = 'local_sample';";

/// Writes a zip with entries of text.
fn zipped(folder: &Path, entries: &[(&str, &str)]) -> std::path::PathBuf {
    let path = folder.join("package.zip");
    let mut writer = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    for (name, text) in entries {
        writer.start_file(*name, SimpleFileOptions::default()).unwrap();
        writer.write_all(text.as_bytes()).unwrap();
    }
    writer.finish().unwrap();
    path
}

/// The paths of what was read.
fn paths(source: &Source) -> Vec<&str> {
    source.files.iter().map(|f| f.path.as_str()).collect()
}

#[test]
fn a_folder_and_its_zip_give_the_same_files() {
    let folder = tempfile::tempdir().unwrap();
    let plugin = folder.path().join("sample");
    fs::create_dir_all(plugin.join("db")).unwrap();
    fs::write(plugin.join("version.php"), VERSION).unwrap();
    fs::write(plugin.join("db/access.php"), "<?php").unwrap();
    let read = Source::read(&plugin, Limits::default()).unwrap();
    let zip = zipped(
        folder.path(),
        &[("sample/version.php", VERSION), ("sample/db/access.php", "<?php")],
    );
    let packed = Source::read(&zip, Limits::default()).unwrap();
    assert_eq!(paths(&read), ["db/access.php", "version.php"]);
    assert_eq!(read.files, packed.files);
    assert_eq!(packed.name, "sample");
}

#[test]
fn the_plugin_is_the_folder_of_the_first_version_file() {
    let folder = tempfile::tempdir().unwrap();
    let zip = zipped(
        folder.path(),
        &[
            ("README.md", "outside"),
            ("sample/version.php", VERSION),
            ("sample/part/version.php", "<?php"),
        ],
    );
    let source = Source::read(&zip, Limits::default()).unwrap();
    assert_eq!(paths(&source), ["part/version.php", "version.php"]);
}

#[test]
fn a_plugin_inside_another_one_is_not_part_of_it() {
    let folder = tempfile::tempdir().unwrap();
    let other = "<?php $plugin->component = 'samplepart_red';";
    let zip = zipped(
        folder.path(),
        &[
            ("sample/version.php", VERSION),
            ("sample/lib.php", "<?php"),
            ("sample/part/red/version.php", other),
            ("sample/part/red/lib.php", "<?php"),
            ("sample/part/redder.php", "<?php"),
            ("sample/tests/fixtures/blue/version.php", other),
        ],
    );
    let source = Source::read(&zip, Limits::default()).unwrap();
    assert_eq!(
        paths(&source),
        [
            "lib.php",
            "part/redder.php",
            "tests/fixtures/blue/version.php",
            "version.php"
        ]
    );
    assert_eq!(source.carried.len(), 1);
    assert_eq!(source.carried[0].folder, "part/red");
    assert_eq!(source.carried[0].component, "samplepart_red");
}

#[test]
fn a_path_that_leaves_the_package_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    for path in [
        "../version.php",
        "/version.php",
        "C:/version.php",
        "a/../../version.php",
    ] {
        let zip = zipped(folder.path(), &[("sample/version.php", VERSION), (path, "<?php")]);
        assert!(Source::read(&zip, Limits::default()).is_err(), "{path}");
    }
}

#[test]
fn the_same_path_twice_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let zip = zipped(
        folder.path(),
        &[("sample/version.php", VERSION), ("sample\\version.php", VERSION)],
    );
    assert!(Source::read(&zip, Limits::default()).is_err());
}

#[test]
fn what_is_not_a_plugin_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let zip = zipped(folder.path(), &[("sample/readme.txt", "nothing")]);
    assert!(Source::read(&zip, Limits::default()).is_err());
    assert!(Source::read(&folder.path().join("missing"), Limits::default()).is_err());
    let text = folder.path().join("text.zip");
    fs::write(&text, "not a zip").unwrap();
    assert!(Source::read(&text, Limits::default()).is_err());
}

#[test]
fn a_plugin_over_the_limits_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let long = "x".repeat(5_000);
    let zip = zipped(
        folder.path(),
        &[("sample/version.php", VERSION), ("sample/long.txt", &long)],
    );
    let few = Limits {
        files: 1,
        ..Limits::default()
    };
    assert!(Source::read(&zip, few).is_err());
    let small = Limits {
        total: 1_000,
        ..Limits::default()
    };
    assert!(Source::read(&zip, small).is_err());
}

#[test]
fn a_file_over_its_limit_is_left_out_and_said() {
    let folder = tempfile::tempdir().unwrap();
    let long = "x".repeat(5_000);
    let zip = zipped(
        folder.path(),
        &[("sample/version.php", VERSION), ("sample/long.txt", &long)],
    );
    let limits = Limits {
        file: 1_000,
        ..Limits::default()
    };
    let source = Source::read(&zip, limits).unwrap();
    assert_eq!(source.text("long.txt"), None);
    assert!(
        source.skipped.iter().any(|s| s.contains("long.txt")),
        "{:?}",
        source.skipped
    );
}

#[cfg(unix)]
#[test]
fn a_link_is_never_followed() {
    let folder = tempfile::tempdir().unwrap();
    let plugin = folder.path().join("sample");
    fs::create_dir_all(&plugin).unwrap();
    fs::write(plugin.join("version.php"), VERSION).unwrap();
    fs::write(folder.path().join("secret.txt"), "secret").unwrap();
    std::os::unix::fs::symlink(folder.path().join("secret.txt"), plugin.join("link.txt")).unwrap();
    let source = Source::read(&plugin, Limits::default()).unwrap();
    assert_eq!(source.text("link.txt"), None);
    assert!(
        source.skipped.iter().any(|s| s.contains("link.txt")),
        "{:?}",
        source.skipped
    );
}
