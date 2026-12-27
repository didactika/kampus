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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What reports tells of itself: the reports somebody may read in a place and the files they asked for.

mod schedule;

use kampus_common::Timestamp;
use kampus_module::{ReportChoices, ReportColumn, ReportFilter, ReportPlace};
use serde::Serialize;
use uuid::Uuid;

pub use schedule::{Every, Reader, Schedule, ScheduleId};

kampus_common::define_id! {
    /// Identifies a report taken to a file.
    pub struct ExportId;
}

/// A report somebody may read in a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "OfferedReport")]
pub struct Report {
    /// Its code, `<module>.<report>`.
    pub code: &'static str,
    /// The key of its name in the texts of its module, with which those of its other texts begin.
    pub text: String,
    /// Its icon.
    pub icon: &'static str,
    /// Where it is read.
    pub place: ReportPlace,
    /// What it may be narrowed by.
    pub filters: Vec<ReportFilter>,
    /// Its columns.
    pub columns: Vec<ReportColumn>,
    /// Whether whoever reads it may write to the people of its rows.
    pub writes_to: bool,
}

/// The reports somebody may read in a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "OfferedReports")]
pub struct Offered {
    /// The reports, in the order of the modules.
    pub reports: Vec<Report>,
    /// Whether they may take them to a file.
    pub exports: bool,
    /// Whether they may write to the people of those that tell of people one writes to.
    pub writes: bool,
}

/// Where a file that was asked for stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "ReportExportState")]
pub enum ExportState {
    /// It is being written.
    Pending,
    /// It may be read.
    Completed,
    /// It could not be written.
    Failed,
}

impl ExportState {
    /// The state as stored.
    #[must_use]
    pub fn from_stored(text: &str) -> Self {
        match text {
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            _ => Self::Pending,
        }
    }
}

/// A report somebody took to a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "ReportExport")]
pub struct Export {
    /// The file that was asked for.
    pub id: ExportId,
    /// The report.
    pub report: String,
    /// What it was narrowed by.
    pub choices: ReportChoices,
    /// Whether it is of a report that is sent to the person.
    pub sent: bool,
    /// Where it stands.
    pub state: ExportState,
    /// How many rows it has.
    pub rows: Option<i32>,
    /// The file, once it is written.
    pub file: Option<Uuid>,
    /// Why it could not be written.
    pub error: Option<String>,
    /// When it was asked for.
    pub created_at: Timestamp,
    /// When it was written.
    pub completed_at: Option<Timestamp>,
    /// Until when it stays.
    pub expires_at: Option<Timestamp>,
}
