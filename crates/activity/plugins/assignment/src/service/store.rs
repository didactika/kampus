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

//! The rows of the work people hand in: read and written on the connection of whoever changes them.

use std::collections::HashMap;

use kampus_access::PrincipalId;
use kampus_activities::{ModuleId, Values};
use kampus_common::{Result, Timestamp};
use rust_decimal::Decimal;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::rules::{Stand, late};
use super::sql;
use crate::module::NAME;
use crate::{Assignments, HandedInFile, Happened, Person, State, What, Work};

/// A piece of work as it is kept, with when it was graded.
#[derive(Debug, Clone)]
pub(super) struct Kept {
    /// Its identifier.
    pub(super) id: Uuid,
    /// Where it stands.
    pub(super) state: State,
    /// Its text.
    pub(super) text: Option<String>,
    /// How many words the text has.
    pub(super) words: i32,
    /// When its author declared that it is their own.
    pub(super) declared_at: Option<Timestamp>,
    /// When it was handed in.
    pub(super) handed_in_at: Option<Timestamp>,
    /// When it was given back.
    pub(super) returned_at: Option<Timestamp>,
    /// When it last changed.
    pub(super) changed_at: Timestamp,
    /// Its version.
    pub(super) version: i32,
    /// When it was graded.
    pub(super) graded_at: Option<Timestamp>,
}

/// The columns of a piece of work, `s`, with its grade, `g`.
const KEPT: &str =
    "s.id, s.state, s.text, s.words, s.declared_at, s.handed_in_at, s.returned_at, s.changed_at,
    s.version, g.graded_at";

/// An instant of a row.
pub(super) fn instant(row: &PgRow, column: &str) -> Option<Timestamp> {
    row.get::<Option<time::OffsetDateTime>, _>(column)
        .map(Timestamp::from_offset_date_time)
}

/// A number of a row, without the zeros it ends in.
pub(super) fn number(row: &PgRow, column: &str) -> Option<Decimal> {
    row.get::<Option<Decimal>, _>(column).map(|n| n.normalize())
}

/// The state of a row; one it does not know is a draft, which nobody else reads.
pub(super) fn state(row: &PgRow) -> State {
    State::read(row.get("state")).unwrap_or(State::Draft)
}

impl Kept {
    /// From its row.
    fn read(row: &PgRow) -> Self {
        Self {
            id: row.get("id"),
            state: state(row),
            text: row.get("text"),
            words: row.get("words"),
            declared_at: instant(row, "declared_at"),
            handed_in_at: instant(row, "handed_in_at"),
            returned_at: instant(row, "returned_at"),
            changed_at: Timestamp::from_offset_date_time(row.get("changed_at")),
            version: row.get("version"),
            graded_at: instant(row, "graded_at"),
        }
    }

    /// Whether it was graded since it was handed in.
    pub(super) fn graded(&self) -> bool {
        self.graded_at.is_some_and(|at| Some(at) >= self.handed_in_at)
    }

    /// Where it stands.
    pub(super) fn stand(&self) -> Stand {
        Stand {
            state: Some(self.state),
            returned_at: self.returned_at,
            graded: self.graded(),
        }
    }

    /// Whether it waits for a grade.
    pub(super) fn to_grade(&self) -> bool {
        self.state == State::Submitted && !self.graded()
    }

    /// The work as it is told, with its files, what was said when it was given back and the dates of its author.
    pub(super) fn told(self, files: Vec<HandedInFile>, note: Option<String>, values: &Values) -> Work {
        Work {
            late: self.state == State::Submitted && late(values, self.handed_in_at),
            state: self.state,
            text: self.text,
            words: i64::from(self.words),
            files,
            declared: self.declared_at.is_some(),
            handed_in_at: self.handed_in_at,
            changed_at: self.changed_at,
            returned_note: note.filter(|_| self.state == State::Returned),
        }
    }
}

/// Where the work of somebody stands, for the lists.
#[derive(Debug, Clone, Copy)]
pub(super) struct Placed {
    /// Its author.
    pub(super) account: Uuid,
    /// Where it stands.
    pub(super) state: State,
    /// Whether it waits for a grade.
    pub(super) to_grade: bool,
    /// Whether it was graded.
    pub(super) graded: bool,
    /// When it was handed in.
    pub(super) handed_in_at: Option<Timestamp>,
}

/// What is written down of something that happened.
#[derive(Debug, Clone, Default)]
pub(super) struct Noted {
    /// The grade there was.
    pub(super) before: Option<Decimal>,
    /// The grade there is since.
    pub(super) after: Option<Decimal>,
    /// What was said.
    pub(super) note: Option<String>,
}

impl Assignments {
    /// Waits for the other changes of the work of somebody to end.
    pub(super) async fn wait_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        account: PrincipalId,
    ) -> Result<()> {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("{NAME}.{id}.{account}"))
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// The work of somebody.
    pub(super) async fn kept_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        account: PrincipalId,
    ) -> Result<Option<Kept>> {
        let row = sqlx::query(sql(format!(
            "select {KEPT} from {} s left join {} g on g.submission_id = s.id
             where s.course_module_id = $1 and s.account_id = $2 order by s.attempt desc limit 1",
            self.table("submission"),
            self.table("grade")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.as_ref().map(Kept::read))
    }

    /// Where the work of everybody in an assignment stands.
    pub(super) async fn placed(&self, id: ModuleId) -> Result<Vec<Placed>> {
        let rows = sqlx::query(sql(format!(
            "select s.account_id, s.state, s.handed_in_at, g.id is not null as graded,
                    s.state = 'submitted' and (g.id is null or g.graded_at < s.handed_in_at) as to_grade
             from {} s left join {} g on g.submission_id = s.id
             where s.course_module_id = $1 and s.account_id is not null",
            self.table("submission"),
            self.table("grade")
        )))
        .bind(id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|row| Placed {
                account: row.get("account_id"),
                state: state(row),
                to_grade: row.get("to_grade"),
                graded: row.get("graded"),
                handed_in_at: instant(row, "handed_in_at"),
            })
            .collect())
    }

    /// Writes down something that happened to a piece of work, after everything there is, also when the clock went back.
    pub(super) async fn note_in(
        &self,
        conn: &mut PgConnection,
        submission: Uuid,
        (what, by): (What, PrincipalId),
        noted: Noted,
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {t} (id, submission_id, what, by_id, happened_at, grade_before, grade_after, note)
             select $1, $2, $3, $4, greatest(clock_timestamp(), max(h.happened_at) + interval '1 microsecond'), $5, $6, $7
             from {t} h where h.submission_id = $2",
            t = self.table("history")
        )))
        .bind(Uuid::now_v7())
        .bind(submission)
        .bind(what.as_str())
        .bind(by.as_uuid())
        .bind(noted.before)
        .bind(noted.after)
        .bind(noted.note)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// What was said the last time a piece of work was given back.
    pub(super) async fn last_note_in(
        &self,
        conn: &mut PgConnection,
        submission: Uuid,
    ) -> Result<Option<String>> {
        let note: Option<Option<String>> = sqlx::query_scalar(sql(format!(
            "select note from {} where submission_id = $1 and what = 'returned'
             order by happened_at desc, id desc limit 1",
            self.table("history")
        )))
        .bind(submission)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(note.flatten())
    }

    /// Everything that happened to a piece of work, the last first, each with who did it, whose name is still to be read.
    pub(super) async fn history_in(
        &self,
        conn: &mut PgConnection,
        submission: Uuid,
    ) -> Result<Vec<(Happened, Option<PrincipalId>)>> {
        let rows = sqlx::query(sql(format!(
            "select what, by_id, happened_at, grade_before, grade_after, note from {}
             where submission_id = $1 order by happened_at desc, id desc",
            self.table("history")
        )))
        .bind(submission)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let happened = Happened {
                    what: What::read(row.get("what"))?,
                    by: None,
                    at: Timestamp::from_offset_date_time(row.get("happened_at")),
                    grade_before: number(row, "grade_before"),
                    grade_after: number(row, "grade_after"),
                    note: row.get("note"),
                };
                let by: Option<Uuid> = row.get("by_id");
                Some((happened, by.map(PrincipalId::from_uuid)))
            })
            .collect())
    }
}

/// Somebody among the names that were read.
pub(super) fn known(names: &HashMap<PrincipalId, String>, account: Option<PrincipalId>) -> Option<Person> {
    let account = account?;
    names.get(&account).map(|name| Person {
        account,
        name: name.clone(),
    })
}
