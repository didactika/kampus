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

//! Tries the converter on many plugins at once: converts each one, builds them with Kampus, installs them in a campus
//! and takes them out again. What it says of each one stays, so that it can be stopped and go on.

mod campus;
mod cargo;
mod found;
mod summary;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::conversion::{self, Conversion};
use crate::failure::{Failure, Result};
use crate::model::LogicState;
use crate::translate::is_of_kampus;
use crate::work::command;
use crate::write;

pub use found::{Found, find};
pub use summary::summary;

/// The folder of what is said of each plugin, inside the one of the suite.
const RESULTS: &str = "results";

/// The folder where the plugins are built, inside the one of the suite.
const BUILD: &str = "build";

/// How many lines are kept of what is said of a plugin.
const SAID: usize = 200;

/// What is asked of the suite.
#[derive(Debug, Clone)]
pub struct Task {
    /// The folder with the plugins.
    pub plugins: PathBuf,
    /// The folder of the suite: what it says and where it builds.
    pub out: PathBuf,
    /// The repository of Kampus.
    pub kampus: PathBuf,
    /// How many plugins are built together.
    pub size: usize,
    /// How long a command may take.
    pub limit: Duration,
    /// What builds and tests them.
    pub commands: Commands,
}

/// The commands of the suite, run in the folder where the plugins are built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commands {
    /// Builds each plugin and goes on when one does not build.
    pub build: String,
    /// Looks for what a linter finds.
    pub lint: String,
    /// Installs each plugin in a campus and takes it out.
    pub install: String,
}

impl Default for Commands {
    fn default() -> Self {
        Self {
            build: "CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-../target} cargo check --workspace --keep-going --message-format short 2>&1".to_owned(),
            lint: "CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-../target} cargo clippy --workspace --keep-going --message-format short 2>&1".to_owned(),
            install: "CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-../target} cargo test --package suite-campus --no-fail-fast 2>&1".to_owned(),
        }
    }
}

/// What is known of a plugin after trying it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tried {
    /// Its folder among the plugins.
    pub plugin: String,
    /// Its type in Kampus.
    pub kind: String,
    /// Its name in Kampus.
    pub component: String,
    /// Why it was not tried, or not converted; empty when it was.
    pub refused: String,
    /// Its functions that are written whole.
    pub written: usize,
    /// Those that begin and stop.
    pub begun: usize,
    /// Those that wait.
    pub waiting: usize,
    /// Its tables.
    pub tables: usize,
    /// Whether it builds.
    pub builds: bool,
    /// How many things the linter finds in it.
    pub findings: usize,
    /// Whether it keeps the rules of its type.
    pub keeps: bool,
    /// Whether a campus installs it and takes it out, leaving nothing.
    pub installs: bool,
    /// What the compiler, the linter and the tests say of it.
    pub said: Vec<String>,
}

/// Tries every plugin that was not tried yet, and answers what is known of all of them.
///
/// # Errors
///
/// When the folder has no plugin, or something cannot be read, written or run.
pub fn suite(task: &Task, tell: &mut dyn FnMut(&str)) -> Result<Vec<Tried>> {
    let plugins = find(&task.plugins)?;
    if plugins.is_empty() {
        return Err(Failure::at(task.plugins.display(), "there is no plugin there"));
    }
    let results = task.out.join(RESULTS);
    std::fs::create_dir_all(&results).map_err(|e| Failure::at(results.display(), e))?;
    let mut known = Vec::with_capacity(plugins.len());
    let mut left = Vec::new();
    for plugin in &plugins {
        match read(&results, plugin)? {
            Some(tried) => known.push(tried),
            None => left.push(plugin),
        }
    }
    let groups = left.chunks(task.size.max(1));
    let count = groups.len();
    for (position, group) in groups.enumerate() {
        tell(&format!(
            "Part {} of {count}: {} plugins.",
            position + 1,
            group.len()
        ));
        let tried = part(task, group)?;
        for (plugin, tried) in group.iter().zip(&tried) {
            let path = results.join(plugin.file());
            let text = serde_json::to_string_pretty(tried).map_err(|e| Failure::at(path.display(), e))?;
            std::fs::write(&path, text + "\n").map_err(|e| Failure::at(path.display(), e))?;
        }
        known.extend(tried);
    }
    known.sort_by(|a, b| a.plugin.cmp(&b.plugin));
    Ok(known)
}

/// What was said of a plugin before.
fn read(results: &Path, plugin: &Found) -> Result<Option<Tried>> {
    let path = results.join(plugin.file());
    if !path.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| Failure::at(path.display(), e))?;
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|e| Failure::at(path.display(), e))
}

/// Tries some plugins together.
fn part(task: &Task, plugins: &[&Found]) -> Result<Vec<Tried>> {
    let build = task.out.join(BUILD);
    if build.exists() {
        std::fs::remove_dir_all(&build).map_err(|e| Failure::at(build.display(), e))?;
    }
    let kampus = std::path::absolute(&task.kampus).map_err(|e| Failure::at(task.kampus.display(), e))?;
    let options = conversion::Options {
        write: write::Options {
            kampus: slashes(&kampus),
            ..write::Options::default()
        },
        ..conversion::Options::default()
    };
    let mut tried = Vec::with_capacity(plugins.len());
    for plugin in plugins {
        let mut said = Tried {
            plugin: plugin.path.clone(),
            ..Tried::default()
        };
        match conversion::convert(&task.plugins.join(&plugin.path), &options) {
            Ok(done) => {
                counted(&mut said, &done);
                if is_of_kampus(&said.component) {
                    "Kampus brings a plugin with its name".clone_into(&mut said.refused);
                } else if tried.iter().any(|t: &Tried| t.component == said.component) {
                    "another plugin of the same part has its name".clone_into(&mut said.refused);
                } else {
                    done.written
                        .plugin
                        .save(&build.join(campus::PLUGINS).join(&said.component))?;
                }
            }
            Err(why) => said.refused = why.to_string(),
        }
        tried.push(said);
    }
    if tried.iter().any(|t| t.refused.is_empty()) {
        built(task, &build, &kampus, &mut tried)?;
    }
    Ok(tried)
}

/// Counts what a conversion wrote.
fn counted(said: &mut Tried, done: &Conversion) {
    let state = |state| {
        done.model
            .pieces
            .iter()
            .filter(|p| p.logic.state == state)
            .count()
    };
    let identity = &done.model.identity;
    identity.kind.clone_into(&mut said.kind);
    said.component.clone_from(&identity.component);
    said.written = state(LogicState::Written);
    said.begun = state(LogicState::Partly);
    said.waiting = state(LogicState::Waiting);
    said.tables = done.model.tables_now().len();
}

/// Builds the plugins that were converted, and installs those that build.
fn built(task: &Task, build: &Path, kampus: &Path, tried: &mut [Tried]) -> Result<()> {
    let run = |command: &str| command::run(command, build, "", task.limit);
    let converted: Vec<&Tried> = tried.iter().filter(|t| t.refused.is_empty()).collect();
    campus::workspace(kampus, &converted)?.save(build)?;
    let output = run(&task.commands.build)?;
    let broken = cargo::broken(&output.answer);
    if !output.well && broken.is_empty() {
        return Err(Failure::at("the plugins cannot be built", output.told()));
    }
    let mut errors = cargo::places(&output.answer);
    for said in tried.iter_mut().filter(|t| t.refused.is_empty()) {
        said.builds = !broken.contains(&campus::package(&said.component));
        if !said.builds {
            said.said = errors.remove(&said.component).unwrap_or_default();
            said.said.truncate(SAID);
            let folder = build.join(campus::PLUGINS).join(&said.component);
            std::fs::remove_dir_all(&folder).map_err(|e| Failure::at(folder.display(), e))?;
        }
    }
    let builds: Vec<&Tried> = tried.iter().filter(|t| t.builds).collect();
    if builds.is_empty() {
        return Ok(());
    }
    campus::workspace(kampus, &builds)?.save(build)?;
    campus::campus(kampus, &builds)?.save(build)?;
    let mut findings = cargo::places(&run(&task.commands.lint)?.answer);
    let output = run(&task.commands.install)?;
    let ended: BTreeMap<String, bool> = cargo::tests(&output.answer);
    if ended.is_empty() {
        return Err(Failure::at(
            "the campus of the suite cannot be built",
            output.told(),
        ));
    }
    let mut failures = cargo::failures(&output.answer);
    for said in tried.iter_mut().filter(|t| t.builds) {
        let passes = |test: &str| ended.get(&format!("{}::{test}", said.component)) == Some(&true);
        said.said = findings.remove(&said.component).unwrap_or_default();
        said.findings = said.said.len();
        said.said
            .extend(failures.remove(&said.component).unwrap_or_default());
        said.said.truncate(SAID);
        said.keeps = passes(campus::KEEPS);
        said.installs = passes(campus::INSTALLS);
    }
    Ok(())
}

/// A path with the slashes Cargo takes everywhere.
fn slashes(path: &Path) -> String {
    path.to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('\\', "/")
}
