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

//! What the program answers.

use std::collections::BTreeMap;
use std::io::{Cursor, Read as _, Write as _};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use zip::write::SimpleFileOptions;

use super::support::fixture;

/// Runs the program.
fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_moodle2kampus"))
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn an_analysis_is_read_by_people_and_by_programs() {
    let folder = fixture("local_loans");
    let folder = folder.to_str().unwrap();
    let text = run(&["analyse", folder]);
    assert!(text.status.success());
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.starts_with("local_loans (Register of loans)"), "{text}");
    let json = run(&["analyse", folder, "--format", "json"]);
    let json: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(json["plugin"]["component"], "local_loans");
    assert_eq!(json["plugin"]["kind"]["target"]["kind"], "local");
    assert_eq!(json["files"].as_array().unwrap().len(), 30);
}

#[test]
fn what_kampus_offers_is_told_by_its_name() {
    let answer = run(&["offers", "ScopeId", "takes_part"]);
    let said = String::from_utf8(answer.stdout).unwrap();
    assert!(answer.status.success());
    assert!(said.starts_with("// kampus-access\n"), "{said}");
    assert!(said.contains("pub struct ScopeId;"), "{said}");
    assert!(said.contains("fn takes_part("), "{said}");
    let answer = run(&["offers", "NobodyHasThis"]);
    assert!(!answer.status.success());
}

#[test]
fn a_failure_is_one_sentence() {
    let answer = run(&["analyse", "nowhere"]);
    assert!(!answer.status.success());
    assert_eq!(answer.stdout, [] as [u8; 0]);
    assert_eq!(String::from_utf8(answer.stderr).unwrap().lines().count(), 1);
}

#[test]
fn a_conversion_writes_the_plugin_and_its_report_and_never_over_another() {
    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().join("loans");
    let plugin = fixture("local_loans");
    let arguments = [
        "convert",
        plugin.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--date",
        "2026-12-24",
    ];
    let answer = run(&arguments);
    let said = String::from_utf8(answer.stdout).unwrap();
    assert!(answer.status.success());
    assert!(said.starts_with("local_loans is local_loans now, in "), "{said}");
    assert!(said.contains("Copy it to crates/local/plugins/loans"), "{said}");
    for file in ["plugin/Cargo.toml", "report/report.md", "report/report.html"] {
        assert!(out.join(file).is_file(), "{file}");
    }
    let report: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("report/report.json")).unwrap()).unwrap();
    assert_eq!(report["plugin"]["component"], "local_loans");
    std::fs::write(out.join("plugin/src/lib.rs"), "mine").unwrap();
    let again = run(&arguments);
    assert!(!again.status.success());
    assert_eq!(
        std::fs::read_to_string(out.join("plugin/src/lib.rs")).unwrap(),
        "mine"
    );
    let elsewhere = folder.path().join("package");
    let answer = run(&[
        "convert",
        plugin.to_str().unwrap(),
        "--out",
        elsewhere.to_str().unwrap(),
        "--installable",
        "--publisher",
        "org.example.workshop",
    ]);
    assert!(answer.status.success());
    let manifest = std::fs::read_to_string(elsewhere.join("plugin/kampus-plugin.toml")).unwrap();
    assert!(manifest.contains("id = \"org.example.workshop.local_loans\""));
}

/// Runs the program with something in its standard input.
fn answer_to(arguments: &[&str], sent: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_moodle2kampus"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(sent).unwrap();
    child.wait_with_output().unwrap()
}

/// The files of a folder with their content, by path.
fn files(folder: &Path, inside: &str, found: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(folder.join(inside)).unwrap() {
        let entry = entry.unwrap();
        let path = format!("{inside}{}", entry.file_name().into_string().unwrap());
        if entry.file_type().unwrap().is_dir() {
            files(folder, &format!("{path}/"), found);
        } else {
            found.insert(path, std::fs::read(entry.path()).unwrap());
        }
    }
}

#[test]
fn a_zip_is_answered_with_a_zip_of_the_same_files() {
    let mut plugin = BTreeMap::new();
    files(&fixture("local_loans"), "", &mut plugin);
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (path, content) in &plugin {
        writer
            .start_file(format!("loans/{path}"), SimpleFileOptions::default())
            .unwrap();
        writer.write_all(content).unwrap();
    }
    let sent = writer.finish().unwrap().into_inner();
    let arguments = ["convert", "-", "--zip", "--date", "2026-12-24"];
    let answer = answer_to(&arguments, &sent);
    let report = String::from_utf8(answer.stderr).unwrap();
    assert!(answer.status.success(), "{report}");

    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().to_str().unwrap();
    let written = answer_to(&["convert", "-", "--out", out, "--date", "2026-12-24"], &sent);
    assert!(written.status.success());
    let mut expected = BTreeMap::new();
    files(folder.path(), "", &mut expected);
    let mut archive = zip::ZipArchive::new(Cursor::new(&answer.stdout)).unwrap();
    let mut found = BTreeMap::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).unwrap();
        let mut content = Vec::new();
        entry.read_to_end(&mut content).unwrap();
        found.insert(entry.name().unwrap().into_owned(), content);
    }
    assert!(found.keys().any(|path| path.starts_with("work/")));
    assert_eq!(found, expected);
    assert_eq!(report.as_bytes(), found["report/report.md"]);
    assert_eq!(answer.stdout, answer_to(&arguments, &sent).stdout);
}

#[test]
fn what_is_sent_and_is_not_a_plugin_gives_one_sentence_and_no_zip() {
    let answer = answer_to(&["convert", "-", "--zip"], b"nothing of the kind");
    assert!(!answer.status.success());
    assert_eq!(answer.stdout, [] as [u8; 0]);
    let said = String::from_utf8(answer.stderr).unwrap();
    assert_eq!(said.lines().count(), 1, "{said}");
    let both = answer_to(&["convert", "-", "--zip", "--out", "somewhere"], b"");
    assert!(!both.status.success());
    assert!(!answer_to(&["convert", "-"], b"").status.success());
}
