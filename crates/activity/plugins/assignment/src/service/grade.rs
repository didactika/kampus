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

//! Grading: the grade of a piece of work with what is said of it, which reaches the gradebook in the same change, and
//! giving the work back to go on with it.

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened};
use kampus_common::text::{plain_of_rich, preview, sanitise_rich};
use kampus_common::{Clock, Error, FieldError, Result, SystemClock, Timestamp};
use kampus_files::FileId;
use kampus_module::ServiceContext;
use kampus_records::GradeWrite;
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::files::OF_GRADE;
use super::store::{Noted, number};
use super::{MAX_FEEDBACK, MAX_FEEDBACK_FILES, MAX_NOTE, author, changed, once_each, rules, sql};
use crate::module::NAME;
use crate::permissions::{GRADE, SUBMIT};
use crate::{Assignments, Mark, Reviewing, State, What};

/// How much of what is said goes to the gradebook, which keeps it without format.
const SAID_IN_RECORDS: usize = 1_900;

/// What somebody says of a piece of work.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grading {
    /// The version of the work that was looked at, as reading it gives it; 0 when nothing was there to read.
    pub work_version: i32,
    /// The grade; none to say something without one.
    #[serde(default)]
    pub value: Option<Decimal>,
    /// What is said with it.
    #[serde(default)]
    pub feedback: Option<String>,
    /// The files given back, in their order: those there were, and those just sent to `activity_assignment.feedback`.
    /// The ones left out are deleted.
    #[serde(default)]
    #[schemars(length(max = 20))]
    pub files: Vec<FileId>,
}

/// What is wrong with a grade.
fn invalid(field: &str, rule: &str, most: &impl ToString) -> Error {
    Error::validation(
        "activity_assignment.grade_invalid",
        vec![FieldError::new(field, rule)],
    )
    .with_param("max", most.to_string())
}

impl Grading {
    /// The grade as it is kept: inside the range of the assignment, what is said cleaned up, and without either nothing.
    fn checked(self, max: Option<Decimal>) -> Result<Self> {
        let value = self.value.map(|value| value.round_dp(2).normalize());
        let most = max.unwrap_or_default();
        if value.is_some_and(|value| max.is_none() || value < Decimal::ZERO || value > most) {
            return Err(invalid("value", "range", &most));
        }
        let feedback = self.feedback.as_deref().map(sanitise_rich);
        let feedback = feedback.filter(|said| !plain_of_rich(said).is_empty());
        if feedback
            .as_ref()
            .is_some_and(|said| said.chars().count() > MAX_FEEDBACK)
        {
            return Err(invalid("feedback", "max_length", &MAX_FEEDBACK));
        }
        once_each(&self.files)?;
        if self.files.len() > MAX_FEEDBACK_FILES {
            return Err(invalid("files", "max", &MAX_FEEDBACK_FILES));
        }
        Ok(Self {
            work_version: self.work_version,
            value,
            feedback,
            files: self.files,
        })
    }

    /// Whether it says nothing, which takes the grade away.
    const fn is_nothing(&self) -> bool {
        self.value.is_none() && self.feedback.is_none() && self.files.is_empty()
    }
}

/// A grade as it was, to change it.
struct Before {
    /// Its identifier.
    id: Uuid,
    /// The grade.
    value: Option<Decimal>,
    /// Its version.
    version: i32,
}

impl Assignments {
    /// The assignment and the person whose work the actor grades there, who is never themselves.
    async fn graded_by(
        &self,
        actor: &Actor,
        (id, key): (ModuleId, Uuid),
        services: &ServiceContext,
    ) -> Result<(Opened, PrincipalId, PrincipalId)> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access.require(actor, GRADE, opened.module.scope).await?;
        let by = author(actor)?;
        let account = PrincipalId::from_uuid(key);
        self.require_looks_at(actor, GRADE, &opened, account).await?;
        if account == by {
            return Err(Error::permission_denied("activity_assignment.own_work"));
        }
        Ok((opened, account, by))
    }

    /// Grades the work of somebody, also of who handed nothing in, or changes their grade; without a grade, words nor
    /// files it is taken away. `version` is the one it was changed from, 0 for the first. The gradebook has it in the same
    /// change. Needs `activity_assignment.grade`, and nobody grades their own work.
    ///
    /// # Errors
    ///
    /// Those of opening it; `permission_denied`, for their own work with its own code (`activity_assignment.own_work`);
    /// `not_found` (`activity_assignment.person_unknown`) for somebody whose work
    /// is not theirs to look at; `precondition_failed` (`activity_assignment.changed`) when the work is no longer the
    /// one they looked at, or somebody else graded it meanwhile; `validation` for a grade out of range or too much to say
    /// (`activity_assignment.grade_invalid`) and for a file given twice (`activity_assignment.file_repeated`);
    /// `conflict` (`records.locked`) when the gradebook is closed; and those of attaching a file.
    pub async fn grade(
        &self,
        actor: &Actor,
        (id, key): (ModuleId, Uuid),
        (grading, version): (Grading, i32),
        services: &ServiceContext,
    ) -> Result<Reviewing> {
        let (opened, account, by) = self.graded_by(actor, (id, key), services).await?;
        let max = rules::of(&opened.module.settings).max_grade;
        let grading = grading.checked(max)?;
        let values = self.activities.effective_values(id, account).await?;
        let mut tx = self.db.begin().await?;
        self.wait_in(&mut tx, id, account).await?;
        let kept = self.kept_in(&mut tx, id, account).await?;
        let seen = match &kept {
            Some(kept) => self
                .seen_in(&mut tx, (&opened, &values), kept)
                .await?
                .version(kept),
            None => 0,
        };
        if seen != grading.work_version {
            return Err(changed());
        }
        let submission = match kept {
            Some(kept) => kept.id,
            None => self.put_in(&mut tx, (id, account), None).await?,
        };
        let before = self.before_in(&mut tx, submission).await?;
        if before.as_ref().map_or(0, |before| before.version) != version {
            return Err(changed());
        }
        let was = before.as_ref().and_then(|before| before.value);
        let what = if grading.is_nothing() {
            if let Some(before) = &before {
                self.keep_files_in(&mut tx, (OF_GRADE, before.id), &[], by)
                    .await?;
                sqlx::query(sql(format!("delete from {} where id = $1", self.table("grade"))))
                    .bind(before.id)
                    .execute(&mut *tx)
                    .await
                    .map_err(kampus_db::classify)?;
            }
            What::GradeRemoved
        } else {
            let grade = before.as_ref().map_or_else(Uuid::now_v7, |before| before.id);
            sqlx::query(sql(format!(
                "insert into {t} (id, submission_id, value, feedback, graded_by, graded_at)
                 values ($1, $2, $3, $4, $5, greatest($6, (select s.handed_in_at from {s} s where s.id = $2)))
                 on conflict (submission_id) do update set value = excluded.value, feedback = excluded.feedback,
                     graded_by = excluded.graded_by, graded_at = excluded.graded_at, version = {t}.version + 1",
                t = self.table("grade"),
                s = self.table("submission")
            )))
            .bind(grade)
            .bind(submission)
            .bind(grading.value)
            .bind(grading.feedback.as_deref())
            .bind(by.as_uuid())
            .bind(SystemClock.now().as_offset_date_time())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            self.keep_files_in(&mut tx, (OF_GRADE, grade), &grading.files, by)
                .await?;
            What::Graded
        };
        if before.is_some() || what == What::Graded {
            let noted = Noted {
                before: was,
                after: grading.value,
                note: None,
            };
            self.note_in(&mut tx, submission, (what, by), noted).await?;
        }
        if max.is_some() {
            let said = grading.feedback.as_deref().map(plain_of_rich);
            let write = GradeWrite {
                account,
                raw: grading.value,
                text: None,
                feedback: said.map(|said| preview(&said, SAID_IN_RECORDS)),
            };
            self.records
                .submit_activity_grades_in(&mut tx, id, 0, &[write])
                .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        self.reviewed(actor, (&opened, account)).await
    }

    /// Gives work back to its author, who may go on with it and hand it in again, although the last moment to hand in
    /// passed. Its grade stays until it is graded again. `looked_at` is the version of the work they read. Needs
    /// `activity_assignment.grade`.
    ///
    /// # Errors
    ///
    /// As [`Assignments::grade`]; `conflict` (`activity_assignment.nothing_to_return`) for work that is not handed in, and
    /// `validation` (`activity_assignment.note_too_long`).
    pub async fn give_back(
        &self,
        actor: &Actor,
        (id, key): (ModuleId, Uuid),
        (note, looked_at): (Option<&str>, i32),
        services: &ServiceContext,
    ) -> Result<Reviewing> {
        let (opened, account, by) = self.graded_by(actor, (id, key), services).await?;
        let note = note.map(str::trim).filter(|note| !note.is_empty());
        if note.is_some_and(|note| note.chars().count() > MAX_NOTE) {
            return Err(Error::validation(
                "activity_assignment.note_too_long",
                vec![FieldError::new("note", "max_length")],
            )
            .with_param("max", MAX_NOTE.to_string()));
        }
        let mut tx = self.db.begin().await?;
        self.wait_in(&mut tx, id, account).await?;
        let kept = self
            .kept_in(&mut tx, id, account)
            .await?
            .filter(|kept| kept.state == State::Submitted)
            .ok_or_else(|| Error::conflict("activity_assignment.nothing_to_return"))?;
        if kept.version != looked_at {
            return Err(changed());
        }
        sqlx::query(sql(format!(
            "update {} set state = 'returned', returned_at = $2, version = version + 1 where id = $1",
            self.table("submission")
        )))
        .bind(kept.id)
        .bind(SystemClock.now().as_offset_date_time())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let noted = Noted {
            note: note.map(str::to_owned),
            ..Noted::default()
        };
        self.note_in(&mut tx, kept.id, (What::Returned, by), noted)
            .await?;
        self.progress.withdraw_submission_in(&mut tx, id, account).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.reviewed(actor, (&opened, account)).await
    }

    /// The grade of a piece of work before it changes.
    async fn before_in(&self, conn: &mut PgConnection, submission: Uuid) -> Result<Option<Before>> {
        let row = sqlx::query(sql(format!(
            "select id, value, version from {} where submission_id = $1",
            self.table("grade")
        )))
        .bind(submission)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map(|row| Before {
            id: row.get("id"),
            value: number(&row, "value"),
            version: row.get("version"),
        }))
    }

    /// The grade of a piece of work, for whoever grades, with what counts of it when the gradebook has something else and
    /// who gave it, whose name is still to be read.
    pub(super) async fn mark_in(
        &self,
        conn: &mut PgConnection,
        (submission, id, account): (Uuid, ModuleId, PrincipalId),
    ) -> Result<Option<(Mark, Option<PrincipalId>)>> {
        let row = sqlx::query(sql(format!(
            "select id, value, feedback, graded_by, graded_at, version from {} where submission_id = $1",
            self.table("grade")
        )))
        .bind(submission)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let value = number(&row, "value");
        let counts = self
            .records
            .activity_grade_in(&mut *conn, id, account)
            .await?
            .and_then(|grade| grade.value)
            .map(|counts| counts.normalize());
        let by: Option<Uuid> = row.get("graded_by");
        let mark = Mark {
            value,
            counts: counts.filter(|counts| Some(*counts) != value),
            feedback: row.get("feedback"),
            files: self.files_in(conn, OF_GRADE, row.get("id")).await?,
            by: None,
            graded_at: Timestamp::from_offset_date_time(row.get("graded_at")),
            version: row.get("version"),
        };
        Ok(Some((mark, by.map(PrincipalId::from_uuid))))
    }

    /// Whether somebody hands work in to an assignment.
    pub(super) async fn hands_in(&self, opened: &Opened, account: PrincipalId) -> Result<bool> {
        let there = self.courses.takes_part(opened.course, account).await?;
        Ok(there
            && self
                .access
                .holding_among(&[account], SUBMIT, opened.module.scope)
                .await?
                .contains(&account))
    }
}
