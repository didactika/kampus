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

//! A new plugin to start from: the sample of its type under another name, which has something to show, something to
//! keep, something to do and its tests.

use std::fmt;
use std::path::{Path, PathBuf};

use kampus_common::Error;
use kampus_plugin_host::Manifest;
use kampus_plugin_host::manifest::PluginType;

/// The files of a sample, with their place in the plugin.
macro_rules! sample {
    ($name:literal) => {
        &[
            (
                "kampus-plugin.toml",
                include_str!(concat!(
                    "../../../../samples/plugins/",
                    $name,
                    "/kampus-plugin.toml"
                )),
            ),
            (
                "src/lib.rs",
                include_str!(concat!("../../../../samples/plugins/", $name, "/src/lib.rs")),
            ),
            (
                "tests/plugin.rs",
                include_str!(concat!("../../../../samples/plugins/", $name, "/tests/plugin.rs")),
            ),
            (
                "strings/en.json",
                include_str!(concat!("../../../../samples/plugins/", $name, "/strings/en.json")),
            ),
            (
                "strings/es.json",
                include_str!(concat!("../../../../samples/plugins/", $name, "/strings/es.json")),
            ),
            (
                "icons/plugin.svg",
                include_str!(concat!(
                    "../../../../samples/plugins/",
                    $name,
                    "/icons/plugin.svg"
                )),
            ),
        ]
    };
}

/// A sample: its type, its name and its files.
struct Sample(PluginType, &'static str, &'static [(&'static str, &'static str)]);

/// The sample of each type of plugin that is started from.
const SAMPLES: &[Sample] = &[
    Sample(PluginType::Widget, "reminders", sample!("widget_reminders")),
    Sample(PluginType::Local, "suggestions", sample!("local_suggestions")),
];

/// The versions Kampus is tested with, which a new plugin starts from; cargo takes out those it does not use.
const LOCK: &str = include_str!("../../../../Cargo.lock");

/// Where a plugin takes `kampus-sdk` from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The repository of Kampus, at the branch of a release, such as `release/0.1.0`.
    Release(String),
    /// A folder with the repository of Kampus.
    Folder(PathBuf),
}

/// What a new plugin is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct New {
    /// Its type.
    pub kind: PluginType,
    /// Its name among the plugins of its type, such as `notes`.
    pub name: String,
    /// What people call it.
    pub title: String,
    /// Who publishes it, as a domain written backwards, such as `org.example`.
    pub publisher: String,
    /// Where it takes `kampus-sdk` from.
    pub source: Source,
}

/// Why a plugin was not started.
#[derive(Debug)]
pub enum Unstarted {
    /// There is no sample of its type.
    Type(PluginType),
    /// Its name, or who publishes it, is not well written.
    Refused(Error),
    /// The folder is there already.
    Taken(PathBuf),
    /// A file could not be written.
    File(PathBuf, std::io::Error),
}

impl fmt::Display for Unstarted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Type(kind) => write!(
                f,
                "a campus does not run installable plugins of the type {} yet",
                kind.as_str()
            ),
            Self::Refused(error) => {
                f.write_str("it would not be a plugin:")?;
                for field in error.fields() {
                    write!(f, " {} ({})", field.field, field.rule)?;
                }
                Ok(())
            }
            Self::Taken(folder) => write!(f, "{} is there already", folder.display()),
            Self::File(path, error) => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for Unstarted {}

impl New {
    /// Its name in the campus.
    fn component(&self) -> String {
        format!("{}_{}", self.kind.as_str(), self.name)
    }

    /// The files of the plugin, by their place in its folder.
    ///
    /// # Errors
    ///
    /// [`Unstarted::Type`] and [`Unstarted::Refused`].
    pub fn files(&self) -> Result<Vec<(String, String)>, Unstarted> {
        let Sample(_, name, files) = SAMPLES
            .iter()
            .find(|sample| sample.0 == self.kind)
            .ok_or(Unstarted::Type(self.kind))?;
        let mut files: Vec<(String, String)> = files
            .iter()
            .map(|(path, content)| ((*path).to_owned(), self.renamed(name, own(content))))
            .collect();
        for (path, content) in &files {
            if path == kampus_plugin_host::manifest::FILE {
                Manifest::parse(content).map_err(Unstarted::Refused)?;
            }
        }
        files.push(("Cargo.toml".to_owned(), self.cargo()));
        files.push(("Cargo.lock".to_owned(), LOCK.to_owned()));
        files.push(("rustfmt.toml".to_owned(), "max_width = 110\n".to_owned()));
        files.push((".gitignore".to_owned(), "/target\n*.key\n*.kplugin\n".to_owned()));
        files.push(("README.md".to_owned(), self.readme()));
        Ok(files)
    }

    /// Writes the plugin in a folder that is not there yet.
    ///
    /// # Errors
    ///
    /// Why it was not started; nothing is written over.
    pub fn write(&self, folder: &Path) -> Result<(), Unstarted> {
        let files = self.files()?;
        if folder.exists() {
            return Err(Unstarted::Taken(folder.to_owned()));
        }
        for (path, content) in files {
            let path = folder.join(path);
            let parent = path.parent().unwrap_or(folder);
            std::fs::create_dir_all(parent)
                .and_then(|()| std::fs::write(&path, content))
                .map_err(|error| Unstarted::File(path, error))?;
        }
        Ok(())
    }

    /// A file of the sample with the names of the new plugin in place of its own.
    fn renamed(&self, sample: &str, content: &str) -> String {
        let kind = self.kind.as_str();
        let component = self.component();
        let titled = |line: &str| {
            let named = format!("  \"{component}.name\": ");
            if line.starts_with(&named) {
                format!("{named}{},", serde_json::Value::from(self.title.as_str()))
            } else {
                line.to_owned()
            }
        };
        let renamed = content
            .replace(&format!("{kind}_{sample}"), &component)
            .replace(
                &format!("org.example.{sample}"),
                &format!("{}.{}", self.publisher, self.name),
            )
            .replace(
                "publisher = \"org.example\"",
                &format!("publisher = \"{}\"", self.publisher),
            )
            .replace(
                &format!("\nname = \"{sample}\"\n"),
                &format!("\nname = \"{}\"\n", self.name),
            )
            .replace(&format!("/local/{sample}"), &format!("/local/{}", self.name));
        let mut lines: Vec<String> = renamed.lines().map(titled).collect();
        lines.push(String::new());
        lines.join("\n")
    }

    /// Its `Cargo.toml`.
    fn cargo(&self) -> String {
        let from = |krate: &str| match &self.source {
            Source::Release(branch) => {
                format!(
                    "{{ git = \"{}\", branch = \"{branch}\" }}",
                    env!("CARGO_PKG_REPOSITORY")
                )
            }
            Source::Folder(folder) => {
                let path = folder.join("crates").join(krate);
                format!("{{ path = {} }}", serde_json::Value::from(path.to_string_lossy()))
            }
        };
        format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2024"
publish = false

[workspace]

[lib]
crate-type = ["cdylib"]
test = false
doctest = false

[[test]]
name = "plugin"

[dependencies]
kampus-sdk = {}
serde = {{ version = "1", features = ["derive"] }}

[dev-dependencies]
kampus-sdk-tools = {}
serde_json = "1"

[profile.dev.package."*"]
debug = false
"#,
            self.component().replace('_', "-"),
            from("sdk"),
            from("sdk-tools"),
        )
    }

    /// Its `README.md`.
    fn readme(&self) -> String {
        format!(
            "# {}\n\n\
             A plugin of [Kampus]({}).\n\n\
             | Command | What it does |\n| --- | --- |\n\
             | `kampus plugin test` | Runs its tests, in `tests/`, on a campus in memory |\n\
             | `kampus plugin pack` | Makes the package a campus installs from *Administration, Plugins* |\n\n\
             What it asks of the campus, what it adds and its tables are in `kampus-plugin.toml`; its texts, in \
             `strings/`, one file per language; its icon, in `icons/plugin.svg`.\n",
            self.title,
            env!("CARGO_PKG_REPOSITORY"),
        )
    }
}

/// A file of a sample without the notice over it, which is of Kampus and not of the new plugin.
fn own(content: &str) -> &str {
    let comment = |line: &str| (line.starts_with("//") && !line.starts_with("//!")) || line.starts_with('#');
    let (mut read, mut end) = (0, 0);
    for line in content.split_inclusive('\n').take_while(|line| comment(line)) {
        read += line.len();
        if line.contains("-----") {
            end = read;
        }
    }
    content[end..].trim_start()
}
