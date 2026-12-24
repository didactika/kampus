//! The whole conversion of a plugin: read, translated, written and reported, in memory first and then in a folder.

use std::path::{Path, PathBuf};

use crate::analysis::{self, Analysis, Parsed};
use crate::equivalence::Table;
use crate::failure::{Failure, Result};
use crate::model::Model;
use crate::report::{self, Report};
use crate::source::{Limits, Source};
use crate::translate;
use crate::write::{self, Files, Written};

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
}

/// Converts a plugin from its folder or its zip.
///
/// # Errors
///
/// When it cannot be read, or is not a plugin.
pub fn convert(plugin: &Path, options: &Options) -> Result<Conversion> {
    let equivalences = Table::load()?;
    let parsed = Parsed::new(Source::read(plugin, Limits::default())?);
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
    Ok(Conversion {
        analysis,
        model,
        written,
        report,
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

    /// Writes the plugin, what goes beside it and the report in a folder, and answers the folder of the plugin.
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
        Ok(plugin)
    }
}
