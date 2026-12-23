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

//! What records tells the modules that react to grades: the grade of people on a course module, or on a record as a
//! share of its range, read as kept whatever they may see of it.

use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::Result;
use rust_decimal::Decimal;
use sqlx::PgConnection;

use crate::{RecordId, Records, sql};

/// What a person has on the first grade a course module gives, for the modules that react to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityGrade {
    /// What counts of the grade; none when the person has none.
    pub value: Option<Decimal>,
    /// The lowest grade of the record.
    pub min: Decimal,
    /// The highest grade of the record.
    pub max: Decimal,
    /// The grade that passes, when the record has one.
    pub pass_grade: Option<Decimal>,
}

impl Records {
    /// What a person has on the first grade a course module gives; none when the course module has no grade record. It is
    /// read on the connection of the module that reacts to it, so it never waits for another one of the pool.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn activity_grade_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
        account: kampus_access::PrincipalId,
    ) -> Result<Option<ActivityGrade>> {
        let row = sqlx::query(sql(format!(
            "select r.\"min\", r.\"max\", r.pass_grade, g.\"final\" from {} r
             left join {} g on g.record_id = r.id and g.account_id = $2 and not g.excluded
             where r.course_module_id = $1 order by r.item_number limit 1",
            self.table("record"),
            self.table("grade")
        )))
        .bind(module.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map(|r| ActivityGrade {
            value: sqlx::Row::get::<Option<Decimal>, _>(&r, "final").map(|d| d.normalize()),
            min: sqlx::Row::get::<Decimal, _>(&r, "min").normalize(),
            max: sqlx::Row::get::<Decimal, _>(&r, "max").normalize(),
            pass_grade: sqlx::Row::get::<Option<Decimal>, _>(&r, "pass_grade").map(|d| d.normalize()),
        }))
    }

    /// The course of a grade record, whoever asks.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown record.
    pub async fn course_of_record(&self, record: RecordId) -> Result<kampus_courses::CourseId> {
        Ok(self.stored_record(record).await?.course)
    }

    /// The grade of each of some people on a record as a share of its range, from 0 to 100, read as kept whatever they
    /// may see of it; someone without a grade, or whose grade is excluded, is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn grade_shares(
        &self,
        record: RecordId,
        accounts: &[kampus_access::PrincipalId],
    ) -> Result<std::collections::HashMap<kampus_access::PrincipalId, Decimal>> {
        let ids: Vec<uuid::Uuid> = accounts.iter().map(kampus_access::PrincipalId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select g.account_id, r.\"min\", r.\"max\", g.\"final\" from {} r
             join {} g on g.record_id = r.id and not g.excluded and g.\"final\" is not null
             where r.id = $1 and g.account_id = any($2)",
            self.table("record"),
            self.table("grade")
        )))
        .bind(record.as_uuid())
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let (low, high): (Decimal, Decimal) =
                    (sqlx::Row::get(row, "min"), sqlx::Row::get(row, "max"));
                let value: Decimal = sqlx::Row::get(row, "final");
                ((value - low) * Decimal::ONE_HUNDRED)
                    .checked_div(high - low)
                    .map(|share| {
                        (
                            kampus_access::PrincipalId::from_uuid(sqlx::Row::get(row, "account_id")),
                            share,
                        )
                    })
            })
            .collect())
    }

    /// The course module a grade record belongs to, when it is the record of an activity.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn module_of_record(&self, record: RecordId) -> Result<Option<ModuleId>> {
        let module: Option<Option<uuid::Uuid>> = sqlx::query_scalar(sql(format!(
            "select course_module_id from {} where id = $1",
            self.table("record")
        )))
        .bind(record.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(module.flatten().map(ModuleId::from_uuid))
    }
}

impl Records {
    /// The people with a grade on a course module, read on a connection the caller holds.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn graded_accounts_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
    ) -> Result<Vec<kampus_access::PrincipalId>> {
        let people: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select g.account_id from {} g join {} r on r.id = g.record_id where r.course_module_id = $1",
            self.table("grade"),
            self.table("record")
        )))
        .bind(module.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(people
            .into_iter()
            .map(kampus_access::PrincipalId::from_uuid)
            .collect())
    }

    /// The course modules of a course whose grade a person may see, as the actor may see it: the same rule
    /// as [`Records::grades_for`], so what depends on a grade is shown only when the grade is.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`.
    pub async fn modules_with_visible_grade(
        &self,
        actor: &Actor,
        course: kampus_courses::CourseId,
        account: kampus_access::PrincipalId,
    ) -> Result<std::collections::HashSet<ModuleId>> {
        let visible: std::collections::HashSet<RecordId> = self
            .grades_for(actor, course, account)
            .await?
            .into_iter()
            .map(|g| g.record)
            .collect();
        let rows = sqlx::query(sql(format!(
            "select id, course_module_id from {} where course_id = $1 and course_module_id is not null",
            self.table("record")
        )))
        .bind(course.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .filter(|r| visible.contains(&RecordId::from_uuid(sqlx::Row::get(*r, "id"))))
            .map(|r| ModuleId::from_uuid(sqlx::Row::get(r, "course_module_id")))
            .collect())
    }
}
