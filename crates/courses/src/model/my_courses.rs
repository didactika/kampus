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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The courses of a person as they list them: those they take part in, by where each one is in time, with the marks the
//! person puts on them. The marks are of the person alone: nobody else sees them, and they change nothing in the course.

use kampus_common::{Cursor, Error, FieldError, PageRequest, Result};
use serde::{Deserialize, Serialize};

use crate::CatalogueItem;

/// The longest text searched, in characters.
const MAX_SEARCH: usize = 500;

/// Where a course is in time: one archived or past its end is past, one that has not started is future.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// It goes on now, or has no dates.
    InProgress,
    /// It has not started.
    Future,
    /// It ended or was archived.
    Past,
}

impl Stage {
    /// The stage a query tells.
    pub(crate) fn read(code: &str) -> Self {
        match code {
            "future" => Self::Future,
            "past" => Self::Past,
            _ => Self::InProgress,
        }
    }
}

/// Which of their courses a person lists; one they put away is only among those put away.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MyCoursesView {
    /// Every one not put away.
    #[default]
    All,
    /// Those that go on now.
    InProgress,
    /// Those that have not started.
    Future,
    /// Those that ended.
    Past,
    /// Those they starred.
    Starred,
    /// Those they put away.
    PutAway,
}

impl MyCoursesView {
    /// The view as the query compares it.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::InProgress => "in_progress",
            Self::Future => "future",
            Self::Past => "past",
            Self::Starred => "starred",
            Self::PutAway => "put_away",
        }
    }
}

/// The order of the courses of a person.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MyCoursesSort {
    /// By name.
    #[default]
    Name,
    /// The ones that start last first, those without a start at the end.
    Newest,
}

/// What a person asks of their courses.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
pub struct MyCoursesQuery {
    /// The text searched: every word, ignoring case and accents, in the names, codes and summary of a course.
    #[serde(default)]
    pub q: Option<String>,
    /// Which courses.
    #[serde(default)]
    pub view: MyCoursesView,
    /// Their order.
    #[serde(default)]
    pub sort: MyCoursesSort,
    /// The language of the reader, which names are ordered in.
    #[serde(default)]
    pub locale: Option<String>,
    /// How many courses the page holds.
    #[serde(default)]
    pub limit: Option<u32>,
    /// The cursor of the page before.
    #[serde(default)]
    pub after: Option<String>,
}

impl MyCoursesQuery {
    /// The page asked for.
    ///
    /// # Errors
    ///
    /// `validation` (`common.page_invalid`) for a limit or a cursor that is none, and
    /// (`courses.my_courses_query_invalid`) for a text too long.
    pub fn page(&self) -> Result<PageRequest> {
        if self.q.as_ref().is_some_and(|q| q.chars().count() > MAX_SEARCH) {
            return Err(Error::validation(
                "courses.my_courses_query_invalid",
                vec![FieldError::new("q", "length")],
            ));
        }
        PageRequest::new(self.limit, self.after.as_deref())
    }
}

/// The marks a person puts on a course they take part in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CourseMark {
    /// Whether it is one of their favourites.
    pub starred: bool,
    /// Whether they put it away, out of every list of their courses but the one of those put away.
    pub put_away: bool,
}

/// A course of a person.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct MyCourse {
    /// The course, as its card in the catalogue tells it, without the fields a catalogue chooses.
    pub course: CatalogueItem,
    /// Where it is in time.
    pub stage: Stage,
    /// The marks of the person.
    pub mark: CourseMark,
}

/// How many courses each view holds, of those the search finds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct MyCoursesCounts {
    /// Every one not put away.
    pub all: i64,
    /// Those that go on now.
    pub in_progress: i64,
    /// Those that have not started.
    pub future: i64,
    /// Those that ended.
    pub past: i64,
    /// Those starred.
    pub starred: i64,
    /// Those put away.
    pub put_away: i64,
}

/// A page of the courses of a person.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct MyCourses {
    /// The courses of the page, in order.
    pub items: Vec<MyCourse>,
    /// The cursor of the next page, absent on the last page.
    pub next: Option<Cursor>,
    /// How many each view holds.
    pub counts: MyCoursesCounts,
}
