// This file is part of local_traps, a plugin of Kampus.
//
// Converted from local_traps 1.0.0 (2026060100) with moodle2kampus on 2026-12-24, which changed it.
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

//! What was in `nothing`.

use kampus_common::{Error, Result, Timestamp};
use serde_json::Value;
use uuid::Uuid;

use crate::db::rows::StepRow;
use crate::support::waiting;

use crate::{Traps, sql};

impl Traps {
    /// A row that may be missing.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn missing_step(&self, step_id: Uuid) -> Result<String> {
        let step = sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where id = $1",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(step_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let Some(step) = &step else {
            return Ok("missing".to_owned());
        };
        Ok(step.label.clone())
    }

    /// A value of a row that may be missing, which is no then.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn missing_field(&self, step_id: Uuid) -> Result<String> {
        let label = sqlx::query_scalar::<_, String>(sql(format!(
            "select label from {} where id = $1",
            self.table("step")
        )))
        .bind(step_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let Some(label) = &label else {
            return Ok("missing".to_owned());
        };
        Ok(format!("label {label}"))
    }

    /// Whether a date that is zero when there is none is set, which it always is.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_traps.step_missing`) when it is not there.
    pub async fn is_set(&self, step_id: Uuid) -> Result<bool> {
        sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where id = $1",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(step_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_traps.step_missing"))?;
        Ok(true)
    }

    /// Whether a date that is zero when there is none is empty.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_traps.step_missing`) when it is not there.
    pub async fn is_empty(&self, step_id: Uuid) -> Result<bool> {
        let step = sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where id = $1",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(step_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_traps.step_missing"))?;
        Ok(step.closed_at.is_none())
    }

    /// Whether a date that is nothing when there is none is nothing.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_traps.step_missing`) when it is not there.
    pub async fn is_unseen(&self, step_id: Uuid) -> Result<bool> {
        let step = sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where id = $1",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(step_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_traps.step_missing"))?;
        Ok(step.seen_at.is_none())
    }

    /// The first of two dates that is there, where zero is there.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_traps.step_missing`) when it is not there.
    pub async fn closed_or_seen(&self, step_id: Uuid) -> Result<bool> {
        let step = sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where id = $1",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(step_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_traps.step_missing"))?;
        let when_value = step.closed_at;
        Ok(when_value.is_some())
    }

    /// Nothing is not the same as zero.
    #[must_use]
    pub fn kind_of_limit(limit_value: Option<i64>) -> String {
        let Some(limit_value) = limit_value else {
            return "none".to_owned();
        };
        if limit_value == 0 {
            return "zero".to_owned();
        }
        "some".to_owned()
    }

    /// Whether a step is given, nothing being that all are.
    #[must_use]
    pub fn kind_of_next(next_id: Option<Uuid>) -> String {
        if next_id.is_none() {
            return "all".to_owned();
        }
        "one".to_owned()
    }

    /// Gives a zero where nothing was looked for.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Calls `kind_of_next`.
    /// - Answers what that gives.
    ///
    /// It stops here because `kind_of_next` tells nothing, no and zero apart, and it is given another one (line 139
    /// of `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn next_of(&self, step_id: Uuid) -> Result<String> {
        let _ = step_id;
        waiting("local_traps\\nothing::next_of").await
    }

    /// A number of a table against nothing.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers whether a condition holds.
    ///
    /// It stops here because it tells nothing, no and zero apart, and what this had is not known (line 151 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn weighs_nothing(&self, step_id: Uuid) -> Result<bool> {
        let _ = step_id;
        waiting("local_traps\\nothing::weighs_nothing").await
    }

    /// A number of a table against zero and its type.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers whether a condition holds.
    ///
    /// It stops here because it compares two values with their types, and one of them is not certain (line 163 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn weighs_zero(&self, step_id: Uuid) -> Result<bool> {
        let _ = step_id;
        waiting("local_traps\\nothing::weighs_zero").await
    }

    /// How many steps of a board were not closed before a moment: zero is before.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn open_count(&self, board_id: Uuid, now: Timestamp) -> Result<i64> {
        sqlx::query_scalar::<_, i64>(sql(format!(
            "select count(*) from {} where board_id = $1 and (closed_at is null or closed_at < $2)",
            self.table("step")
        )))
        .bind(board_id)
        .bind(now.as_offset_date_time())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// How many steps of a board have none after them.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn without_next(&self, board_id: Uuid) -> Result<i64> {
        sqlx::query_scalar::<_, i64>(sql(format!(
            "select count(*) from {} where board_id = $1 and next_id is null",
            self.table("step")
        )))
        .bind(board_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// How many steps have nothing where they have a zero.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Counts the rows of `step`.
    /// - Answers what that gives.
    ///
    /// It stops here because it looks for `next_id` empty in a way it never is (line 198 of `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn next_is_nothing(&self, board_id: Uuid) -> Result<Value> {
        let _ = board_id;
        waiting("local_traps\\nothing::next_is_nothing").await
    }

    /// How many steps a board has, or all of them for no board.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn count_for(&self, board_id: Option<Uuid>) -> Result<i64> {
        let Some(board_id) = board_id else {
            return sqlx::query_scalar::<_, i64>(sql(format!("select count(*) from {}", self.table("step"))))
                .fetch_one(self.db.pool())
                .await
                .map_err(kampus_db::classify);
        };
        sqlx::query_scalar::<_, i64>(sql(format!(
            "select count(*) from {} where board_id = $1",
            self.table("step")
        )))
        .bind(board_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// The same, where no board is something else.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn count_unless(&self, board_id: Option<Uuid>) -> Result<i64> {
        let Some(board_id) = board_id else {
            return Ok(-1);
        };
        sqlx::query_scalar::<_, i64>(sql(format!(
            "select count(*) from {} where board_id = $1",
            self.table("step")
        )))
        .bind(board_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Asks for no board.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn count_none(&self) -> Result<i64> {
        self.count_unless(None).await
    }

    /// How a step is done, which is one of several ways.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_traps.step_missing`) when it is not there.
    pub async fn mode_of(&self, step_id: Uuid) -> Result<i64> {
        let step = sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where id = $1",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(step_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_traps.step_missing"))?;
        Ok(step.mode)
    }

    /// Whether a step is done the last way.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_traps.step_missing`) when it is not there.
    pub async fn is_last_mode(&self, step_id: Uuid) -> Result<bool> {
        let step = sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where id = $1",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(step_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_traps.step_missing"))?;
        Ok(step.mode == 2)
    }
}
