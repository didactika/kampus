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

//! The files of a converted plugin, written from its model: a native plugin, which is a crate of the build, or an
//! installable one. Both share the notice of its files, its texts and its views.

#![allow(
    clippy::format_push_string,
    clippy::format_collect,
    reason = "a writer is its texts, one after another"
)]

mod installable;
mod native;
mod notice;
pub(crate) mod text;
mod web;

pub(crate) use native::{depends, requires};

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Component, Path};
use std::process::{Command, Stdio};

use crate::failure::{Failure, Result};
use crate::model::{Model, Note};

/// What a converted plugin is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// A crate that is built with the campus.
    Native,
    /// A package that a campus installs.
    Installable,
}

/// What whoever writes a plugin chooses.
#[derive(Debug, Clone)]
pub struct Options {
    /// What it is.
    pub form: Form,
    /// The way from its folder to that of the repository of Kampus, for a native one.
    pub kampus: String,
    /// The day of the conversion, as `2026-12-24`.
    pub date: String,
    /// Who publishes it, as a domain written backwards, for an installable one.
    pub publisher: String,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            form: Form::Native,
            kampus: "../../../..".to_owned(),
            date: String::new(),
            publisher: "org.example".to_owned(),
        }
    }
}

/// The files of a plugin, by path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Files(BTreeMap<String, String>);

impl Files {
    /// Adds a file.
    pub fn add(&mut self, path: impl Into<String>, text: impl Into<String>) {
        self.0.insert(path.into(), text.into());
    }

    /// Every file, by path.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(path, text)| (path.as_str(), text.as_str()))
    }

    /// The text of a file.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&str> {
        self.0.get(path).map(String::as_str)
    }

    /// Gives the files in Rust the form of the repository; without `rustfmt` they stay as they are, and it answers so.
    ///
    /// # Errors
    ///
    /// When `rustfmt` does not understand one of them, which is a fault of the converter.
    pub fn format(&mut self) -> Result<bool> {
        for (path, text) in &mut self.0 {
            if Path::new(path.as_str()).extension().is_none_or(|e| e != "rs") {
                continue;
            }
            match formatted(text) {
                Ok(Some(done)) => *text = done,
                Ok(None) => return Ok(false),
                Err(failure) => return Err(Failure::at(path, failure)),
            }
        }
        Ok(true)
    }

    /// Writes the files under a folder.
    ///
    /// # Errors
    ///
    /// When a path leaves the folder or a file cannot be written.
    pub fn save(&self, folder: &Path) -> Result<()> {
        for (path, text) in &self.0 {
            let inside = Path::new(path);
            if !inside.components().all(|c| matches!(c, Component::Normal(_))) {
                return Err(Failure::at(path, "this path leaves the folder"));
            }
            let whole = folder.join(inside);
            if let Some(parent) = whole.parent() {
                std::fs::create_dir_all(parent).map_err(|e| Failure::at(parent.display(), e))?;
            }
            std::fs::write(&whole, text).map_err(|e| Failure::at(whole.display(), e))?;
        }
        Ok(())
    }
}

/// A file in Rust as `rustfmt` leaves it; none when there is no `rustfmt`.
fn formatted(text: &str) -> Result<Option<String>> {
    let started = Command::new("rustfmt")
        .args([
            "--edition",
            "2024",
            "--config",
            "max_width=110",
            "--emit",
            "stdout",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let Ok(mut child) = started else { return Ok(None) };
    if let Some(mut input) = child.stdin.take() {
        input
            .write_all(text.as_bytes())
            .map_err(|e| Failure::at("rustfmt", e))?;
    }
    let done = child.wait_with_output().map_err(|e| Failure::at("rustfmt", e))?;
    if done.status.success() {
        Ok(Some(String::from_utf8_lossy(&done.stdout).into_owned()))
    } else {
        Err(Failure::at("rustfmt", String::from_utf8_lossy(&done.stderr)))
    }
}

/// What the converter writes.
#[derive(Debug, Clone, Default)]
pub struct Written {
    /// The files of the plugin.
    pub plugin: Files,
    /// The files that go beside it, for whoever finishes it: the views that no package of its type holds.
    pub beside: Files,
    /// What this form of plugin cannot say.
    pub notes: Vec<Note>,
}

/// Writes a converted plugin.
///
/// # Errors
///
/// When what is written in Rust cannot be given its form.
pub fn write(model: &Model, options: &Options) -> Result<Written> {
    let mut written = match options.form {
        Form::Native => native::write(model, options),
        Form::Installable => installable::write(model, options),
    };
    written.plugin.format()?;
    Ok(written)
}
