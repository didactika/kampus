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

//! Reports sent by email: how often, to whom and when the next one goes.

use kampus_access::PrincipalId;
use kampus_common::Timestamp;
use kampus_module::ReportChoices;
use serde::{Deserialize, Serialize};

kampus_common::define_id! {
    /// Identifies a report that is sent each week or each month.
    pub struct ScheduleId;
}

/// How often a report is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "ReportEvery")]
pub enum Every {
    /// Each Monday, with the week before.
    Week,
    /// The first of each month, with the month before.
    Month,
}

impl Every {
    /// As it is stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    /// From how it is stored.
    #[must_use]
    pub fn from_stored(text: &str) -> Self {
        if text == "month" { Self::Month } else { Self::Week }
    }
}

/// Somebody a report is sent to, or may be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "ReportReader")]
pub struct Reader {
    /// The person.
    pub account: PrincipalId,
    /// Their name, empty for whoever gave none.
    pub name: String,
}

/// A report that is sent each week or each month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "ReportSchedule")]
pub struct Schedule {
    /// The arrangement.
    pub id: ScheduleId,
    /// The report.
    pub report: String,
    /// What it is narrowed by.
    pub choices: ReportChoices,
    /// How often it is sent.
    pub every: Every,
    /// When it is sent next.
    pub next_at: Timestamp,
    /// Who receives it, by name.
    pub people: Vec<Reader>,
}
