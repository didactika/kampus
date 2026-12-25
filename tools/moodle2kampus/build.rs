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

//! Reads what the crates of Kampus offer from their code, and what a site for tests offers, so that the packages of work say how each thing is called as it
//! is today and nobody has to copy it by hand.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The crates a plugin may ask.
const CRATES: [&str; 18] = [
    "access",
    "activities",
    "cache",
    "calendar",
    "common",
    "courses",
    "customise",
    "db",
    "enrol",
    "events",
    "files",
    "identity",
    "module",
    "notify",
    "progress",
    "records",
    "settings",
    "users",
];

/// What the site for tests is called among the crates.
const SITE: &str = "tests";

/// The longest declaration that is told whole, in lines.
const LONGEST: usize = 60;

/// The files of Rust under a folder, in order.
fn files(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// The name a line starts with.
fn name(text: &str) -> &str {
    let end = text
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .unwrap_or(text.len());
    &text[..end]
}

/// The type a block of functions is of, when it is of no trait.
fn implemented(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("impl")?;
    let rest = match rest.strip_prefix('<') {
        Some(rest) => rest.split_once('>')?.1,
        None => rest,
    };
    let of = name(rest.trim_start());
    (line.ends_with('{') && !line.contains(" for ") && !of.is_empty()).then_some(of)
}

/// What shows of a type: a structure tells its public fields only.
fn shown(lines: &[&str]) -> String {
    let Some(at) = lines
        .iter()
        .position(|l| l.starts_with("pub") && l.contains("struct ") && l.ends_with('{'))
    else {
        return lines.join("\n");
    };
    let mut kept: Vec<&str> = lines[..=at].to_vec();
    let mut said: Vec<&str> = Vec::new();
    for line in &lines[at + 1..lines.len() - 1] {
        let code = line.trim_start();
        said.push(line);
        if !code.starts_with("///") && !code.starts_with("#[") {
            if code.starts_with("pub") {
                kept.append(&mut said);
            }
            said.clear();
        }
    }
    if kept.len() == at + 1 {
        return format!("{} .. }}", kept.join("\n"));
    }
    kept.push("}");
    kept.join("\n")
}

/// Reads a file: the public functions, those of its types, and its public types.
fn read(of: &str, text: &str, calls: &mut Vec<Value>, types: &mut Vec<Value>) {
    let lines: Vec<&str> = text.lines().collect();
    let (mut inside, mut about, mut from) = (None, String::new(), None);
    for (at, line) in lines.iter().enumerate() {
        let code = line.trim_start();
        if let Some(said) = code.strip_prefix("///") {
            let is_open = !about.ends_with(['.', ':']) && !said.trim().is_empty();
            if from.is_none() || is_open {
                about.push_str(if about.is_empty() { "" } else { " " });
                about.push_str(said.trim());
            }
            from = from.or(Some(at));
            continue;
        }
        if code.starts_with("#[") || code.starts_with(')') {
            continue;
        }
        if let Some(found) = implemented(line) {
            inside = Some(found);
        } else if *line == "}" {
            inside = None;
        }
        let visible = ["pub ", "pub(crate) "]
            .iter()
            .find_map(|word| code.strip_prefix(word));
        let public = visible
            .filter(|_| code.starts_with("pub ") || of == SITE)
            .unwrap_or_default();
        let function = ["async fn ", "const fn ", "fn "]
            .iter()
            .find_map(|kind| public.strip_prefix(kind));
        let of_type = inside.or((!line.starts_with(' ')).then_some(""));
        if let (Some(of_type), Some(function)) = (of_type, function) {
            let end = lines[at..]
                .iter()
                .position(|l| l.ends_with('{'))
                .unwrap_or_default();
            let signature: Vec<&str> = lines[at..=at + end]
                .iter()
                .flat_map(|l| l.split_whitespace())
                .collect();
            let signature = signature.join(" ");
            let signature = signature
                .trim_start_matches("pub(crate) ")
                .trim_end_matches('{')
                .trim_end()
                .replace("( ", "(")
                .replace(", )", ")");
            calls.push(json!({
                "crate": of, "type": of_type, "name": name(function), "signature": signature, "about": about,
            }));
        }
        let declared = ["struct ", "enum ", "trait "]
            .iter()
            .find_map(|kind| public.strip_prefix(kind));
        if let Some(declared) = declared.filter(|_| !line.starts_with(' ')) {
            let end = if line.ends_with(';') {
                0
            } else {
                lines[at..]
                    .iter()
                    .position(|l| matches!(*l, "}" | ");"))
                    .unwrap_or_default()
            };
            let start = from.unwrap_or(at);
            if at + end - start < LONGEST {
                let text = shown(&lines[start..=at + end]);
                types.push(json!({ "crate": of, "name": name(declared), "text": text }));
            }
        }
        if let Some(id) = declared.filter(|d| line.starts_with(' ') && d.ends_with(';')) {
            let text = format!(
                "/// {about}\npub struct {id}\n\n// Made with `from_uuid(uuid)` or `generate()`, and read with `as_uuid()`."
            );
            types.push(json!({ "crate": of, "name": name(id), "text": text }));
        }
        about.clear();
        from = None;
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../../crates");
    let (mut calls, mut types) = (Vec::new(), Vec::new());
    for of in CRATES {
        let folder = root.join(of).join("src");
        println!("cargo::rerun-if-changed={}", folder.display());
        let mut found = Vec::new();
        files(&folder, &mut found);
        for path in found {
            read(of, &fs::read_to_string(path)?, &mut calls, &mut types);
        }
    }
    let site = root.join("activity/tests/support/site.rs");
    println!("cargo::rerun-if-changed={}", site.display());
    read(SITE, &fs::read_to_string(site)?, &mut calls, &mut types);
    let out = PathBuf::from(std::env::var("OUT_DIR")?).join("kampus.json");
    fs::write(out, json!({ "calls": calls, "types": types }).to_string())?;
    Ok(())
}
