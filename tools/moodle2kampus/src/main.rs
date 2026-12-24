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
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use moodle2kampus::analysis::{self, Parsed};
use moodle2kampus::equivalence::Table;
use moodle2kampus::failure::{Failure, Result};
use moodle2kampus::source::{Limits, Source};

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
    }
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
