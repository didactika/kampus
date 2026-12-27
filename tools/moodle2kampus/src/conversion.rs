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

//! The whole conversion of a plugin: read, translated, written and reported, in memory first and then in a folder.

use std::io::{Cursor, Write as _};
use std::path::{Path, PathBuf};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::analysis::{self, Analysis, Parsed};
use crate::equivalence::Table;
use crate::failure::{Failure, Result};
use crate::model::Model;
use crate::report::{self, Report};
use crate::source::{Limits, Source};
use crate::translate;
use crate::work;
use crate::write::{self, Files, Form, Written};

/// The folder of the converted plugin, inside the one of the conversion.
pub const PLUGIN: &str = "plugin";

/// The folder of the report, inside the one of the conversion.
pub const REPORT: &str = "report";

/// What whoever converts a plugin chooses.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// How it is translated.
    pub translate: translate::Options,
    /// How it is written.
    pub write: write::Options,
}

/// A plugin that was converted.
#[derive(Debug, Clone)]
pub struct Conversion {
    /// What the plugin was.
    pub analysis: Analysis,
    /// What it is.
    pub model: Model,
    /// Its files.
    pub written: Written,
    /// What was converted and what is left.
    pub report: Report,
    /// The packages of work: one for each function of a native plugin that waits for somebody.
    pub work: Files,
}

/// Converts a plugin from its folder or its zip.
///
/// # Errors
///
/// When it cannot be read, or is not a plugin.
pub fn convert(plugin: &Path, options: &Options) -> Result<Conversion> {
    converted(Source::read(plugin, Limits::default())?, options)
}

/// Converts a plugin from a zip in memory, which failures call by the name.
///
/// # Errors
///
/// When it is not a zip, breaks a limit or is not a plugin.
pub fn convert_zip(name: &str, zip: &[u8], options: &Options) -> Result<Conversion> {
    converted(Source::from_zip(name, zip, Limits::default())?, options)
}

/// Converts a plugin that was read.
fn converted(source: Source, options: &Options) -> Result<Conversion> {
    let equivalences = Table::load()?;
    let parsed = Parsed::new(source);
    let analysis = analysis::analyse(&parsed, &equivalences)?;
    let model = translate::translate(&parsed, &analysis, &equivalences, &options.translate)?;
    let written = write::write(&model, &options.write)?;
    let report = report::report(
        &analysis,
        &model,
        &written,
        options.write.form,
        &options.write.date,
    );
    let work = match options.write.form {
        Form::Native => work::packages(&parsed, &analysis, &model, &written, &options.write.kampus)?,
        Form::Installable => Files::default(),
    };
    Ok(Conversion {
        analysis,
        model,
        written,
        report,
        work,
    })
}

impl Conversion {
    /// The report in its three forms.
    ///
    /// # Errors
    ///
    /// When it cannot be written as JSON.
    pub fn reports(&self) -> Result<Files> {
        let mut files = Files::default();
        let json = serde_json::to_string_pretty(&self.report).map_err(|e| Failure::at("the report", e))?;
        files.add("report.json", json + "\n");
        files.add("report.md", report::markdown(&self.report));
        files.add("report.html", report::html(&self.report));
        Ok(files)
    }

    /// Writes the plugin, what goes beside it, the report and the packages of work in a folder, and answers the folder of the plugin.
    ///
    /// # Errors
    ///
    /// When there is a plugin already, which somebody may have worked on, or a file cannot be written.
    pub fn save(&self, out: &Path) -> Result<PathBuf> {
        let plugin = out.join(PLUGIN);
        if std::fs::read_dir(&plugin).is_ok_and(|mut files| files.next().is_some()) {
            return Err(Failure::at(
                plugin.display(),
                "there is a converted plugin already, and somebody may have worked on it: choose another folder",
            ));
        }
        self.written.plugin.save(&plugin)?;
        self.written.beside.save(out)?;
        self.reports()?.save(&out.join(REPORT))?;
        self.work.save(&out.join(work::WORK))?;
        Ok(plugin)
    }

    /// The same files as [`Self::save`] writes, in a zip; the same conversion always gives the same bytes.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn zip(&self) -> Result<Vec<u8>> {
        let failed = |e: zip::result::ZipError| Failure::at("the zip of the conversion", e);
        let reports = self.reports()?;
        let parts = [
            (format!("{PLUGIN}/"), &self.written.plugin),
            (String::new(), &self.written.beside),
            (format!("{REPORT}/"), &reports),
            (format!("{}/", work::WORK), &self.work),
        ];
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (folder, files) in parts {
            for (path, text) in files.iter() {
                writer
                    .start_file(format!("{folder}{path}"), SimpleFileOptions::default())
                    .map_err(failed)?;
                writer
                    .write_all(text.as_bytes())
                    .map_err(|e| Failure::at(path, e))?;
            }
        }
        Ok(writer.finish().map_err(failed)?.into_inner())
    }
}
