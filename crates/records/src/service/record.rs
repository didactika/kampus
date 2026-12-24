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

//! Grade records: the manual ones a teacher defines, the ones an activity declares for each grade it gives,
//! their settings with the permission each setting needs, and their lock.

use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::support::sort_key;
use kampus_courses::{Course, Place};
use rust_decimal::Decimal;
use sqlx::PgConnection;

use super::{Lock, RECORD_COLUMNS, changed, fits_grade, fits_weight, principal, problem, record};
use crate::permissions::{HIDE, LOCK, MANAGE};
use crate::{CategoryId, GradeType, Record, RecordFields, RecordId, RecordKind, Records, events, sql};

/// The most characters of a title.
const TITLE_LIMIT: usize = 200;

/// The fields of a record, checked: the title cleaned up and the numbers in their ranges.
fn checked(fields: &RecordFields) -> Result<String> {
    let mut problems = Vec::new();
    let title = fields.title.trim();
    if title.is_empty() || title.chars().count() > TITLE_LIMIT {
        problems.push(problem("title", "length"));
    }
    if !fits_grade(fields.min) {
        problems.push(problem("min", "range"));
    }
    if !fits_grade(fields.max) {
        problems.push(problem("max", "range"));
    }
    if fields.max <= fields.min {
        problems.push(problem("max", "after_min"));
    }
    if fields
        .pass_grade
        .is_some_and(|p| p < fields.min || p > fields.max)
    {
        problems.push(problem("pass_grade", "between_min_and_max"));
    }
    if fields.weight < Decimal::ZERO || !fits_weight(fields.weight) {
        problems.push(problem("weight", "range"));
    }
    if fields.multiplier <= Decimal::ZERO || !fits_weight(fields.multiplier) {
        problems.push(problem("multiplier", "range"));
    }
    if !fits_grade(fields.offset) {
        problems.push(problem("offset", "range"));
    }
    if problems.is_empty() {
        Ok(title.to_owned())
    } else {
        Err(Error::validation("records.record_invalid", problems))
    }
}

impl Records {
    /// The place a new record takes in a category.
    async fn next_key_in(&self, conn: &mut PgConnection, category: CategoryId) -> Result<String> {
        let siblings = self.record_siblings_in(conn, category).await?;
        sort_key::place(&siblings, Place::Last)
    }

    /// Adds a manual grade record to a category, or to the root of the course; needs `records.manage` in
    /// the course, and `records.hide` to hide it.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation` (`records.record_invalid`).
    pub async fn define_record(
        &self,
        actor: &Actor,
        course: kampus_courses::CourseId,
        category: Option<CategoryId>,
        fields: RecordFields,
    ) -> Result<Record> {
        let course = self.courses.course(course).await?;
        self.access.require(actor, MANAGE, course.scope).await?;
        if fields.hidden_until.is_some() {
            self.access.require(actor, HIDE, course.scope).await?;
        }
        let mut tx = self.db.begin().await?;
        let fields = self.prepared_in(&mut tx, &course, fields).await?;
        let title = checked(&fields)?;
        let root = self.ensure_root_in(&mut tx, &course).await?;
        let category = category.unwrap_or(root.id);
        let holder = self.category_in(&mut tx, category, true).await?;
        if holder.course != course.id {
            return Err(Error::not_found("records.category_not_found"));
        }
        let key = self.next_key_in(&mut tx, category).await?;
        let row = sqlx::query(sql(format!(
            "insert into {} (id, course_id, kind, title, category_id, grade_type, \"min\", \"max\", pass_grade,
             weight, extra_credit, multiplier, offset_value, hidden_until, sort_key, scale_id)
             values ($1, $2, 'manual', $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
             returning {RECORD_COLUMNS}",
            self.table("record")
        )))
        .bind(RecordId::generate().as_uuid())
        .bind(course.id.as_uuid())
        .bind(&title)
        .bind(category.as_uuid())
        .bind(fields.grade_type.code())
        .bind(fields.min)
        .bind(fields.max)
        .bind(fields.pass_grade)
        .bind(fields.weight)
        .bind(fields.extra_credit)
        .bind(fields.multiplier)
        .bind(fields.offset)
        .bind(fields.hidden_until.map(|t| t.as_offset_date_time()))
        .bind(key)
        .bind(fields.scale.map(|s| s.as_uuid()))
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let created = record(&row);
        self.publish_in(
            &mut tx,
            events::RECORD_CREATED,
            &course,
            created.id,
            None,
            principal(actor),
        )
        .await?;
        self.queue_course_in(&mut tx, course.id).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(created)
    }

    /// The grade record of one of the grades a course module gives, created the first time and kept after:
    /// declaring it again updates its title and range, and leaves what a teacher set on it. It is meant
    /// for the module that provides the activity, which has already checked who may configure it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course module, `validation` (`records.record_invalid`).
    pub async fn declare_activity_record(
        &self,
        module: ModuleId,
        item_number: i32,
        fields: RecordFields,
    ) -> Result<Record> {
        let mut tx = self.db.begin().await?;
        let declared = self
            .declare_activity_record_in(&mut tx, module, item_number, fields)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(declared)
    }

    /// As [`Records::declare_activity_record`], in the transaction of the change of the course module.
    ///
    /// # Errors
    ///
    /// As [`Records::declare_activity_record`].
    pub async fn declare_activity_record_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
        item_number: i32,
        fields: RecordFields,
    ) -> Result<Record> {
        if fields.grade_type == GradeType::Scale {
            return Err(Error::validation(
                "records.record_invalid",
                vec![problem("grade_type", "unsupported")],
            ));
        }
        let title = checked(&fields)?;
        let course = self.activities.course_of_module_in(&mut *conn, module).await?;
        let course = self.courses.course_in(&mut *conn, course).await?;
        let root = self.locked_root_in(&mut *conn, &course).await?;
        let existing = sqlx::query(sql(format!(
            "select {RECORD_COLUMNS} from {} where course_module_id = $1 and item_number = $2 for no key update",
            self.table("record")
        )))
        .bind(module.as_uuid())
        .bind(item_number)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let declared = if let Some(row) = &existing {
            let before = record(row);
            if (&before.title, before.min, before.max, before.pass_grade)
                == (&title, fields.min, fields.max, fields.pass_grade)
            {
                return Ok(before);
            }
            let row = sqlx::query(sql(format!(
                "update {} set title = $2, \"min\" = $3, \"max\" = $4, pass_grade = $5, version = version + 1
                 where id = $1 returning {RECORD_COLUMNS}",
                self.table("record")
            )))
            .bind(before.id.as_uuid())
            .bind(&title)
            .bind(fields.min)
            .bind(fields.max)
            .bind(fields.pass_grade)
            .fetch_one(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            let updated = record(&row);
            self.recount_in(&mut *conn, &course, &updated, None).await?;
            updated
        } else {
            let key = self.next_key_in(&mut *conn, root.id).await?;
            let row = sqlx::query(sql(format!(
                "insert into {} (id, course_id, kind, title, course_module_id, item_number, category_id, grade_type,
                 \"min\", \"max\", pass_grade, weight, extra_credit, multiplier, offset_value, sort_key)
                 values ($1, $2, 'activity', $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
                 returning {RECORD_COLUMNS}",
                self.table("record"),
            )))
            .bind(RecordId::generate().as_uuid())
            .bind(course.id.as_uuid())
            .bind(&title)
            .bind(module.as_uuid())
            .bind(item_number)
            .bind(root.id.as_uuid())
            .bind(fields.grade_type.code())
            .bind(fields.min)
            .bind(fields.max)
            .bind(fields.pass_grade)
            .bind(fields.weight)
            .bind(fields.extra_credit)
            .bind(fields.multiplier)
            .bind(fields.offset)
            .bind(key)
            .fetch_one(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            record(&row)
        };
        let code = if existing.is_some() {
            events::RECORD_UPDATED
        } else {
            events::RECORD_CREATED
        };
        self.publish_in(&mut *conn, code, &course, declared.id, None, None)
            .await?;
        self.queue_course_in(&mut *conn, course.id).await?;
        Ok(declared)
    }

    /// A grade record, for someone who sees the course.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied` without `records.view_own` or `records.view_all`.
    pub async fn record(&self, actor: &Actor, id: RecordId) -> Result<Record> {
        let found = self.stored_record(id).await?;
        let course = self.courses.course(found.course).await?;
        self.require_view(actor, &course).await?;
        if !self.can_see_record(actor, &course, &found).await? {
            return Err(Error::not_found("records.record_not_found"));
        }
        Ok(found)
    }

    /// Whether the actor sees a record: it is not hidden, or they hold `records.view_hidden`.
    pub(crate) async fn can_see_record(
        &self,
        actor: &Actor,
        course: &Course,
        found: &Record,
    ) -> Result<bool> {
        if found
            .hidden_until
            .is_none_or(|until| until <= Timestamp::from_offset_date_time(time::OffsetDateTime::now_utc()))
        {
            return Ok(true);
        }
        Ok(self
            .access
            .check(actor, crate::permissions::VIEW_HIDDEN, course.scope)
            .await?
            .allowed)
    }

    /// Changes the settings of a grade record, on the version it was read at; needs `records.manage` in the
    /// course, and `records.hide` when the date it is hidden until changes. A locked record is not changed. What counts
    /// of the grades people have already follows the new range, multiplier and offset.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation`, `conflict` (`records.locked`, or `records.record_graded` for
    /// another type of grade or another scale once someone has a grade, which would mean something else) and
    /// `precondition_failed` (`records.record_changed`).
    pub async fn update_record(
        &self,
        actor: &Actor,
        id: RecordId,
        fields: RecordFields,
        expected_version: Option<i32>,
    ) -> Result<Record> {
        let mut tx = self.db.begin().await?;
        let stored = self.record_in(&mut tx, id, Lock::Change).await?;
        let course = self.courses.course_in(&mut tx, stored.course).await?;
        self.access
            .require_in(&mut tx, actor, MANAGE, course.scope)
            .await?;
        if fields.hidden_until != stored.hidden_until {
            self.access.require_in(&mut tx, actor, HIDE, course.scope).await?;
        }
        if stored.locked_at.is_some() {
            return Err(Error::conflict("records.locked"));
        }
        if expected_version.is_some_and(|v| v != stored.version) {
            return Err(changed("records.record_changed", stored.version));
        }
        let fields = self.prepared_in(&mut tx, &course, fields).await?;
        let title = checked(&fields)?;
        let regraded = (fields.grade_type, fields.scale) != (stored.grade_type, stored.scale);
        if regraded && self.graded_in(&mut tx, id).await? {
            return Err(Error::conflict("records.record_graded"));
        }
        let derived = matches!(stored.kind, RecordKind::CategoryTotal | RecordKind::CourseTotal);
        let row = sqlx::query(sql(format!(
            "update {} set title = $2, grade_type = $3, \"min\" = $4, \"max\" = $5, pass_grade = $6, weight = $7,
             extra_credit = $8, multiplier = $9, offset_value = $10, hidden_until = $11, scale_id = $12,
             version = version + 1
             where id = $1 returning {RECORD_COLUMNS}",
            self.table("record")
        )))
        .bind(id.as_uuid())
        .bind(if derived { stored.title.as_str() } else { title.as_str() })
        .bind(fields.grade_type.code())
        .bind(fields.min)
        .bind(fields.max)
        .bind(fields.pass_grade)
        .bind(fields.weight)
        .bind(fields.extra_credit)
        .bind(fields.multiplier)
        .bind(fields.offset)
        .bind(fields.hidden_until.map(|t| t.as_offset_date_time()))
        .bind(fields.scale.map(|s| s.as_uuid()))
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let updated = record(&row);
        if !derived && !self.has_formula_in(&mut tx, id).await? {
            self.recount_in(&mut tx, &course, &updated, principal(actor))
                .await?;
        }
        self.publish_in(
            &mut tx,
            events::RECORD_UPDATED,
            &course,
            id,
            None,
            principal(actor),
        )
        .await?;
        self.queue_course_in(&mut tx, course.id).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(updated)
    }

    /// Whether anyone has a grade on a record.
    pub(super) async fn graded_in(&self, conn: &mut PgConnection, id: RecordId) -> Result<bool> {
        sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where record_id = $1)",
            self.table("grade")
        )))
        .bind(id.as_uuid())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Moves the record of an activity or a manual one to a place in a category of its course, or in the root of the
    /// course; needs `records.manage`. The totals it leaves and enters are computed again.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `conflict` (`records.record_not_movable`) for a total, which goes with its
    /// category, (`records.locked`), `validation` (`records.formula_cycle`) when the total of the category would read a
    /// formula that reads that total, and (`courses.sibling_unknown`) for a sibling that is not there.
    pub async fn move_record(
        &self,
        actor: &Actor,
        id: RecordId,
        category: Option<CategoryId>,
        place: Place<RecordId>,
    ) -> Result<Record> {
        let course = self.courses.course(self.course_of_record(id).await?).await?;
        self.access.require(actor, MANAGE, course.scope).await?;
        let mut tx = self.db.begin().await?;
        let root = self.locked_root_in(&mut tx, &course).await?;
        let stored = self.record_in(&mut tx, id, Lock::Change).await?;
        if stored.total_of.is_some() {
            return Err(Error::conflict("records.record_not_movable"));
        }
        if stored.locked_at.is_some() {
            return Err(Error::conflict("records.locked"));
        }
        let holder = self
            .category_in(&mut tx, category.unwrap_or(root.id), true)
            .await?;
        if holder.course != course.id {
            return Err(Error::not_found("records.category_not_found"));
        }
        let mut siblings = self.record_siblings_in(&mut tx, holder.id).await?;
        siblings.retain(|(sibling, _)| *sibling != id);
        let key = sort_key::place(&siblings, place)?;
        let row = sqlx::query(sql(format!(
            "update {} set category_id = $2, sort_key = $3, version = version + 1 where id = $1
             returning {RECORD_COLUMNS}",
            self.table("record")
        )))
        .bind(id.as_uuid())
        .bind(holder.id.as_uuid())
        .bind(key)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.require_no_cycle_in(&mut tx, course.id, id).await?;
        self.publish_in(
            &mut tx,
            events::RECORD_UPDATED,
            &course,
            id,
            None,
            principal(actor),
        )
        .await?;
        self.queue_course_in(&mut tx, course.id).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(record(&row))
    }

    /// Deletes a manual grade record with its grades; needs `records.manage` in the course. Activity
    /// records go with their course module, and totals with their category.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `conflict` (`records.record_not_deletable`).
    pub async fn delete_record(&self, actor: &Actor, id: RecordId) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let stored = self.record_in(&mut tx, id, Lock::Change).await?;
        let course = self.courses.course_in(&mut tx, stored.course).await?;
        self.access
            .require_in(&mut tx, actor, MANAGE, course.scope)
            .await?;
        if stored.kind != RecordKind::Manual {
            return Err(Error::conflict("records.record_not_deletable"));
        }
        let readers = self.read_by_formulas_in(&mut tx, id).await?;
        if readers > 0 {
            return Err(
                Error::conflict("records.record_used_by_formula").with_param("formulas", readers.to_string())
            );
        }
        self.publish_in(
            &mut tx,
            events::RECORD_DELETED,
            &course,
            id,
            None,
            principal(actor),
        )
        .await?;
        sqlx::query(sql(format!("delete from {} where id = $1", self.table("record"))))
            .bind(id.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        self.queue_course_in(&mut tx, course.id).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Locks or unlocks a record: while it is locked its settings and its grades do not change; needs
    /// `records.lock` in the course.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`.
    pub async fn set_record_locked(&self, actor: &Actor, id: RecordId, locked: bool) -> Result<Record> {
        let mut tx = self.db.begin().await?;
        let stored = self.record_in(&mut tx, id, Lock::Change).await?;
        let course = self.courses.course_in(&mut tx, stored.course).await?;
        self.access.require_in(&mut tx, actor, LOCK, course.scope).await?;
        if stored.locked_at.is_some() == locked {
            return Ok(stored);
        }
        let row = sqlx::query(sql(format!(
            "update {} set locked_at = case when $2 then now() else null end, version = version + 1
             where id = $1 returning {RECORD_COLUMNS}",
            self.table("record")
        )))
        .bind(id.as_uuid())
        .bind(locked)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.publish_in(&mut tx, events::LOCKED, &course, id, None, principal(actor))
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(record(&row))
    }
}

impl Records {
    /// The scope of a course, for the permission checked before a change.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course.
    pub async fn course_scope(&self, course: kampus_courses::CourseId) -> Result<kampus_access::ScopeId> {
        Ok(self.courses.course(course).await?.scope)
    }

    /// The scope of the course of a grade record.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown record.
    pub async fn record_scope(&self, id: RecordId) -> Result<kampus_access::ScopeId> {
        let stored = self.stored_record(id).await?;
        self.course_scope(stored.course).await
    }

    /// The scope of the course of a category.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown category.
    pub async fn category_scope(&self, id: CategoryId) -> Result<kampus_access::ScopeId> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let stored = self.category_in(&mut conn, id, false).await?;
        self.course_scope(stored.course).await
    }
}
