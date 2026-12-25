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

//! The loop that finishes a converted plugin: each package goes to an assistant, its answer is put on the plugin and
//! checked, and only what passes stays.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::command::{self, Ran};
use super::{Asked, FORMAT, Package, Refused, patch, place, tidy};
use crate::failure::{Failure, Result};

/// What is run after each answer, unless whoever finishes the plugin says otherwise.
const CHECKS: [&str; 3] = [
    "cargo fmt",
    "cargo clippy --all-targets -- --deny warnings",
    "cargo test",
];

/// The folders an answer may change, which are put back when it does not pass.
const FOLDERS: [&str; 3] = ["src", "tests", "web"];

/// What is asked of the loop.
#[derive(Debug, Clone)]
pub struct Task {
    /// The folder of the plugin.
    pub plugin: PathBuf,
    /// The folder of the packages.
    pub work: PathBuf,
    /// The command that reads a package and answers a diff; without it, it is only said what is left.
    pub assistant: Option<String>,
    /// The commands that check an answer, in the folder of the plugin; without any, those of a crate.
    pub checks: Vec<String>,
    /// Only these functions, as `manager::add_item`; all without any.
    pub only: Vec<String>,
    /// How many times each function is tried.
    pub attempts: usize,
    /// How long a command may take.
    pub limit: Duration,
}

/// How a function ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// It was finished before.
    Already,
    /// It was finished now.
    Now {
        /// The attempt that passed.
        attempt: usize,
    },
    /// It is not there any more: nothing of it was left to do.
    Gone,
    /// It waits for somebody still.
    Waiting {
        /// Why.
        why: String,
    },
}

/// How every function ended, by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished(pub Vec<(String, Outcome)>);

/// Finishes what a conversion left of a plugin, as far as the answers pass.
///
/// # Errors
///
/// When the packages or the plugin cannot be read or written, or the plugin did not pass its checks before.
pub fn finish(task: &Task, tell: &mut dyn FnMut(&str)) -> Result<Finished> {
    let mut packages = packages(&task.work)?;
    packages.retain(|p| task.only.is_empty() || task.only.contains(&p.name()));
    let packages = in_order(packages);
    let mut ended = Vec::new();
    let mut checked = false;
    for package in &packages {
        let name = package.name();
        let state = state(&read(&task.plugin)?, package)?;
        let outcome = if state == State::Gone {
            Outcome::Gone
        } else if state == State::Whole {
            Outcome::Already
        } else if let Some(assistant) = &task.assistant {
            if !checked {
                tell("Checking the plugin before anything changes.");
                if let Some(why) = failure(task)? {
                    return Err(Failure::at("the plugin does not pass its checks as it is", why));
                }
                checked = true;
            }
            attempts(task, assistant, package, tell)?
        } else {
            Outcome::Waiting {
                why: package.function.stops.clone(),
            }
        };
        ended.push((name, outcome));
    }
    Ok(Finished(ended))
}

/// The packages in the order they are finished: a function goes after those it calls, and those that are begun go before.
fn in_order(mut packages: Vec<Package>) -> Vec<Package> {
    packages.sort_by_key(|p| (!p.function.begun, p.name()));
    let mut ordered: Vec<Package> = Vec::with_capacity(packages.len());
    while !packages.is_empty() {
        let is_left = |name: &String| packages.iter().any(|p| p.name() == *name);
        let ready = packages
            .iter()
            .position(|p| !p.function.after.iter().any(is_left));
        ordered.push(packages.remove(ready.unwrap_or_default()));
    }
    ordered
}

/// Tries a function until an answer passes or the attempts end.
fn attempts(task: &Task, assistant: &str, package: &Package, tell: &mut dyn FnMut(&str)) -> Result<Outcome> {
    let name = package.name();
    let beside = task
        .work
        .join(&package.function.module)
        .join(format!("{}.refused.txt", package.function.name));
    let mut refused: Option<Refused> = None;
    for attempt in 1..=task.attempts {
        tell(&format!("{name}: attempt {attempt} of {}.", task.attempts));
        let before = read(&task.plugin)?;
        let asked = Asked {
            package: package.with_helpers_of(&before),
            present: before.get(&package.function.file).map_or("", String::as_str),
            attempt,
            refused: refused.as_ref(),
        };
        let asked = serde_json::to_string_pretty(&asked).map_err(|e| Failure::at(&name, e))?;
        let ran = command::run(assistant, &task.plugin, &asked, task.limit)?;
        let after = read(&task.plugin)?;
        let why = if after == before {
            tried(task, package, &before, &ran)?
        } else {
            Some("The assistant changed the files of the plugin: it has to answer a diff.".to_owned())
        };
        let Some(why) = why else {
            if beside.exists() {
                std::fs::remove_file(&beside).map_err(|e| Failure::at(beside.display(), e))?;
            }
            return Ok(match state(&read(&task.plugin)?, package)? {
                State::Gone => Outcome::Gone,
                _ => Outcome::Now { attempt },
            });
        };
        write(&task.plugin, &before)?;
        let text = format!("{why}\n\n{}\n", ran.answer.trim_end());
        std::fs::write(&beside, text).map_err(|e| Failure::at(beside.display(), e))?;
        refused = Some(Refused {
            answer: ran.answer,
            why,
        });
    }
    let why = refused.map_or_else(|| "it was not tried".to_owned(), |r| r.why);
    Ok(Outcome::Waiting { why })
}

/// Puts an answer on the plugin and checks it; answers why it does not pass, or nothing when it does.
fn tried(
    task: &Task,
    package: &Package,
    before: &BTreeMap<String, String>,
    ran: &Ran,
) -> Result<Option<String>> {
    if !ran.well {
        return Ok(Some(format!("The assistant failed: {}", ran.told())));
    }
    let mut after = match patch::apply(before, &ran.answer, &package.may_need) {
        Ok(after) => after,
        Err(why) => return Ok(Some(format!("The answer cannot be put on the plugin: {why}"))),
    };
    let state = state(&after, package).unwrap_or(State::Waits);
    if state == State::Waits {
        return Ok(Some(format!(
            "`{}` is not there or calls `waiting` still.",
            package.function.name
        )));
    }
    let (had, has) = (tests(before), tests(&after));
    if let Some(lost) = had.difference(&has).next() {
        return Ok(Some(format!("The test `{lost}` is not there any more.")));
    }
    if had.len() == has.len() && state != State::Gone {
        return Ok(Some("The answer adds no test.".to_owned()));
    }
    tidy::tidy(&mut after);
    write(&task.plugin, &after)?;
    failure(task)
}

/// Runs the checks; answers what the first one that fails says.
fn failure(task: &Task) -> Result<Option<String>> {
    let usual: Vec<String> = CHECKS.iter().map(|&check| check.to_owned()).collect();
    let checks = if task.checks.is_empty() {
        &usual
    } else {
        &task.checks
    };
    for check in checks {
        let ran = command::run(check, &task.plugin, "", task.limit)?;
        if !ran.well {
            return Ok(Some(format!("`{check}` fails:\n{}", ran.told())));
        }
    }
    Ok(None)
}

/// How a function is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// It waits for somebody.
    Waits,
    /// It is written.
    Whole,
    /// It was taken out.
    Gone,
}

/// How the function of a package is in some files.
fn state(files: &BTreeMap<String, String>, package: &Package) -> Result<State> {
    let wanted = &package.function;
    let Some(text) = files.get(&wanted.file) else {
        return if package.may_go {
            Ok(State::Gone)
        } else {
            Err(Failure::at(&wanted.file, "the plugin has no such file"))
        };
    };
    match place::of(text, &wanted.name) {
        Some(found) if text[found.clone()].contains("waiting(") => Ok(State::Waits),
        Some(_) => Ok(State::Whole),
        None if package.may_go => Ok(State::Gone),
        None => Err(Failure::at(
            &wanted.file,
            format!("it has no function `{}`", wanted.name),
        )),
    }
}

/// The tests of some files: the path and the name of each one.
fn tests(files: &BTreeMap<String, String>) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (path, text) in files.iter().filter(|(path, _)| path.starts_with("tests/")) {
        let mut marked = false;
        for line in text.lines().map(str::trim) {
            if line.starts_with("#[test]") || line.starts_with("#[tokio::test") {
                marked = true;
            } else if let (true, Some((_, rest))) = (marked, line.split_once("fn ")) {
                let name = rest.split('(').next().unwrap_or_default();
                found.insert(format!("{path}: {name}"));
                marked = false;
            }
        }
    }
    found
}

/// The packages of a folder.
fn packages(work: &Path) -> Result<Vec<Package>> {
    let mut found = Vec::new();
    for path in paths(work)? {
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|e| Failure::at(path.display(), e))?;
        let package: Package = serde_json::from_str(&text).map_err(|e| Failure::at(path.display(), e))?;
        if package.format != FORMAT {
            return Err(Failure::at(
                path.display(),
                "it was written by another version of the converter: convert the plugin again",
            ));
        }
        found.push(package);
    }
    Ok(found)
}

/// The files under a folder, and under those inside it.
fn paths(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|e| Failure::at(folder.display(), e))? {
            let path = entry.map_err(|e| Failure::at(folder.display(), e))?.path();
            if path.is_dir() {
                folders.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The files of a plugin that an answer may change, by path; what is not a text stays out.
fn read(plugin: &Path) -> Result<BTreeMap<String, String>> {
    let mut files = BTreeMap::new();
    for name in patch::DECLARED {
        if let Ok(text) = std::fs::read_to_string(plugin.join(name)) {
            files.insert(name.to_owned(), text);
        }
    }
    for folder in FOLDERS.iter().map(|f| plugin.join(f)).filter(|f| f.is_dir()) {
        for path in paths(&folder)? {
            let bytes = std::fs::read(&path).map_err(|e| Failure::at(path.display(), e))?;
            let (Ok(text), Ok(name)) = (String::from_utf8(bytes), path.strip_prefix(plugin)) else {
                continue;
            };
            files.insert(name.to_string_lossy().replace('\\', "/"), text);
        }
    }
    Ok(files)
}

/// Leaves the files of a plugin as some are: writes those that differ and takes away those that are not among them.
fn write(plugin: &Path, files: &BTreeMap<String, String>) -> Result<()> {
    let now = read(plugin)?;
    for name in now.keys().filter(|name| !files.contains_key(*name)) {
        let path = plugin.join(name);
        std::fs::remove_file(&path).map_err(|e| Failure::at(path.display(), e))?;
    }
    for (name, text) in files.iter().filter(|(name, text)| now.get(*name) != Some(*text)) {
        let path = plugin.join(name);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|e| Failure::at(folder.display(), e))?;
        }
        std::fs::write(&path, text).map_err(|e| Failure::at(path.display(), e))?;
    }
    Ok(())
}
