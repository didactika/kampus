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

use std::process::{Command, Output};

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
