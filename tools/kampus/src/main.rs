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

//! The command line of whoever writes plugins that are installed on a running campus.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use clap::{Args, Parser, Subcommand, ValueEnum};
use kampus_plugin_host::Package;
use kampus_plugin_host::manifest::PluginType;
use kampus_plugin_host::package::{PublisherKey, generate_key};
use kampus_sdk_tools::build;
use kampus_sdk_tools::start::{New, Source};

/// What a command ends in: what it says, or why it did not do it.
type Said = Result<String, String>;

/// Writes plugins for Kampus.
#[derive(Debug, Parser)]
#[command(name = "kampus", version, about)]
struct Arguments {
    /// What to work on.
    #[command(subcommand)]
    subject: Subject,
}

/// What the tool works on.
#[derive(Debug, Subcommand)]
enum Subject {
    /// Plugins that are installed on a running campus.
    #[command(subcommand)]
    Plugin(Work),
}

/// What is done with a plugin.
#[derive(Debug, Subcommand)]
enum Work {
    /// Starts a plugin that works, to be changed into another.
    New(Start),
    /// Runs the tests of a plugin on a campus in memory.
    Test {
        /// The folder of the plugin.
        #[arg(default_value = ".")]
        folder: PathBuf,
        /// Only the tests whose name has this in it, and what else the tests take, after `--`.
        #[arg(last = true)]
        only: Vec<String>,
    },
    /// Makes the package a campus installs.
    Pack {
        /// The folder of the plugin.
        #[arg(default_value = ".")]
        folder: PathBuf,
        /// The file with the key of the publisher; without it the package is not signed, and only a campus for tests
        /// takes it.
        #[arg(long, value_name = "FILE")]
        key: Option<PathBuf>,
        /// The package to write; `<type>_<name>-<version>.kplugin` without it.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Makes the key a publisher signs with, and says the public one, which each campus is given.
    Key {
        /// The file to write it in. Whoever has it publishes as you.
        file: PathBuf,
    },
    /// Says what a package is and what it asks for, as a campus would.
    Show {
        /// The package.
        package: PathBuf,
    },
}

/// What a new plugin is.
#[derive(Debug, Args)]
struct Start {
    /// Its type.
    #[arg(value_enum)]
    kind: Kind,
    /// Its name among the plugins of its type, in lower-case letters, digits and `_`.
    name: String,
    /// What people call it; its name without it.
    #[arg(long)]
    title: Option<String>,
    /// Who publishes it, as a domain written backwards.
    #[arg(long, value_name = "DOMAIN", default_value = "org.example")]
    publisher: String,
    /// The folder to write; `<type>_<name>` without it.
    #[arg(long, value_name = "FOLDER")]
    folder: Option<PathBuf>,
    /// A folder with the repository of Kampus to take the SDK from; the release of this tool without it.
    #[arg(long, value_name = "FOLDER")]
    kampus: Option<PathBuf>,
}

/// The types of plugin that are started.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum Kind {
    /// Something shown on the pages arranged as a grid.
    Widget,
    /// Pages of its own, and work in the background.
    Local,
}

fn main() -> ExitCode {
    let Arguments {
        subject: Subject::Plugin(work),
    } = Arguments::parse();
    let said = match work {
        Work::New(start) => new(start),
        Work::Test { folder, only } => test(&folder, &only),
        Work::Pack { folder, key, out } => pack(&folder, key.as_deref(), out),
        Work::Key { file } => key(&file),
        Work::Show { package } => show(&package),
    };
    let (text, code) = match said {
        Ok(text) => (text, ExitCode::SUCCESS),
        Err(text) => (text, ExitCode::FAILURE),
    };
    let written = if code == ExitCode::SUCCESS {
        writeln!(std::io::stdout(), "{text}")
    } else {
        writeln!(std::io::stderr(), "{text}")
    };
    if written.is_err() { ExitCode::FAILURE } else { code }
}

/// Starts a plugin.
fn new(start: Start) -> Said {
    let kind = match start.kind {
        Kind::Widget => PluginType::Widget,
        Kind::Local => PluginType::Local,
    };
    let source = match start.kampus {
        Some(folder) => {
            let folder =
                std::path::absolute(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
            if !folder.join("crates/sdk/Cargo.toml").is_file() {
                return Err(format!("{} is not the repository of Kampus", folder.display()));
            }
            Source::Folder(folder)
        }
        None => Source::Release(format!("release/{}", env!("CARGO_PKG_VERSION"))),
    };
    let folder = start
        .folder
        .unwrap_or_else(|| PathBuf::from(format!("{}_{}", kind.as_str(), start.name)));
    let plugin = New {
        kind,
        title: start.title.unwrap_or_else(|| titled(&start.name)),
        name: start.name,
        publisher: start.publisher,
        source,
    };
    plugin.write(&folder).map_err(|error| error.to_string())?;
    Ok(format!(
        "{} is ready. Try `kampus plugin test {}`.",
        folder.display(),
        folder.display()
    ))
}

/// What people call a plugin with a name: `class_notes` is `Class notes`.
fn titled(name: &str) -> String {
    let spaced = name.replace('_', " ");
    let mut letters = spaced.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// Runs the tests of a plugin, or those that are named.
fn test(folder: &Path, only: &[String]) -> Said {
    let status = Command::new("cargo")
        .arg("test")
        .args(only)
        .current_dir(folder)
        .status()
        .map_err(|error| format!("cargo: {error}"))?;
    if status.success() {
        Ok("The tests pass.".to_owned())
    } else {
        Err("The tests did not pass: cargo says why above.".to_owned())
    }
}

/// Makes the package of a plugin.
fn pack(folder: &Path, key: Option<&Path>, out: Option<PathBuf>) -> Said {
    let key = key
        .map(|file| {
            let text =
                std::fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))?;
            PublisherKey::read(&text).map_err(|_| format!("{} is not the key of a publisher", file.display()))
        })
        .transpose()?;
    let archive = build::package(folder, key.as_ref()).map_err(|error| error.to_string())?;
    let package = Package::read(&archive).map_err(|error| error.with_causes())?;
    let out = out.unwrap_or_else(|| {
        let manifest = &package.manifest;
        PathBuf::from(format!(
            "{}-{}.kplugin",
            manifest.component(),
            manifest.plugin.version
        ))
    });
    std::fs::write(&out, &archive).map_err(|error| format!("{}: {error}", out.display()))?;
    Ok(format!(
        "{}\n{} ({} KiB)",
        described(&package),
        out.display(),
        archive.len().div_ceil(1024)
    ))
}

/// Makes the key of a publisher in a file that only its owner reads.
fn key(file: &Path) -> Said {
    let secret = generate_key().map_err(|error| error.with_causes())?;
    let public = PublisherKey::read(&secret)
        .map_err(|error| error.with_causes())?
        .public();
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    options
        .open(file)
        .and_then(|mut opened| writeln!(opened, "{secret}"))
        .map_err(|error| format!("{}: {error}", file.display()))?;
    Ok(format!(
        "The key is in {}: keep a copy, and show it to nobody.\nThe public key, for each campus: {public}",
        file.display()
    ))
}

/// Says what a package is.
fn show(file: &Path) -> Said {
    let archive = std::fs::read(file).map_err(|error| format!("{}: {error}", file.display()))?;
    let package = Package::read(&archive).map_err(|error| {
        let fields: Vec<String> = error
            .fields()
            .iter()
            .map(|f| format!("{}: {}", f.field, f.rule))
            .collect();
        format!(
            "{} is not a package a campus takes: {}",
            file.display(),
            fields.join(", ")
        )
    })?;
    Ok(described(&package))
}

/// What a package is, whose, and what it asks for.
fn described(package: &Package) -> String {
    let plugin = &package.manifest.plugin;
    let mut text = format!(
        "{} {} of {}",
        package.manifest.component(),
        plugin.version,
        plugin.publisher
    );
    text.push_str(if package.signature.is_some() {
        ", signed"
    } else {
        ", not signed"
    });
    for capability in package.manifest.requested() {
        let reason = package
            .manifest
            .capabilities
            .get(&capability.to_string())
            .map_or("", String::as_str);
        let _ = write!(
            text,
            "\n  {capability} ({} risk): {reason}",
            capability.risk().as_str()
        );
    }
    text
}
