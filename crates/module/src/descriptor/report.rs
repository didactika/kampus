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
// @package   kampus-module
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a module offers to whoever reads reports: a list of what happened, or of where people stand, with what it may
//! be narrowed by and its columns. The reports module lists them, checks who reads them, puts them in a file and sends
//! them by mail, and the client draws them all with one page, so a module only answers its rows a page at a time.
//!
//! The texts of a report are those of its module: with the code `example.lent`, `example.report.lent` is its name,
//! `example.report.lent.about` what it tells, `example.report.lent.<column>` the title of a column and
//! `example.report.lent.<column>.<value>` a value of a column that takes some, and `example.report.lent.show.<value>` one
//! of the choices of which rows are shown.

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use kampus_common::{Cursor, Day, PageRequest, Result, Timestamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ServiceContext;

/// Where a report is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportPlace {
    /// In the administration, about a whole campus.
    Campus,
    /// In a course, about it.
    Course,
}

/// What a report may be narrowed by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReportFilter {
    /// Words of a name.
    Search,
    /// The days between two, both included.
    Period,
    /// A number of days that must have gone by.
    Days {
        /// The fewest.
        min: u16,
        /// The most.
        max: u16,
        /// How many when nobody says.
        default: u16,
    },
    /// The people of a group of the course.
    Group,
    /// An activity of the course.
    Activity {
        /// Whether there is nothing to read without one.
        required: bool,
    },
    /// Only some of the rows, by where what they tell of stands; all of them until somebody chooses.
    Show {
        /// What may be chosen.
        values: &'static [&'static str],
    },
}

/// What the cells of a column hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportHolds {
    /// A person, by their name.
    Person,
    /// An activity of a course, by its title.
    Activity,
    /// A course, by its title.
    Course,
    /// Some words.
    Text,
    /// One of the values the texts of the column name.
    Value,
    /// A whole number.
    Number,
    /// How many of how many.
    Share,
    /// The size of files.
    Bytes,
    /// A day.
    Day,
    /// A month, by its first day.
    Month,
    /// An instant.
    Instant,
}

/// A column of a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ReportColumn {
    /// Its key, unique in the report.
    pub key: &'static str,
    /// What its cells hold.
    pub holds: ReportHolds,
}

impl ReportColumn {
    /// A column.
    #[must_use]
    pub const fn new(key: &'static str, holds: ReportHolds) -> Self {
        Self { key, holds }
    }
}

/// What somebody narrowed a report by. What a report does not declare never reaches it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ReportChoices {
    /// Words of a name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// The first day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Day>,
    /// The last day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Day>,
    /// How many days must have gone by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<u16>,
    /// A group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<Uuid>,
    /// An activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<Uuid>,
    /// Which rows are shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
}

/// A question to a report, once whoever asks was found to hold its permission in the place.
#[derive(Debug, Clone, Copy)]
pub struct ReportAsk<'r> {
    /// The scope of the campus.
    pub campus: Uuid,
    /// The scope it is read in: that of the campus or that of the course.
    pub scope: Uuid,
    /// The course, when it is read in one.
    pub course: Option<Uuid>,
    /// Who reads it.
    pub reader: Uuid,
    /// The view the reader sees the place through, when they see it as another role.
    pub viewing: Option<Uuid>,
    /// The people it may tell of, when they are only some: in a course, those of the groups the reader may look at and of
    /// the one asked for. A report of people never tells of another.
    pub people: Option<&'r [Uuid]>,
    /// What it is narrowed by, checked against what it declares and with the number of days always there.
    pub choices: &'r ReportChoices,
    /// The time zone of the campus, in which its days begin.
    pub time_zone: &'r str,
    /// Which page.
    pub page: &'r PageRequest,
    /// The services of the process.
    pub services: &'r ServiceContext,
}

/// What a cell tells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReportCell {
    /// Nothing.
    Empty,
    /// A person.
    Person {
        /// Their account.
        account: Uuid,
        /// The name they show.
        name: String,
    },
    /// An activity.
    Activity {
        /// The course module.
        module: Uuid,
        /// Its title.
        title: String,
    },
    /// A course.
    Course {
        /// The course.
        course: Uuid,
        /// Its title.
        title: String,
    },
    /// Some words.
    Text {
        /// The words.
        text: String,
    },
    /// One of the values of the column.
    Value {
        /// Its key.
        value: String,
    },
    /// A whole number.
    Number {
        /// The number.
        number: i64,
    },
    /// How many of how many.
    Share {
        /// How many.
        done: i64,
        /// Of how many.
        of: i64,
    },
    /// The size of files.
    Bytes {
        /// How many bytes.
        bytes: i64,
    },
    /// A day, or a month by its first one.
    Day {
        /// The day.
        day: Day,
    },
    /// An instant.
    Instant {
        /// The instant.
        at: Timestamp,
    },
    /// Nothing is known, and nothing was kept before an instant: it may have happened earlier.
    NoneSince {
        /// The instant.
        since: Timestamp,
    },
}

impl ReportCell {
    /// A person, by the name found for them; without one, by none.
    #[must_use]
    pub fn person(account: Uuid, name: Option<&String>) -> Self {
        Self::Person {
            account,
            name: name.cloned().unwrap_or_default(),
        }
    }

    /// One of the values of its column.
    #[must_use]
    pub fn value(value: &str) -> Self {
        Self::Value {
            value: value.to_owned(),
        }
    }

    /// An instant, or nothing.
    #[must_use]
    pub fn instant(at: Option<Timestamp>) -> Self {
        at.map_or(Self::Empty, |at| Self::Instant { at })
    }
}

/// A page of a report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ReportPage {
    /// The rows, each with a cell for each column in their order.
    pub rows: Vec<Vec<ReportCell>>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many rows there are in all, when counting them is not costly.
    pub total: Option<i64>,
}

/// What reading a report returns.
pub type ReportFuture<'r> = Pin<Box<dyn Future<Output = Result<ReportPage>> + Send + 'r>>;

/// A report a module offers.
#[derive(Clone, Copy)]
pub struct ReportDeclaration {
    /// `<module>.<report>`, unique in the build.
    pub code: &'static str,
    /// What it tells, for whoever develops.
    pub summary: &'static str,
    /// Its icon: a name of the set of the client.
    pub icon: &'static str,
    /// Where it is read.
    pub place: ReportPlace,
    /// The permission to read it, in the campus or in the course.
    pub permission: &'static str,
    /// What it may be narrowed by, in the order it is offered; each kind once.
    pub filters: &'static [ReportFilter],
    /// Its columns, in their order.
    pub columns: &'static [ReportColumn],
    /// Whether each row is of a person one may want to write to, who is in its first cell of that kind.
    pub writes_to: bool,
    /// How a page of it is read: always in the same order, and in a number of queries that does not grow with it.
    pub read: for<'r> fn(ReportAsk<'r>) -> ReportFuture<'r>,
}

impl ReportDeclaration {
    /// The module it is of, which is where its code begins.
    #[must_use]
    pub fn module(&self) -> &'static str {
        self.code.split_once('.').map_or(self.code, |(module, _)| module)
    }

    /// The key of its name, with which those of its other texts begin.
    #[must_use]
    pub fn text(&self) -> String {
        let (module, name) = self.code.split_once('.').unwrap_or((self.code, ""));
        format!("{module}.report.{name}")
    }
}

impl fmt::Debug for ReportDeclaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReportDeclaration")
            .field("code", &self.code)
            .field("place", &self.place)
            .field("permission", &self.permission)
            .finish_non_exhaustive()
    }
}
