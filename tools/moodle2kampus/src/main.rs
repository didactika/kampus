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

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use clap::{Args, Parser, Subcommand, ValueEnum};
use moodle2kampus::analysis::{self, Parsed};
use moodle2kampus::conversion::{self, Conversion};
use moodle2kampus::equivalence::Table;
use moodle2kampus::failure::{Failure, Result};
use moodle2kampus::source::{Limits, Source};
use moodle2kampus::suite;
use moodle2kampus::work::{self, Outcome};
use moodle2kampus::write::Form;
use moodle2kampus::{report, translate, write};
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
    /// Finishes the functions a conversion left, with an assistant whose answers are checked, or says which ones wait.
    Finish(Finish),
    /// Says how something of Kampus is called and declared, by the name of a type or of a function.
    Offers {
        /// The names, as `Records` or `set_grades`.
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Converts all the plugins of a folder, builds them with Kampus and installs each one in a campus. What it says of
    /// each plugin stays, so that it goes on where it was stopped.
    Suite(Suite),
}

/// What the suite takes.
#[derive(Debug, Args)]
struct Suite {
    /// The folder with the plugins, in folders or packages, however deep they are.
    plugins: PathBuf,
    /// The folder to write: what is known of each plugin in `results`, and the last ones that were built in `build`.
    #[arg(long)]
    out: PathBuf,
    /// The folder of the repository of Kampus.
    #[arg(long, value_name = "FOLDER", default_value = ".")]
    kampus: PathBuf,
    /// How many plugins are built together.
    #[arg(long, default_value_t = 25)]
    size: usize,
    /// How many seconds a command may take.
    #[arg(long, value_name = "SECONDS", default_value_t = 3600)]
    limit: u64,
}

/// What a conversion takes.
#[derive(Debug, Args)]
struct Convert {
    /// The folder or the zip of the plugin; `-` reads a zip from the standard input.
    plugin: PathBuf,
    /// The folder to write: the plugin in `plugin` and the report in `report`.
    #[arg(long, required_unless_present = "zip")]
    out: Option<PathBuf>,
    /// Writes a zip in the standard output in place of a folder, and the report as Markdown in the standard error.
    #[arg(long, conflicts_with = "out")]
    zip: bool,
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

/// What finishing a plugin takes.
#[derive(Debug, Args)]
struct Finish {
    /// The folder of the converted plugin, where it is built.
    plugin: PathBuf,
    /// The folder of its packages of work, which the conversion wrote.
    #[arg(long, value_name = "FOLDER")]
    work: PathBuf,
    /// A command that reads a package in its standard input and answers a unified diff.
    #[arg(long, value_name = "COMMAND")]
    assistant: Option<String>,
    /// A command that checks an answer in the folder of the plugin, once for each; `cargo fmt`, Clippy and the tests
    /// without it.
    #[arg(long = "check", value_name = "COMMAND")]
    checks: Vec<String>,
    /// Only this function, as `manager::add_item`, once for each.
    #[arg(long, value_name = "FUNCTION")]
    only: Vec<String>,
    /// How many times each function is tried.
    #[arg(long, default_value_t = 3)]
    attempts: usize,
    /// How many seconds a command may take.
    #[arg(long, value_name = "SECONDS", default_value_t = 1800)]
    limit: u64,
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

/// What the program answers.
#[derive(Debug, Default)]
struct Answer {
    /// What goes to its standard output.
    output: Vec<u8>,
    /// What goes to its standard error.
    beside: String,
}

impl From<String> for Answer {
    fn from(text: String) -> Self {
        Self {
            output: text.into_bytes(),
            beside: String::new(),
        }
    }
}

/// Runs the command.
fn run(arguments: Arguments) -> Result<Answer> {
    let text = match arguments.command {
        Command::Convert(chosen) => return convert(&chosen),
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
        Command::Finish(chosen) => finish(chosen),
        Command::Offers { names } => work::offers(&names),
        Command::Suite(chosen) => suite(chosen),
    };
    text.map(Answer::from)
}

/// Converts a plugin, and says what was done and what to do now.
fn convert(chosen: &Convert) -> Result<Answer> {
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
    let done = if chosen.plugin.as_os_str() == "-" {
        conversion::convert_zip("the standard input", &sent()?, &options)?
    } else {
        conversion::convert(&chosen.plugin, &options)?
    };
    let Some(out) = &chosen.out else {
        return Ok(Answer {
            output: done.zip()?,
            beside: report::markdown(&done.report),
        });
    };
    let plugin = done.save(out)?;
    Ok(said(&done, options.write.form, &plugin, out).into())
}

/// The zip of the standard input, never larger than what a plugin may hold.
fn sent() -> Result<Vec<u8>> {
    let most = Limits::default().total;
    let mut zip = Vec::new();
    std::io::stdin()
        .take(most.saturating_add(1))
        .read_to_end(&mut zip)
        .map_err(|e| Failure::at("the standard input", e))?;
    if zip.len() as u64 > most {
        return Err(Failure::at(
            "the standard input",
            format!("it holds more than {most} bytes"),
        ));
    }
    Ok(zip)
}

/// Tries the plugins of a folder, and answers the table of what is known.
fn suite(chosen: Suite) -> Result<String> {
    let task = suite::Task {
        plugins: chosen.plugins,
        out: chosen.out,
        kampus: chosen.kampus,
        size: chosen.size,
        limit: Duration::from_secs(chosen.limit),
        commands: suite::Commands::default(),
    };
    let tried = suite::suite(&task, &mut |line| {
        let _ = writeln!(std::io::stderr(), "{line}");
    })?;
    Ok(suite::summary(&tried))
}

/// Finishes a plugin, and says how each function ended.
fn finish(chosen: Finish) -> Result<String> {
    let task = work::Task {
        plugin: chosen.plugin,
        work: chosen.work,
        assistant: chosen.assistant,
        checks: chosen.checks,
        only: chosen.only,
        attempts: chosen.attempts,
        limit: Duration::from_secs(chosen.limit),
    };
    let done = work::finish(&task, &mut |line| {
        let _ = writeln!(std::io::stderr(), "{line}");
    })?;
    let (mut finished, mut gone, mut waiting) = (0, 0, Vec::new());
    for (name, outcome) in &done.0 {
        match outcome {
            Outcome::Waiting { why } => {
                let why = why.lines().next().unwrap_or_default();
                waiting.push(format!("- {name}: {why}\n"));
            }
            Outcome::Gone => gone += 1,
            Outcome::Already | Outcome::Now { .. } => finished += 1,
        }
    }
    let taken = if gone == 0 {
        String::new()
    } else {
        format!("{gone} are not there any more: nothing of them was left to do.\n")
    };
    Ok(format!(
        "{finished} of {} functions are finished.\n{taken}{}",
        done.0.len(),
        waiting.concat()
    ))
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
    let waiting = match done.work.iter().count() {
        0 => String::new(),
        1 => format!(
            "One function waits for somebody, with its package in {}.\n",
            work(out)
        ),
        many => format!(
            "{many} functions wait for somebody, with their packages in {}.\n",
            work(out)
        ),
    };
    format!(
        "{} is {} now, in {}. {next}\n{} % is done; between {} and {} hours of a person are left: {} things to do and {} to \
         check, in {}.\n{waiting}",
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

/// The folder of the packages of a conversion, as it is said.
fn work(out: &Path) -> String {
    out.join(work::WORK).display().to_string()
}

/// Runs the converter.
fn main() -> ExitCode {
    match run(Arguments::parse()) {
        Ok(answer) => {
            let written = std::io::stdout()
                .write_all(&answer.output)
                .and_then(|()| std::io::stderr().write_all(answer.beside.as_bytes()));
            if written.is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(failure) => {
            let _ = writeln!(std::io::stderr(), "{failure}");
            ExitCode::FAILURE
        }
    }
}
