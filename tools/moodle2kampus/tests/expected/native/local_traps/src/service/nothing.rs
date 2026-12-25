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
    /// A draft of `local_traps\nothing::missing_step` (line 28 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::missing_label` (line 43 of `classes/nothing.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn missing_label(&self, step_id: Uuid) -> Result<String> {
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
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because it asks whether something is there that always is now (line 61 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn is_set(&self, step_id: Uuid) -> Result<bool> {
        let _ = step_id;
        waiting("local_traps\\nothing::is_set").await
    }

    /// Whether a date that is zero when there is none is empty.
    ///
    /// A draft of `local_traps\nothing::is_empty` (line 70 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::is_unseen` (line 82 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::closed_or_seen` (line 94 of `classes/nothing.php`): read one against the
    /// other before it is used.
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
    ///
    /// A draft of `local_traps\nothing::kind_of_limit` (line 107 of `classes/nothing.php`): read one against the
    /// other before it is used.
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
    ///
    /// A draft of `local_traps\nothing::kind_of_next` (line 123 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::open_count` (line 173 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::without_next` (line 185 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::count_for` (line 204 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::count_unless` (line 215 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::count_none` (line 226 of `classes/nothing.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn count_none(&self) -> Result<i64> {
        self.count_unless(None).await
    }

    /// How a step is done, which is one of several ways.
    ///
    /// A draft of `local_traps\nothing::mode_of` (line 233 of `classes/nothing.php`): read one against the other
    /// before it is used.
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
    /// A draft of `local_traps\nothing::is_last_mode` (line 242 of `classes/nothing.php`): read one against the other
    /// before it is used.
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

    /// Gives a value to what somebody did not fill, in what a form gives and not in a row.
    ///
    /// It stops here because it asks whether something is there that always is now (line 254 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn filled_in(&self, step: &StepRow) -> Result<()> {
        let _ = step;
        waiting("local_traps\\nothing::filled_in").await
    }

    /// No, where the type makes it an empty text.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `false`.
    ///
    /// It stops here because the type it declares makes another value of what it answers (line 262 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn no_label(&self) -> Result<Value> {
        waiting("local_traps\\nothing::no_label").await
    }

    /// What a page says while it is asked for, which is not so in the rest.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - On a condition, answers what that gives.
    /// - Answers what that gives.
    ///
    /// It stops here because what the constant `TRAPS_ALONE` holds depends on something (line 270 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn is_alone(&self) -> Result<String> {
        waiting("local_traps\\nothing::is_alone").await
    }

    /// A constant that depends on something.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because what the constant `TRAPS_MOST` holds depends on something (line 280 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn most(&self) -> Result<Value> {
        waiting("local_traps\\nothing::most").await
    }

    /// One that has its value whatever happens.
    ///
    /// A draft of `local_traps\nothing::least` (line 286 of `classes/nothing.php`): read one against the other before
    /// it is used.
    #[must_use]
    pub fn least() -> i64 {
        3
    }

    /// The name of a table, which is another one now.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because it gives the name of a table, which is another one now (line 294 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn table_value(&self) -> Result<String> {
        waiting("local_traps\\nothing::table").await
    }

    /// The names of some permissions.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers a list of 2 values.
    ///
    /// It stops here because it gives the name of a permission of the platform, which is another one now (line 301 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn permissions(&self) -> Result<Value> {
        waiting("local_traps\\nothing::permissions").await
    }

    /// The name of a class.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because it gives the name of a class, which is another thing now (line 308 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn event_name(&self) -> Result<String> {
        waiting("local_traps\\nothing::event_name").await
    }

    /// The name of a permission of the plugin, which has a new one.
    ///
    /// A draft of `local_traps\nothing::permission` (line 314 of `classes/nothing.php`): read one against the other
    /// before it is used.
    #[must_use]
    pub fn permission() -> String {
        "local_traps.see".to_owned()
    }

    /// How many steps of a board have one after them, or none for zero.
    ///
    /// A draft of `local_traps\nothing::followed_by` (line 321 of `classes/nothing.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn followed_by(&self, board_id: Uuid, next_id: Option<Uuid>) -> Result<i64> {
        sqlx::query_scalar::<_, i64>(sql(format!(
            "select count(*) from {} where board_id = $1 and next_id is not distinct from $2",
            self.table("step")
        )))
        .bind(board_id)
        .bind(next_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// The same, for whoever asks this one.
    ///
    /// A draft of `local_traps\nothing::followed_too` (line 329 of `classes/nothing.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn followed_too(&self, board_id: Uuid, next_id: Option<Uuid>) -> Result<i64> {
        self.followed_by(board_id, next_id).await
    }

    /// The same, where it is not known whether none is zero.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Counts the rows of `step`.
    /// - Answers what that gives.
    ///
    /// It stops here because it looks for `next_id` with something that may be empty in another way (line 341 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn followed_by_any(&self, board_id: Uuid, next_id: Option<Uuid>) -> Result<Value> {
        let _ = (board_id, next_id);
        waiting("local_traps\\nothing::followed_by_any").await
    }

    /// The same with a condition written as text.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Counts the rows of `step`.
    /// - Answers what that gives.
    ///
    /// It stops here because a condition of a table has something the converter does not read (line 349 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn followed_where(&self, board_id: Uuid, next_id: Option<Uuid>) -> Result<Value> {
        let _ = (board_id, next_id);
        waiting("local_traps\\nothing::followed_where").await
    }

    /// Whether a step has one after it, or none for zero.
    ///
    /// A draft of `local_traps\nothing::is_before` (line 355 of `classes/nothing.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_traps.step_missing`) when it is not there.
    pub async fn is_before(&self, step_id: Uuid, next_id: Option<Uuid>) -> Result<bool> {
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
        Ok(step.next_id == next_id)
    }

    /// What something has when nobody says it: a text, no, and nothing for what is not known.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - On a condition, answers what that gives.
    /// - On a condition, answers `false`.
    ///
    /// It stops here because it answers no in one place and nothing in another (line 364 of `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn default_of(&self, key: &str) -> Result<Value> {
        let _ = key;
        waiting("local_traps\\nothing::default_of").await
    }

    /// A row where the type says a list.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Reads rows of `step`.
    /// - Answers what that gives.
    ///
    /// It stops here because the type it declares makes another value of what it answers (line 376 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn as_list(&self, step_id: Uuid) -> Result<Value> {
        let _ = step_id;
        waiting("local_traps\\nothing::as_list").await
    }

    /// One more, told to whoever looks at the console.
    ///
    /// A draft of `local_traps\nothing::told` (line 384 of `classes/nothing.php`): read one against the other before
    /// it is used. It leaves out what it told whoever looked at the console.
    #[must_use]
    pub fn told(weight: i64) -> i64 {
        weight.saturating_add(1)
    }

    /// The column the steps are put in order by.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because it gives the name of a table or of a column, which is another one now (line 392 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn get_sort_field(&self) -> Result<Value> {
        waiting("local_traps\\nothing::get_sort_field").await
    }

    /// The address of a page of the plugin.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because it gives the address of a page, which is another one now (line 400 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn page_of_steps(&self) -> Result<String> {
        waiting("local_traps\\nothing::page_of_steps").await
    }

    /// The name of a picture of the plugin.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because it gives a name made of that of the plugin, which is another one now (line 407 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn picture(&self) -> Result<String> {
        waiting("local_traps\\nothing::picture").await
    }

    /// A name put together with that of the plugin.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers a text it puts together.
    ///
    /// It stops here because it gives a name made of that of the plugin, which is another one now (line 414 of
    /// `classes/nothing.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn name_of(&self, what: &str) -> Result<String> {
        let _ = what;
        waiting("local_traps\\nothing::name_of").await
    }
}
