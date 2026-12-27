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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! An assignment, the work people hand in, what is said of it and what happened to it.

use kampus_access::PrincipalId;
use kampus_common::{Cursor, Timestamp};
use kampus_files::FileId;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Gives an enumeration its names in the database, which are those of the interface.
macro_rules! stored {
    ($name:ident: $($variant:ident = $text:literal),+) => {
        impl $name {
            /// The stored name.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            /// The one of a stored name.
            #[must_use]
            pub fn read(text: &str) -> Option<Self> {
                match text {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

/// Where a piece of work stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Its author keeps it and did not hand it in.
    Draft,
    /// It was handed in.
    Submitted,
    /// It was given back to go on with it.
    Returned,
}

stored!(State: Draft = "draft", Submitted = "submitted", Returned = "returned");

/// What happened to a piece of work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum What {
    /// Its author handed it in, for the first time or again.
    HandedIn,
    /// Its author took it back.
    TakenBack,
    /// Whoever teaches gave it back to go on with it.
    Returned,
    /// It was graded, or its grade changed.
    Graded,
    /// Its grade was taken away.
    GradeRemoved,
}

stored!(What: HandedIn = "handed_in", TakenBack = "taken_back", Returned = "returned", Graded = "graded",
    GradeRemoved = "grade_removed");

/// Why a person cannot change their work now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Closed {
    /// It has not opened yet.
    NotOpen,
    /// The last moment to hand in passed.
    Ended,
    /// It was handed in, and is no longer a draft.
    HandedIn,
    /// It was graded.
    Graded,
}

/// What an assignment asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Rules {
    /// Whether a text is handed in.
    pub text: bool,
    /// How many words at most; none without a limit.
    pub max_words: Option<i64>,
    /// How many files at most; 0 when none is handed in.
    pub max_files: i64,
    /// The size of the largest file, in bytes.
    pub max_file_size: i64,
    /// The ends of the names of the files it takes, such as `pdf`; any when it is empty.
    pub file_kinds: Vec<String>,
    /// Whether what is saved waits until its author hands it in.
    pub drafts: bool,
    /// Whether people declare that the work is their own.
    pub asks_declaration: bool,
    /// What they accept; the text of the client when neither the assignment nor the campus has one.
    pub declaration: Option<String>,
    /// The highest grade; none when it is not graded with a number.
    pub max_grade: Option<Decimal>,
    /// The grade that passes.
    pub pass_grade: Option<Decimal>,
}

/// A file of a piece of work or of what is said of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct HandedInFile {
    /// The file.
    pub id: FileId,
    /// Its name.
    pub name: String,
    /// Its media type.
    pub media_type: String,
    /// Its size, in bytes.
    pub size: i64,
}

/// What a person handed in, or keeps to hand it in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Work {
    /// Where it stands.
    pub state: State,
    /// Its text.
    pub text: Option<String>,
    /// How many words the text has.
    pub words: i64,
    /// Its files, in the order their author gave them.
    pub files: Vec<HandedInFile>,
    /// Whether its author declared that it is their own.
    pub declared: bool,
    /// When it was handed in, the last time.
    pub handed_in_at: Option<Timestamp>,
    /// Whether it was handed in past the due date.
    pub late: bool,
    /// When it last changed.
    pub changed_at: Timestamp,
    /// What was said when it was given back.
    pub returned_note: Option<String>,
}

/// The grade a person was given, as they may read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Given {
    /// The grade, as it counts.
    pub value: Option<Decimal>,
    /// What was said with it.
    pub feedback: Option<String>,
    /// The files given back with it.
    pub files: Vec<HandedInFile>,
    /// When it was given.
    pub graded_at: Timestamp,
}

/// The work of whoever reads an assignment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Mine {
    /// What they have; none before they keep anything.
    pub work: Option<Work>,
    /// The version to change it from, 0 before there is one.
    pub version: i32,
    /// Why they cannot change it now; none when they can.
    pub closed: Option<Closed>,
    /// Whether they may take back what they handed in.
    pub may_take_back: bool,
    /// Their grade, once they may read it.
    pub grade: Option<Given>,
}

/// How the people of an assignment stand, for whoever looks at their work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Counts {
    /// How many are expected to hand in.
    pub expected: i64,
    /// How many of them did.
    pub handed_in: i64,
    /// How many pieces of work wait to be graded.
    pub to_grade: i64,
}

/// The dates of one person, instead of those of the assignment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct OwnDates {
    /// When theirs is due; that of the assignment without it.
    pub due_at: Option<Timestamp>,
    /// Their last moment to hand in; that of the assignment without it.
    pub cutoff_at: Option<Timestamp>,
    /// Whether that moment passed, so they hand in nothing else.
    pub closed: bool,
    /// Why, for whoever may change it.
    pub reason: Option<String>,
}

/// An assignment as a person finds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Assignment {
    /// What it asks for.
    pub rules: Rules,
    /// Their work, for whoever hands in.
    pub mine: Option<Mine>,
    /// How everybody stands, for whoever looks at the work of others.
    pub counts: Option<Counts>,
    /// Whether they grade.
    pub grades: bool,
    /// Whether they may give somebody other dates.
    pub moves_dates: bool,
}

/// Which people are asked for, by where their work stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// Handed in, whether it was graded or not.
    HandedIn,
    /// Handed in past the due date of its author.
    Late,
    /// Handed in and waiting for a grade.
    ToGrade,
    /// Graded.
    Graded,
    /// Given back, and not handed in again.
    Returned,
    /// Expected and not handed in.
    Missing,
}

/// The order of the people of an assignment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// By their names.
    #[default]
    Name,
    /// By when they handed in, the first first, and then those who did not.
    HandedIn,
}

/// A person of an assignment, with where their work stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Worker {
    /// What their work is asked for by.
    pub key: Uuid,
    /// The person.
    pub account: PrincipalId,
    /// The name they show.
    pub name: String,
    /// Whether they take part in the course now.
    pub active: bool,
    /// Where their work stands; none before they keep anything.
    pub state: Option<State>,
    /// When they handed it in, the last time.
    pub handed_in_at: Option<Timestamp>,
    /// Whether that was past their due date.
    pub late: bool,
    /// When theirs is due.
    pub due_at: Option<Timestamp>,
    /// Their last moment to hand in.
    pub cutoff_at: Option<Timestamp>,
    /// The dates that are only theirs.
    pub own_dates: Option<OwnDates>,
    /// The version of what sets them, to change them; 0 without any.
    pub dates_version: i32,
    /// How many files it has; 0 for a draft, whose content is only its author's.
    pub files: i64,
    /// How many words its text has; 0 for a draft.
    pub words: i64,
    /// Whether it waits for a grade.
    pub to_grade: bool,
    /// Its grade, as it was given.
    pub grade: Option<Decimal>,
    /// When it was graded.
    pub graded_at: Option<Timestamp>,
    /// The version of the work, to grade it from the list; 0 when there is nothing to read.
    pub work_version: i32,
    /// The version of the grade, to change it from the list; 0 before there is one.
    pub grade_version: i32,
}

/// Why the grade of a person was not kept, while those of others were.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Refused {
    /// The work or its grade changed since they were read.
    Changed,
    /// It is their own.
    OwnWork,
    /// They are nobody whose work is theirs to grade.
    Unknown,
    /// It is not between 0 and the highest grade.
    OutOfRange,
    /// The gradebook is closed for it.
    Locked,
}

/// What became of the grade of a person, of several given at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Outcome {
    /// What their work is asked for by.
    pub key: Uuid,
    /// The version of the grade now, to change it again; the one that was sent when it was not kept.
    pub version: i32,
    /// Why it was not kept; none when it was.
    pub refused: Option<Refused>,
}

/// What a line of a sheet of grades would change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Change {
    /// What the work is asked for by.
    pub key: Uuid,
    /// The name of its author.
    pub name: String,
    /// The version of the work.
    pub work_version: i32,
    /// The version of the grade; 0 before there is one.
    pub version: i32,
    /// The grade there is.
    pub before: Option<Decimal>,
    /// The one of the sheet.
    pub after: Decimal,
}

/// What is wrong with a line of a sheet of grades.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Wrong {
    /// It is of nobody whose work is theirs to grade.
    Unknown,
    /// It is of somebody another line has.
    Repeated,
    /// It is of whoever sends it.
    OwnWork,
    /// Its grade is no number.
    NoNumber,
    /// Its grade is not between 0 and the highest one.
    OutOfRange,
}

/// A line of a sheet of grades that changes nothing because something is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Problem {
    /// Which line of the file it is, from 1.
    pub line: usize,
    /// What is wrong.
    pub what: Wrong,
    /// The name of its person, or what the sheet has instead.
    pub name: String,
    /// The grade as it was written.
    pub written: String,
}

/// What a sheet of grades would change, before anything does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Preview {
    /// The grades it would change, in the order of the sheet.
    pub changes: Vec<Change>,
    /// How many lines have the grade there is, or none.
    pub same: i64,
    /// The lines something is wrong with.
    pub problems: Vec<Problem>,
}

/// A page of the people of an assignment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Workers {
    /// The people of the page, in the order of their names.
    pub items: Vec<Worker>,
    /// The cursor of the next page, when there is one.
    pub next: Option<Cursor>,
    /// How many people are found in all.
    pub total: i64,
    /// How everybody stands, whatever is asked for.
    pub counts: Counts,
}

/// Another piece of work of the same list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Neighbour {
    /// What it is asked for by.
    pub key: Uuid,
    /// The name of its author.
    pub name: String,
}

/// What comes before and after a piece of work in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Around {
    /// The one before.
    pub previous: Option<Neighbour>,
    /// The one after.
    pub next: Option<Neighbour>,
    /// Which one it is, from 1; none once it is no longer in the list, such as one graded among those that wait.
    pub place: Option<i64>,
    /// How many there are in the list.
    pub total: i64,
}

/// Somebody, by the name they show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Person {
    /// The person.
    pub account: PrincipalId,
    /// The name they show.
    pub name: String,
}

/// The grade of a piece of work, for whoever grades.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Mark {
    /// The grade as it was given.
    pub value: Option<Decimal>,
    /// What counts of it, when the gradebook has something else.
    pub counts: Option<Decimal>,
    /// What is said with it.
    pub feedback: Option<String>,
    /// The files given back with it.
    pub files: Vec<HandedInFile>,
    /// Who gave it; none when they are no longer known.
    pub by: Option<Person>,
    /// When it was given.
    pub graded_at: Timestamp,
    /// The version to change it from.
    pub version: i32,
}

/// Something that happened to a piece of work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Happened {
    /// What.
    pub what: What,
    /// Who did it; none when they are no longer known.
    pub by: Option<Person>,
    /// When.
    pub at: Timestamp,
    /// The grade there was, when it changed.
    pub grade_before: Option<Decimal>,
    /// The grade there is since.
    pub grade_after: Option<Decimal>,
    /// What was said when it was given back.
    pub note: Option<String>,
}

/// The work of a person, for whoever looks at it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Reviewing {
    /// What it is asked for by.
    pub key: Uuid,
    /// The person.
    pub person: Person,
    /// Whether they take part in the course now.
    pub active: bool,
    /// Where their work stands; none before they keep anything.
    pub state: Option<State>,
    /// Their work; none while it is a draft they may still change.
    pub work: Option<Work>,
    /// The version of the work told here, to say which one was looked at when it is graded or given back; 0 without one.
    pub version: i32,
    /// When it is due for them.
    pub due_at: Option<Timestamp>,
    /// The last moment they may hand in.
    pub cutoff_at: Option<Timestamp>,
    /// The dates that are only theirs.
    pub own_dates: Option<OwnDates>,
    /// The version of what sets them, to change them; 0 without any.
    pub dates_version: i32,
    /// Their grade.
    pub mark: Option<Mark>,
    /// Whether it waits for a grade.
    pub to_grade: bool,
    /// What happened to it, the last first.
    pub history: Vec<Happened>,
}
