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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The entities of progress: what a course module requires, the state of a person on it, and the
//! exceptions teachers set.

use kampus_access::PrincipalId;
use kampus_activities::ModuleId;
use kampus_common::{Cursor, Timestamp};
use kampus_courses::CourseId;
use serde::{Deserialize, Serialize};

/// What a course module can require of a person.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    /// They mark it done themselves.
    Manual,
    /// They view it.
    View,
    /// They submit something to it.
    Submit,
    /// They receive a grade.
    Grade,
    /// They reach the passing grade.
    Pass,
}

impl RuleKind {
    /// The code stored for it.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::View => "view",
            Self::Submit => "submit",
            Self::Grade => "grade",
            Self::Pass => "pass",
        }
    }

    /// The rule a stored code names.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        [Self::View, Self::Submit, Self::Grade, Self::Pass]
            .into_iter()
            .find(|k| k.code() == code)
            .unwrap_or(Self::Manual)
    }
}

/// The state of a person on a course module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// They have not done anything.
    NotStarted,
    /// They have done something.
    InProgress,
    /// They met every rule.
    Done,
    /// They met every rule and passed.
    DonePassed,
    /// They did not reach the passing grade.
    DoneFailed,
}

impl State {
    /// The code stored for it.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotStarted => "not_started",
            Self::InProgress => "in_progress",
            Self::Done => "done",
            Self::DonePassed => "done_passed",
            Self::DoneFailed => "done_failed",
        }
    }

    /// The state a stored code names.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        [Self::InProgress, Self::Done, Self::DonePassed, Self::DoneFailed]
            .into_iter()
            .find(|s| s.code() == code)
            .unwrap_or(Self::NotStarted)
    }

    /// The state shown when what decides how it ended is hidden from the viewer: done, without saying
    /// whether they passed.
    #[must_use]
    pub const fn without_outcome(self) -> Self {
        match self {
            Self::DonePassed | Self::DoneFailed => Self::Done,
            other => other,
        }
    }
}

/// Where a state came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The rules and what the person did.
    Automatic,
    /// A teacher decided it.
    Exception,
}

impl Source {
    /// The code stored for it.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Exception => "exception",
        }
    }

    /// The source a stored code names.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        if code == "exception" {
            Self::Exception
        } else {
            Self::Automatic
        }
    }
}

/// The state of a person on a course module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ActivityState {
    /// The course module.
    pub course_module: ModuleId,
    /// The person.
    pub account: PrincipalId,
    /// Their state.
    pub state: State,
    /// Where it came from.
    pub source: Source,
    /// Since when.
    pub at: Timestamp,
    /// The version of the row.
    pub version: i32,
}

/// A teacher's decision about the state of a person on a course module, which wins over the rules until it
/// is removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "ProgressException")]
pub struct Exception {
    /// The course module.
    pub course_module: ModuleId,
    /// The person.
    pub account: PrincipalId,
    /// The state it sets.
    pub state: State,
    /// Why.
    pub reason: String,
    /// Who decided it.
    pub author: Option<uuid::Uuid>,
    /// When.
    pub at: Timestamp,
}

/// One thing a course requires.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Criterion {
    /// A course module of the course done, or passed.
    Activity {
        /// The course module.
        module: ModuleId,
        /// `done` or `passed`.
        required: String,
    },
    /// A grade of the course at least a share of its range.
    Grade {
        /// The grade record.
        record: kampus_records::RecordId,
        /// The share, from 0 to 100.
        min_percent: rust_decimal::Decimal,
    },
    /// A moment reached.
    Date {
        /// From when it holds.
        on_or_after: Timestamp,
    },
    /// Taking part in the course for some days without a break.
    Duration {
        /// The days.
        enrolled_days: i32,
    },
    /// Approved by someone who holds a role in the course.
    RoleApproval {
        /// The role.
        role: kampus_access::RoleId,
    },
    /// Another course completed.
    Course {
        /// The other course.
        course: kampus_courses::CourseId,
    },
}

/// What a course requires and how.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CourseCriteria {
    /// `all` of the criteria, or `any` of them.
    #[serde(default = "every")]
    pub aggregation: String,
    /// Whether a completion stays when a criterion stops being met.
    #[serde(default, rename = "final")]
    pub is_final: bool,
    /// The criteria, in order.
    pub criteria: Vec<Criterion>,
}

/// The default aggregation.
fn every() -> String {
    "all".to_owned()
}

/// A criterion with whether a person meets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct CriterionState {
    /// The criterion.
    pub id: uuid::Uuid,
    /// What it requires.
    #[serde(flatten)]
    pub criterion: Criterion,
    /// Whether the person meets it now.
    pub met: bool,
    /// Whether it rests on a grade the reader does not see, so it reads as not met.
    pub hidden: bool,
}

/// Where a person stands in a course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct CourseProgress {
    /// The course.
    pub course: kampus_courses::CourseId,
    /// The person.
    pub account: PrincipalId,
    /// `in_progress` or `completed`; `not_tracked` for someone progress does not follow there.
    pub state: String,
    /// When they completed it.
    pub completed_at: Option<Timestamp>,
    /// Each criterion with whether they meet it.
    pub criteria: Vec<CriterionState>,
}

/// What a person may do with progress in a course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one thing a person may do, answered together for the client"
)]
pub struct Abilities {
    /// Follow the progress of everyone in it.
    pub view_all: bool,
    /// Decide the state of a person in its course modules.
    pub decide: bool,
    /// Set what completes its course modules and the course.
    pub manage: bool,
    /// Mark their own course modules done in the course, where a course module asks for it; a course module may
    /// still allow or refuse it on its own.
    pub mark: bool,
    /// The criteria of the course that ask for an approval the person may give, by the role they hold there.
    pub approves: Vec<uuid::Uuid>,
}

/// How far a person has gone through a course.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct CourseAdvance {
    /// The course.
    pub course: CourseId,
    /// How many of the course modules that count they have done.
    pub done: u32,
    /// How many course modules count: those they see that ask for something.
    pub total: u32,
    /// Whether they completed the course.
    pub completed: bool,
}

/// An activity somebody has left to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct UnfinishedActivity {
    /// Its course.
    pub course: CourseId,
    /// The course module.
    pub course_module: ModuleId,
    /// Its type.
    #[serde(rename = "type")]
    pub type_code: String,
    /// Its title.
    pub title: String,
    /// When it is due for them, when it has a date.
    pub due_at: Option<Timestamp>,
}

/// What somebody has left to do in some courses.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Unfinished {
    /// How many activities they are.
    pub total: u32,
    /// The first of them, those due first.
    pub activities: Vec<UnfinishedActivity>,
}

/// A course module a person marks done themselves, and whether they marked it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct OwnMark {
    /// The course module.
    pub course_module: ModuleId,
    /// Whether they marked it done.
    pub marked: bool,
}

/// What a course module of a course requires to be complete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ModuleRules {
    /// The course module.
    pub course_module: ModuleId,
    /// The kinds of rule it requires.
    pub kinds: Vec<RuleKind>,
    /// Whether rules of its type are required too.
    pub of_type: bool,
}

/// A person in the progress report of a course: where they stand in the course and in each course module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ProgressRow {
    /// Where they stand in the course.
    #[serde(flatten)]
    pub progress: CourseProgress,
    /// The name they show.
    pub name: String,
    /// Whether they take part in the course now; the progress of those who left stays.
    pub active: bool,
    /// Their states on the course modules where they started, in the order of the course.
    pub states: Vec<ActivityState>,
}

/// A page of the progress report of a course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ProgressReport {
    /// The people of the page, in the order of their names.
    pub rows: Vec<ProgressRow>,
    /// The cursor of the next page, absent on the last page.
    pub next: Option<Cursor>,
    /// How many people the search finds in all.
    pub total: i64,
}

/// Which people a progress report is about; everyone without any.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportFilter {
    /// The words their names have.
    pub search: Option<String>,
    /// Only those who take part now, or only those who no longer do.
    pub active: Option<bool>,
    /// Only those who completed the course, or only those who did not.
    pub completed: Option<bool>,
}
