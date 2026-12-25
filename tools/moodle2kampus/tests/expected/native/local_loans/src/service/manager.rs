// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What was in `manager`.

use kampus_access::Actor;
use kampus_common::{Error, Result, Timestamp};
use serde_json::Value;
use uuid::Uuid;

use crate::db::rows::ItemRow;
use crate::support::{person, waiting};

use crate::{Loans, sql};

impl Loans {
    /// Something a course lends.
    ///
    /// A draft of `local_loans\manager::get_item` (line 37 of `classes/manager.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_loans.item_missing`) when it is not there.
    pub async fn get_item(&self, item_id: Uuid) -> Result<ItemRow> {
        sqlx::query_as::<_, ItemRow>(sql(format!(
            "select {} from {} where id = $1",
            ItemRow::COLUMNS,
            self.table("item")
        )))
        .bind(item_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_loans.item_missing"))
    }

    /// The things a course lends, by name.
    ///
    /// A draft of `local_loans\manager::get_items` (line 48 of `classes/manager.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn manager_get_items(&self, course_id: Uuid) -> Result<Vec<ItemRow>> {
        sqlx::query_as::<_, ItemRow>(sql(format!(
            "select {} from {} where course_id = $1 and visible order by name limit 200",
            ItemRow::COLUMNS,
            self.table("item")
        )))
        .bind(course_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Adds something a course lends.
    ///
    /// A draft of `local_loans\manager::add_item` (line 62 of `classes/manager.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course; `permission_denied` without the permission `manage`; `unauthenticated` for
    /// somebody who is not signed in.
    pub async fn add_item(
        &self,
        actor: &Actor,
        course_id: Uuid,
        code: &str,
        name: &str,
        quantity: i64,
    ) -> Result<Uuid> {
        let context = self.course_scope(course_id).await?;
        self.require(actor, crate::permissions::MANAGE, context).await?;
        let item_usermodified = person(actor)?;
        let item_timecreated = self.now();
        let item_timemodified = self.now();
        let item_id = Uuid::now_v7();
        sqlx::query(sql(format!("insert into {} (id, course_id, code, name, quantity, modified_by, created_at, updated_at) values ($1, $2, $3, $4, $5, $6, $7, $8)", self.table("item")))).bind(item_id).bind(course_id).bind(code).bind(name).bind(quantity).bind(Some(item_usermodified)).bind(item_timecreated.as_offset_date_time()).bind(item_timemodified.as_offset_date_time()).execute(self.db.pool()).await.map_err(kampus_db::classify)?;
        Ok(item_id)
    }

    /// Whether somebody still has something.
    ///
    /// A draft of `local_loans\manager::has_loan` (line 84 of `classes/manager.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn has_loan(&self, item_id: Uuid, account_id: Uuid) -> Result<bool> {
        sqlx::query_scalar::<_, bool>(sql(format!(
            "select exists (select 1 from {} where item_id = $1 and account_id = $2 and returned_at is null)",
            self.table("loan")
        )))
        .bind(item_id)
        .bind(account_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// How many loans something has had.
    ///
    /// A draft of `local_loans\manager::count_loans` (line 95 of `classes/manager.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn count_loans(&self, item_id: Uuid) -> Result<i64> {
        sqlx::query_scalar::<_, i64>(sql(format!(
            "select count(*) from {} where item_id = $1",
            self.table("loan")
        )))
        .bind(item_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Notes that something came back.
    ///
    /// A draft of `local_loans\manager::take_back` (line 105 of `classes/manager.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn take_back(&self, loan_id: Uuid) -> Result<()> {
        sqlx::query(sql(format!(
            "update {} set returned_at = $1 where id = $2",
            self.table("loan")
        )))
        .bind(Some(self.now()).map(|at| at.as_offset_date_time()))
        .bind(loan_id)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    }

    /// Stops lending something, and forgets its loans.
    ///
    /// A draft of `local_loans\manager::delete_item` (line 115 of `classes/manager.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn delete_item(&self, item_id: Uuid) -> Result<()> {
        let mut tx = self.db.begin().await?;
        sqlx::query(sql(format!(
            "delete from {} where item_id = $1",
            self.table("loan")
        )))
        .bind(item_id)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!("delete from {} where id = $1", self.table("item"))))
            .bind(item_id)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(())
    }

    /// Whether whoever asks may lend the things of a course.
    ///
    /// A draft of `local_loans\manager::can_manage` (line 127 of `classes/manager.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course.
    pub async fn can_manage(&self, actor: &Actor, course_id: Uuid) -> Result<bool> {
        self.may(
            actor,
            crate::permissions::MANAGE,
            self.course_scope(course_id).await?,
        )
        .await
    }

    /// The names of the states of a loan.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers a record with `lent`, `overdue`, `returned`.
    ///
    /// It stops here because it gives a record that has no type (line 137 of `classes/manager.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn states(&self) -> Result<Value> {
        waiting("local_loans\\manager::states").await
    }

    /// The state of a loan at a moment.
    ///
    /// A draft of `local_loans\manager::state` (line 148 of `classes/manager.php`): read one against the other before
    /// it is used.
    #[must_use]
    pub fn state(returned_at: Option<Timestamp>, due_at: Timestamp, now: Timestamp) -> String {
        if returned_at.is_some() {
            return "returned".to_owned();
        }
        (if due_at < now { "overdue" } else { "lent" }).to_owned()
    }

    /// What a person has borrowed too long, with the name of each thing.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Asks the database with a statement of its own.
    /// - Answers what that gives.
    ///
    /// It stops here because it puts together a statement of the database (line 163 of `classes/manager.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn overdue(&self, account_id: Uuid) -> Result<Value> {
        let _ = account_id;
        waiting("local_loans\\manager::overdue").await
    }
}
