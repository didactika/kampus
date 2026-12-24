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

//! The command line of the converter.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use moodle2kampus::analysis::{self, Parsed};
use moodle2kampus::conversion::{self, Conversion};
use moodle2kampus::equivalence::Table;
use moodle2kampus::failure::{Failure, Result};
use moodle2kampus::source::{Limits, Source};
use moodle2kampus::write::Form;
use moodle2kampus::{translate, write};
use time::macros::format_description;
use time::{Date, OffsetDateTime};

/// Turns a plugin of Moodle into a plugin of Kampus.
#[derive(Debug, Parser)]
#[command(name = "moodle2kampus", version, about)]
struct Arguments {
    /// What to do.
    #[command(subcommand)]
    command: Command,
}

/// What the converter does.
#[derive(Debug, Subcommand)]
enum Command {
    /// Says what a plugin is, what it holds and what it uses of its platform.
    Analyse {
        /// The folder or the zip of the plugin.
        plugin: PathBuf,
        /// How to write it.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Turns a plugin into one of Kampus, with a report of what is left.
    Convert(Convert),
}

/// What a conversion takes.
#[derive(Debug, Args)]
struct Convert {
    /// The folder or the zip of the plugin.
    plugin: PathBuf,
    /// The folder to write: the plugin in `plugin` and the report in `report`.
    #[arg(long)]
    out: PathBuf,
    /// Writes a plugin that a running campus installs, in place of a crate that is built with it.
    #[arg(long)]
    installable: bool,
    /// The version whose tables are in the campus already: each later one is an upgrade step of its own.
    #[arg(long, value_name = "VERSION")]
    from: Option<i64>,
    /// The way from the folder of a native plugin to that of the repository of Kampus.
    #[arg(long, value_name = "FOLDER", default_value = "../../../..")]
    kampus: String,
    /// Who publishes an installable plugin, as a domain written backwards.
    #[arg(long, value_name = "DOMAIN", default_value = "org.example")]
    publisher: String,
    /// The day of the conversion; today without it.
    #[arg(long, value_parser = day)]
    date: Option<Date>,
}

/// A day, as `2026-12-24`.
fn day(text: &str) -> std::result::Result<Date, time::error::Parse> {
    Date::parse(text, format_description!("[year]-[month]-[day]"))
}

/// How an analysis is written.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum Format {
    /// For people.
    Text,
    /// For programs.
    Json,
}

/// Runs the command.
fn run(arguments: Arguments) -> Result<String> {
    match arguments.command {
        Command::Analyse { plugin, format } => {
            let parsed = Parsed::new(Source::read(&plugin, Limits::default())?);
            let analysis = analysis::analyse(&parsed, &Table::load()?)?;
            match format {
                Format::Text => Ok(analysis::render(&analysis)),
                Format::Json => serde_json::to_string_pretty(&analysis)
                    .map(|text| text + "\n")
                    .map_err(|e| Failure::at("the analysis", e)),
            }
        }
        Command::Convert(chosen) => convert(&chosen),
    }
}

/// Converts a plugin, and says what was done and what to do now.
fn convert(chosen: &Convert) -> Result<String> {
    let date = chosen.date.unwrap_or_else(|| OffsetDateTime::now_utc().date());
    let options = conversion::Options {
        translate: translate::Options { from: chosen.from },
        write: write::Options {
            form: if chosen.installable {
                Form::Installable
            } else {
                Form::Native
            },
            kampus: chosen.kampus.clone(),
            date: date.to_string(),
            publisher: chosen.publisher.clone(),
        },
    };
    let done = conversion::convert(&chosen.plugin, &options)?;
    let plugin = done.save(&chosen.out)?;
    Ok(said(&done, options.write.form, &plugin, &chosen.out))
}

/// What a conversion says when it ends.
fn said(done: &Conversion, form: Form, plugin: &Path, out: &Path) -> String {
    let (identity, estimate) = (&done.model.identity, &done.report.estimate);
    let next = match form {
        Form::Native => format!(
            "Copy it to crates/{}/plugins/{} of the repository of Kampus and build it.",
            identity.kind, identity.name
        ),
        Form::Installable => "Write its component with the SDK and put it in the package.".to_owned(),
    };
    format!(
        "{} is {} now, in {}. {next}\n{} % is done; between {} and {} hours of a person are left: {} things to do and {} to \
         check, in {}.\n",
        identity.source,
        identity.component,
        plugin.display(),
        estimate.done,
        estimate.hours_from,
        estimate.hours_to,
        done.report.to_do.len(),
        done.report.to_check.len(),
        out.join(conversion::REPORT).join("report.html").display()
    )
}

/// Runs the converter.
fn main() -> ExitCode {
    match run(Arguments::parse()) {
        Ok(text) => {
            let _ = std::io::stdout().write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(failure) => {
            let _ = writeln!(std::io::stderr(), "{failure}");
            ExitCode::FAILURE
        }
    }
}
