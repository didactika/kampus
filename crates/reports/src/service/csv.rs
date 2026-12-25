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

//! A report as a file for a spreadsheet: its titles in the language of whoever asked, its instants in the time zone of
//! the campus, and a person with their account beside the name, which tells apart two with the same one.

use jiff::tz::TimeZone;
use kampus_common::Timestamp;
use kampus_common::text::csv;
use kampus_module::strings::Strings;
use kampus_module::{ReportCell, ReportColumn, ReportDeclaration, ReportHolds};

/// What tells a spreadsheet that the file is in UTF-8.
const MARK: &str = "\u{feff}";

/// How a report is written in a file.
pub(crate) struct Sheet<'s> {
    /// The report.
    declared: &'s ReportDeclaration,
    /// The key its texts begin with.
    text: String,
    /// The texts of the modules.
    strings: &'s Strings,
    /// The language.
    language: &'s str,
    /// The time zone.
    zone: TimeZone,
}

impl<'s> Sheet<'s> {
    /// The sheet of a report in a language and a time zone.
    pub(crate) fn new(
        declared: &'s ReportDeclaration,
        strings: &'s Strings,
        (language, zone): (&'s str, &str),
    ) -> Self {
        Self {
            text: declared.text(),
            declared,
            strings,
            language,
            zone: TimeZone::get(zone).unwrap_or(TimeZone::UTC),
        }
    }

    /// A text, or its key when no module brings it.
    fn say(&self, key: &str) -> String {
        self.strings
            .text(self.language, key)
            .map_or_else(|| key.to_owned(), str::to_owned)
    }

    /// The name of the file, without its ending.
    pub(crate) fn name(&self) -> String {
        self.say(&self.text)
    }

    /// The line of the titles.
    pub(crate) fn titles(&self) -> String {
        let mut titles = Vec::new();
        for column in self.declared.columns {
            if column.holds == ReportHolds::Person {
                titles.push(self.say("reports.file.account"));
            }
            let title = self.say(&format!("{}.{}", self.text, column.key));
            titles.push(if column.holds == ReportHolds::Bytes {
                self.say("reports.file.bytes").replace("{title}", &title)
            } else {
                title
            });
        }
        format!("{MARK}{}", csv::line(titles.iter().map(String::as_str)))
    }

    /// The line of a row.
    pub(crate) fn line(&self, row: &[ReportCell]) -> String {
        let mut fields = Vec::new();
        for (column, cell) in self.declared.columns.iter().zip(row) {
            if column.holds == ReportHolds::Person {
                fields.push(match cell {
                    ReportCell::Person { account, .. } => account.to_string(),
                    _ => String::new(),
                });
            }
            fields.push(self.cell(column, cell));
        }
        csv::line(fields.iter().map(String::as_str))
    }

    /// An instant in the time zone of the campus.
    fn at(&self, at: Timestamp) -> String {
        jiff::Timestamp::from_second(at.as_offset_date_time().unix_timestamp())
            .map(|at| {
                at.to_zoned_datetime(self.zone.clone())
                    .strftime("%Y-%m-%d %H:%M")
                    .to_string()
            })
            .unwrap_or_default()
    }

    /// What a cell says.
    fn cell(&self, column: &ReportColumn, cell: &ReportCell) -> String {
        match cell {
            ReportCell::Empty => String::new(),
            ReportCell::Person { name, .. } => name.clone(),
            ReportCell::Activity { title, .. } | ReportCell::Course { title, .. } => title.clone(),
            ReportCell::Text { text } => text.clone(),
            ReportCell::Value { value } => self.say(&format!("{}.{}.{value}", self.text, column.key)),
            ReportCell::Number { number } => number.to_string(),
            ReportCell::Share { done, of } => self
                .say("reports.file.share")
                .replace("{done}", &done.to_string())
                .replace("{of}", &of.to_string()),
            ReportCell::Bytes { bytes } => bytes.to_string(),
            ReportCell::Day { day } => {
                let day = day.to_string();
                if column.holds == ReportHolds::Month {
                    day.chars().take(7).collect()
                } else {
                    day
                }
            }
            ReportCell::Instant { at } => self.at(*at),
            ReportCell::NoneSince { since } => self
                .say("reports.file.none_since")
                .replace("{since}", &self.at(*since)),
        }
    }
}
