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
// @package   kampus-records
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Writing grades: idempotent upserts on a record and a person, each change kept as an entry, and overrides, locks,
//! hiding and exclusion by those who may. A change of a grade queues its person for the totals after it holds the rows
//! it changes, and the recalculation leaves the queue the same way, so neither ever waits for the other in a circle.

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::Course;
use rust_decimal::Decimal;
use sqlx::PgConnection;

use super::{GRADE_COLUMNS, Lock, fits_grade, grade, principal, problem};
use crate::permissions::{GRADE, HIDE, LOCK, OVERRIDE};
use crate::{
    Grade, GradeChange, GradeType, GradeWrite, Record, RecordId, RecordKind, Records, Source, events, sql,
};

/// The most grades one call sets.
const BATCH_LIMIT: usize = 500;

/// The most characters of a text grade or of feedback.
const TEXT_LIMIT: usize = 2000;

/// What counts of a raw grade: multiplied, offset and kept inside the range of the record.
pub(super) fn counted(record: &Record, raw: Decimal) -> Decimal {
    (raw * record.multiplier + record.offset)
        .clamp(record.min, record.max)
        .round_dp(5)
}

/// What a grader says about a grade, cleaned up; none when it is empty.
fn feedback_of(feedback: Option<&str>, problems: &mut Vec<kampus_common::FieldError>) -> Option<String> {
    let feedback = feedback.map(str::trim).filter(|f| !f.is_empty());
    if feedback.is_some_and(|f| f.chars().count() > TEXT_LIMIT) {
        problems.push(problem("feedback", "length"));
    }
    feedback.map(str::to_owned)
}

/// Whether a write takes the grade away: it gives neither a number nor a text.
fn takes_away(write: &GradeWrite) -> bool {
    write.raw.is_none() && write.text.as_deref().is_none_or(|t| t.trim().is_empty())
}

/// The grade of a person who has none.
fn ungraded(record: RecordId, account: PrincipalId) -> Grade {
    Grade {
        record,
        account,
        raw: None,
        final_value: None,
        text: None,
        overridden: false,
        excluded: false,
        hidden_until: None,
        locked_at: None,
        version: 0,
    }
}

/// A grade the record accepts: a number inside its range, a text, or nothing to take the grade away, and the feedback
/// cleaned up.
fn checked(record: &Record, write: &GradeWrite) -> Result<(Option<Decimal>, Option<String>, Option<String>)> {
    let mut problems = Vec::new();
    let mut raw = None;
    let mut text = None;
    match record.grade_type {
        _ if takes_away(write) => {}
        GradeType::Value => match write.raw {
            Some(value) if fits_grade(value) && value >= record.min && value <= record.max => {
                raw = Some(value.round_dp(5));
            }
            _ => problems.push(problem("raw", "range")),
        },
        GradeType::Scale => match write.raw {
            Some(value) if value.fract().is_zero() && value >= record.min && value <= record.max => {
                raw = Some(value);
            }
            _ => problems.push(problem("raw", "item")),
        },
        GradeType::Text => match write.text.as_deref().map(str::trim) {
            Some(t) if !t.is_empty() && t.chars().count() <= TEXT_LIMIT => text = Some(t.to_owned()),
            _ => problems.push(problem("text", "length")),
        },
    }
    let feedback = feedback_of(write.feedback.as_deref(), &mut problems);
    if problems.is_empty() {
        Ok((raw, text, feedback))
    } else {
        Err(Error::validation("records.grade_invalid", problems))
    }
}

impl Records {
    /// The grade of a person on a record, locked for the change.
    async fn grade_in(
        &self,
        conn: &mut PgConnection,
        record: RecordId,
        account: PrincipalId,
        lock: bool,
    ) -> Result<Option<Grade>> {
        let row = sqlx::query(sql(format!(
            "select {GRADE_COLUMNS} from {} where record_id = $1 and account_id = $2 {}",
            self.table("grade"),
            if lock { "for update" } else { "" }
        )))
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.as_ref().map(grade))
    }

    /// Keeps a change of a grade, whose row the caller holds: the entries of a grade are numbered in the order of its
    /// changes, whatever the clock says.
    async fn add_entry_in(
        &self,
        conn: &mut PgConnection,
        record: RecordId,
        account: PrincipalId,
        content: (Option<Decimal>, Option<&str>, Option<&str>),
        source: Source,
        actor: Option<uuid::Uuid>,
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {} (id, record_id, account_id, raw, \"text\", feedback, source, actor)
             values ($1, $2, $3, $4, $5, $6, $7, $8)",
            self.table("entry")
        )))
        .bind(crate::EntryId::generate().as_uuid())
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .bind(content.0)
        .bind(content.1)
        .bind(content.2)
        .bind(source.code())
        .bind(actor)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    }

    /// Fails unless grades may be written on a record: it is not derived, nor locked.
    async fn require_writable_in(&self, conn: &mut PgConnection, stored: &Record) -> Result<()> {
        if matches!(stored.kind, RecordKind::CategoryTotal | RecordKind::CourseTotal)
            || self.has_formula_in(conn, stored.id).await?
        {
            return Err(Error::validation(
                "records.record_derived",
                vec![problem("record", "derived")],
            ));
        }
        if stored.locked_at.is_some() {
            return Err(Error::conflict("records.locked"));
        }
        Ok(())
    }

    /// Whether a grader says something about the grade of a person that they did not say last.
    async fn says_more_in(
        &self,
        conn: &mut PgConnection,
        record: RecordId,
        account: PrincipalId,
        feedback: Option<&str>,
    ) -> Result<bool> {
        let Some(feedback) = feedback else {
            return Ok(false);
        };
        let last: Option<String> = sqlx::query_scalar(sql(format!(
            "select feedback from {} where record_id = $1 and account_id = $2 and feedback is not null
             order by \"position\" desc limit 1",
            self.table("entry")
        )))
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(last.as_deref() != Some(feedback))
    }

    /// Writes grades on a record that takes them, each an upsert on the record and the person that changes nothing when
    /// the same grade arrives again, and otherwise keeps an entry and publishes one event. New feedback on the same
    /// grade is a change of its own. A write without a grade takes away the one there is, never an override.
    async fn write_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        stored: &Record,
        writes: &[GradeWrite],
        source: Source,
        actor: Option<uuid::Uuid>,
    ) -> Result<Vec<GradeChange>> {
        self.require_writable_in(&mut *conn, stored).await?;
        let mut changes = Vec::with_capacity(writes.len());
        for write in writes {
            let (raw, text, feedback) = checked(stored, write)?;
            if takes_away(write)
                && feedback.is_none()
                && self
                    .grade_in(conn, stored.id, write.account, true)
                    .await?
                    .is_none()
            {
                changes.push(GradeChange {
                    grade: ungraded(stored.id, write.account),
                    changed: false,
                });
                continue;
            }
            let counts = raw.map(|r| counted(stored, r));
            let row = sqlx::query(sql(format!(
                "insert into {t} (record_id, account_id, raw, \"final\", \"text\") values ($1, $2, $3, $4, $5)
                 on conflict (record_id, account_id) do update set raw = excluded.raw, \"text\" = excluded.\"text\",
                     \"final\" = case when {t}.overridden then {t}.\"final\" else excluded.\"final\" end,
                     version = {t}.version + 1, updated_at = now()
                 where {t}.locked_at is null
                     and ({t}.raw is distinct from excluded.raw or {t}.\"text\" is distinct from excluded.\"text\")
                 returning {GRADE_COLUMNS}",
                t = self.table("grade")
            )))
            .bind(stored.id.as_uuid())
            .bind(write.account.as_uuid())
            .bind(raw)
            .bind(counts)
            .bind(text.as_deref())
            .fetch_optional(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            let written = if let Some(row) = row {
                grade(&row)
            } else {
                let current = self
                    .grade_in(conn, stored.id, write.account, true)
                    .await?
                    .ok_or_else(|| Error::internal("records.grade_missing"))?;
                let said = self
                    .says_more_in(conn, stored.id, write.account, feedback.as_deref())
                    .await?;
                let differs = current.raw != raw || current.text != text;
                if current.locked_at.is_some() && (differs || said) {
                    return Err(Error::conflict("records.locked"));
                }
                if !said {
                    changes.push(GradeChange {
                        grade: current,
                        changed: false,
                    });
                    continue;
                }
                current
            };
            self.add_entry_in(
                conn,
                stored.id,
                write.account,
                (raw, text.as_deref(), feedback.as_deref()),
                source,
                actor,
            )
            .await?;
            changes.push(GradeChange {
                grade: written,
                changed: true,
            });
        }
        let people: Vec<PrincipalId> = changes
            .iter()
            .filter(|c| c.changed)
            .map(|c| c.grade.account)
            .collect();
        let about: Vec<(RecordId, PrincipalId)> = people.iter().map(|p| (stored.id, *p)).collect();
        self.publish_grades_in(conn, events::GRADE_CHANGED, course, &about, actor)
            .await?;
        self.queue_in(conn, course.id, &people).await?;
        Ok(changes)
    }

    /// Sets the grades of people on a record, all or none; needs `records.grade` in the course. The same
    /// grade sent twice changes nothing, and one without a number nor a text takes away the grade given.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation` (`records.grade_invalid`, `records.record_derived`,
    /// `records.batch_too_large`), `conflict` (`records.locked`).
    pub async fn set_grades(
        &self,
        actor: &Actor,
        record: RecordId,
        writes: Vec<GradeWrite>,
        source: Source,
    ) -> Result<Vec<GradeChange>> {
        if writes.len() > BATCH_LIMIT {
            return Err(Error::validation(
                "records.batch_too_large",
                vec![problem("grades", "max")],
            ));
        }
        let people: Vec<PrincipalId> = writes.iter().map(|write| write.account).collect();
        let (mut tx, stored, course) = self.grading(actor, record, GRADE, &people).await?;
        let source = if source == Source::Import {
            Source::Import
        } else {
            Source::Teacher
        };
        let changes = self
            .write_in(&mut tx, &course, &stored, &writes, source, principal(actor))
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(changes)
    }

    /// Starts a change of the grades of some people on a record by someone who holds a permission in its course and, in
    /// separate groups, shares one with each of them. The record stays as it is until the change ends, while others may
    /// still grade on it.
    async fn grading(
        &self,
        actor: &Actor,
        record: RecordId,
        permission: &str,
        people: &[PrincipalId],
    ) -> Result<(kampus_db::Transaction, Record, Course)> {
        let of = self
            .courses
            .course(self.stored_record(record).await?.course)
            .await?;
        let kept_to = self.activities.kept_to(actor, of.id, of.scope).await?;
        let mut tx = self.db.begin().await?;
        let stored = self.record_in(&mut tx, record, Lock::Keep).await?;
        let course = self.courses.course_in(&mut tx, stored.course).await?;
        self.access
            .require_in(&mut tx, actor, permission, course.scope)
            .await?;
        kampus_activities::require_among(kept_to.as_ref(), people)?;
        Ok((tx, stored, course))
    }

    /// Sets the grade an activity gives to a person. It is meant for the module that provides the
    /// activity, which has already checked the submission; the same grade sent twice changes nothing.
    ///
    /// # Errors
    ///
    /// `not_found`, `validation`, `conflict` (`records.locked`).
    pub async fn submit_activity_grade(&self, record: RecordId, write: GradeWrite) -> Result<GradeChange> {
        let mut tx = self.db.begin().await?;
        let stored = self.record_in(&mut tx, record, Lock::Keep).await?;
        let course = self.courses.course_in(&mut tx, stored.course).await?;
        let mut changes = self
            .write_in(&mut tx, &course, &stored, &[write], Source::Activity, None)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        changes
            .pop()
            .ok_or_else(|| Error::internal("records.grade_missing"))
    }

    /// The grades a course module gives several people on one of the grades its type declares, in the transaction that
    /// keeps what they are for. It is meant for the module that provides the activity.
    ///
    /// # Errors
    ///
    /// `not_found` (`records.record_not_found`) for a course module that is not graded, and the errors of writing a
    /// grade.
    pub async fn submit_activity_grades_in(
        &self,
        conn: &mut PgConnection,
        module: kampus_activities::ModuleId,
        item_number: i32,
        writes: &[GradeWrite],
    ) -> Result<Vec<GradeChange>> {
        let record = self
            .item_in(&mut *conn, module, item_number)
            .await?
            .ok_or_else(|| Error::not_found("records.record_not_found"))?;
        let stored = self.record_in(&mut *conn, record.id, Lock::Keep).await?;
        let course = self.courses.course_in(&mut *conn, stored.course).await?;
        self.write_in(conn, &course, &stored, writes, Source::Activity, None)
            .await
    }

    /// Overrides the grade of a person with a value that wins over later activity grades until it is
    /// removed; needs `records.override` in the course.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation` (`records.grade_invalid`), `conflict`
    /// (`records.locked`).
    pub async fn override_grade(
        &self,
        actor: &Actor,
        record: RecordId,
        account: PrincipalId,
        value: Decimal,
        feedback: Option<&str>,
    ) -> Result<GradeChange> {
        let (mut tx, stored, course) = self.grading(actor, record, OVERRIDE, &[account]).await?;
        let counted_value = value.round_dp(5);
        let mut problems = Vec::new();
        let fits = fits_grade(value) && counted_value >= stored.min && counted_value <= stored.max;
        match stored.grade_type {
            GradeType::Value if !fits => problems.push(problem("value", "range")),
            GradeType::Scale if !fits || !value.fract().is_zero() => problems.push(problem("value", "item")),
            GradeType::Text => problems.push(problem("value", "text")),
            GradeType::Value | GradeType::Scale => {}
        }
        let feedback = feedback_of(feedback, &mut problems);
        if !problems.is_empty() {
            return Err(Error::validation("records.grade_invalid", problems));
        }
        if stored.locked_at.is_some() {
            return Err(Error::conflict("records.locked"));
        }
        let current = self.grade_in(&mut tx, record, account, true).await?;
        if let Some(current) = &current {
            if current.locked_at.is_some() {
                return Err(Error::conflict("records.locked"));
            }
            let said = self
                .says_more_in(&mut tx, record, account, feedback.as_deref())
                .await?;
            if current.overridden && current.final_value == Some(counted_value) && !said {
                return Ok(GradeChange {
                    grade: current.clone(),
                    changed: false,
                });
            }
        }
        let row = sqlx::query(sql(format!(
            "insert into {t} (record_id, account_id, \"final\", overridden) values ($1, $2, $3, true)
             on conflict (record_id, account_id) do update set \"final\" = excluded.\"final\", overridden = true,
                 version = {t}.version + 1, updated_at = now()
             returning {GRADE_COLUMNS}",
            t = self.table("grade")
        )))
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .bind(counted_value)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.add_entry_in(
            &mut tx,
            record,
            account,
            (Some(counted_value), None, feedback.as_deref()),
            Source::Teacher,
            principal(actor),
        )
        .await?;
        self.publish_in(
            &mut tx,
            events::OVERRIDDEN,
            &course,
            record,
            Some(account),
            principal(actor),
        )
        .await?;
        self.queue_in(&mut tx, course.id, &[account]).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(GradeChange {
            grade: grade(&row),
            changed: true,
        })
    }

    /// Removes the override of a grade, which goes back to what its raw grade counts; needs
    /// `records.override` in the course.
    ///
    /// # Errors
    ///
    /// `not_found` (`records.grade_not_found`), `permission_denied`, `conflict` (`records.locked`).
    pub async fn clear_override(
        &self,
        actor: &Actor,
        record: RecordId,
        account: PrincipalId,
    ) -> Result<GradeChange> {
        let (mut tx, stored, course) = self.grading(actor, record, OVERRIDE, &[account]).await?;
        let current = self
            .grade_in(&mut tx, record, account, true)
            .await?
            .ok_or_else(|| Error::not_found("records.grade_not_found"))?;
        if !current.overridden {
            return Ok(GradeChange {
                grade: current,
                changed: false,
            });
        }
        if stored.locked_at.is_some() || current.locked_at.is_some() {
            return Err(Error::conflict("records.locked"));
        }
        // The raw grade of a total or of a formula is what the recalculation computed, already within its range.
        let derived = stored.total_of.is_some() || self.has_formula_in(&mut tx, record).await?;
        let counts = if derived {
            current.raw
        } else {
            current.raw.map(|r| counted(&stored, r))
        };
        let row = sqlx::query(sql(format!(
            "update {} set \"final\" = $3, overridden = false, version = version + 1, updated_at = now()
             where record_id = $1 and account_id = $2 returning {GRADE_COLUMNS}",
            self.table("grade")
        )))
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .bind(counts)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.add_entry_in(
            &mut tx,
            record,
            account,
            (current.raw, current.text.as_deref(), None),
            Source::Teacher,
            principal(actor),
        )
        .await?;
        self.publish_in(
            &mut tx,
            events::OVERRIDDEN,
            &course,
            record,
            Some(account),
            principal(actor),
        )
        .await?;
        self.queue_in(&mut tx, course.id, &[account]).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(GradeChange {
            grade: grade(&row),
            changed: true,
        })
    }

    /// Locks or unlocks the grade of a person; while it is locked it does not change; needs `records.lock`
    /// in the course.
    ///
    /// # Errors
    ///
    /// `not_found` (`records.grade_not_found`), `permission_denied`.
    pub async fn set_grade_locked(
        &self,
        actor: &Actor,
        record: RecordId,
        account: PrincipalId,
        locked: bool,
    ) -> Result<Grade> {
        let (mut tx, _, course) = self.grading(actor, record, LOCK, &[account]).await?;
        let current = self
            .grade_in(&mut tx, record, account, true)
            .await?
            .ok_or_else(|| Error::not_found("records.grade_not_found"))?;
        if current.locked_at.is_some() == locked {
            return Ok(current);
        }
        let row = sqlx::query(sql(format!(
            "update {} set locked_at = case when $3 then now() else null end, version = version + 1
             where record_id = $1 and account_id = $2 returning {GRADE_COLUMNS}",
            self.table("grade")
        )))
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .bind(locked)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.publish_in(
            &mut tx,
            events::LOCKED,
            &course,
            record,
            Some(account),
            principal(actor),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(grade(&row))
    }

    /// Hides the grade of a person until a date, or shows it again; needs `records.hide` in the course.
    ///
    /// # Errors
    ///
    /// `not_found` (`records.grade_not_found`), `permission_denied`.
    pub async fn set_grade_hidden(
        &self,
        actor: &Actor,
        record: RecordId,
        account: PrincipalId,
        until: Option<Timestamp>,
    ) -> Result<Grade> {
        let stored = self.stored_record(record).await?;
        let course = self.courses.course(stored.course).await?;
        self.access.require(actor, HIDE, course.scope).await?;
        self.activities
            .require_kept_to(actor, (course.id, course.scope), &[account])
            .await?;
        let row = sqlx::query(sql(format!(
            "update {} set hidden_until = $3, version = version + 1
             where record_id = $1 and account_id = $2 returning {GRADE_COLUMNS}",
            self.table("grade")
        )))
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .bind(until.map(|t| t.as_offset_date_time()))
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("records.grade_not_found"))?;
        Ok(grade(&row))
    }

    /// Excludes the grade of a person from the totals, or counts it again; needs `records.override` in the
    /// course.
    ///
    /// # Errors
    ///
    /// `not_found` (`records.grade_not_found`), `permission_denied`, `conflict` (`records.locked`).
    pub async fn set_grade_excluded(
        &self,
        actor: &Actor,
        record: RecordId,
        account: PrincipalId,
        excluded: bool,
    ) -> Result<Grade> {
        let (mut tx, stored, course) = self.grading(actor, record, OVERRIDE, &[account]).await?;
        let current = self
            .grade_in(&mut tx, record, account, true)
            .await?
            .ok_or_else(|| Error::not_found("records.grade_not_found"))?;
        if current.excluded == excluded {
            return Ok(current);
        }
        if stored.locked_at.is_some() || current.locked_at.is_some() {
            return Err(Error::conflict("records.locked"));
        }
        let row = sqlx::query(sql(format!(
            "update {} set excluded = $3, version = version + 1, updated_at = now()
             where record_id = $1 and account_id = $2 returning {GRADE_COLUMNS}",
            self.table("grade")
        )))
        .bind(record.as_uuid())
        .bind(account.as_uuid())
        .bind(excluded)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.publish_in(
            &mut tx,
            events::GRADE_CHANGED,
            &course,
            record,
            Some(account),
            principal(actor),
        )
        .await?;
        self.queue_in(&mut tx, course.id, &[account]).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(grade(&row))
    }
}
