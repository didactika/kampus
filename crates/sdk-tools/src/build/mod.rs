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
// @package   kampus-sdk-tools
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! From the folder of a plugin to its package: its code is compiled to WebAssembly by cargo, made a component of the
//! world it exports, and joined with its manifest, its texts and its icons.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use kampus_common::Error;
use kampus_plugin_host::manifest;
use kampus_plugin_host::package::{self, COMPONENT, Package, PublisherKey};
use serde_json::Value;
use wit_component::ComponentEncoder;

/// The target of cargo a plugin is compiled to: WebAssembly with no system under it.
pub const TARGET: &str = "wasm32-unknown-unknown";

/// Why a plugin was not built.
#[derive(Debug)]
pub enum Unbuilt {
    /// A file could not be read.
    File(PathBuf, std::io::Error),
    /// The compiler is not there, or did not finish. What it says was shown.
    Compiler(String),
    /// Its code is not a component of the campus.
    Component(String),
    /// The campus would refuse its package.
    Refused(Error),
}

impl fmt::Display for Unbuilt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(path, error) => write!(f, "{}: {error}", path.display()),
            Self::Compiler(reason) => write!(f, "the code was not compiled: {reason}"),
            Self::Component(reason) => write!(f, "the code is not a plugin: {reason}"),
            Self::Refused(error) => {
                write!(f, "a campus would refuse it: {}", error.code())?;
                for field in error.fields() {
                    write!(f, "\n  {}: {}", field.field, field.rule)?;
                }
                for (name, value) in error.params() {
                    write!(f, "\n  {name}: {value}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for Unbuilt {}

/// Compiles the plugin in a folder and makes its component.
///
/// # Errors
///
/// [`Unbuilt`] when it does not compile or is not a plugin.
pub fn component(folder: &Path) -> Result<Vec<u8>, Unbuilt> {
    let module = compiled(folder)?;
    let module = std::fs::read(&module).map_err(|error| Unbuilt::File(module, error))?;
    ComponentEncoder::default()
        .validate(true)
        .module(&module)
        .and_then(ComponentEncoder::encode)
        .map_err(|error| Unbuilt::Component(format!("{error:#}")))
}

/// The module cargo makes of the plugin in a folder.
fn compiled(folder: &Path) -> Result<PathBuf, Unbuilt> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let folder = std::path::absolute(folder).map_err(|error| Unbuilt::File(folder.to_owned(), error))?;
    let manifest = folder.join("Cargo.toml");
    let made = Command::new(cargo)
        .current_dir(&folder)
        .args(["build", "--lib", "--release", "--target", TARGET])
        .args(["--message-format", "json-render-diagnostics", "--manifest-path"])
        .arg(&manifest)
        .args(["--config", "profile.release.opt-level=\"s\""])
        .args(["--config", "profile.release.lto=true"])
        .args(["--config", "profile.release.codegen-units=1"])
        .args(["--config", "profile.release.panic=\"abort\""])
        .args(["--config", "profile.release.debug=false"])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| Unbuilt::Compiler(error.to_string()))?;
    if !made.status.success() {
        return Err(Unbuilt::Compiler(format!(
            "cargo ended with {}; `rustup target add {TARGET}` gives it the target it needs",
            made.status
        )));
    }
    artifact(&made.stdout, &manifest)
        .ok_or_else(|| Unbuilt::Compiler("the library is not of the type `cdylib`".to_owned()))
}

/// The WebAssembly module of a package among what cargo says it made.
fn artifact(said: &[u8], manifest: &Path) -> Option<PathBuf> {
    let wanted = manifest.canonicalize().ok()?;
    said.split(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .filter(|message| message["reason"] == "compiler-artifact")
        .filter(|message| {
            message["manifest_path"]
                .as_str()
                .and_then(|path| Path::new(path).canonicalize().ok())
                .is_some_and(|path| path == wanted)
        })
        .find_map(|message| {
            message["filenames"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .find(|name| Path::new(name).extension().is_some_and(|e| e == "wasm"))
                .map(PathBuf::from)
        })
}

/// The files of a plugin that go in its package, besides its component.
fn files(folder: &Path) -> Result<BTreeMap<String, Vec<u8>>, Unbuilt> {
    let read = |path: PathBuf| std::fs::read(&path).map_err(|error| Unbuilt::File(path, error));
    let mut files = BTreeMap::from([(manifest::FILE.to_owned(), read(folder.join(manifest::FILE))?)]);
    for (kind, extension) in [("strings", "json"), ("icons", "svg")] {
        let Ok(entries) = std::fs::read_dir(folder.join(kind)) else {
            continue;
        };
        for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
            if path.extension().is_some_and(|e| e == extension)
                && let Some(name) = path.file_name().and_then(|n| n.to_str())
            {
                files.insert(format!("{kind}/{name}"), read(path.clone())?);
            }
        }
    }
    Ok(files)
}

/// Builds the package of the plugin in a folder, signed when there is a key, as a campus would accept it.
///
/// # Errors
///
/// [`Unbuilt`], with everything a campus would say of it.
pub fn package(folder: &Path, key: Option<&PublisherKey>) -> Result<Vec<u8>, Unbuilt> {
    let mut files = files(folder)?;
    files.insert(COMPONENT.to_owned(), component(folder)?);
    package::pack(&files, key).map_err(Unbuilt::Refused)
}

/// Builds the plugin in a folder and reads its package back, as a campus does.
///
/// # Errors
///
/// As [`package()`].
pub fn read(folder: &Path) -> Result<Package, Unbuilt> {
    Package::read(&package(folder, None)?).map_err(Unbuilt::Refused)
}
