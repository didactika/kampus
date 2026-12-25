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

//! What was in `rows`.

use kampus_common::{Error, Result};
use serde_json::Value;
use uuid::Uuid;

use crate::db::rows::StepRow;
use crate::support::{only, waiting};

use crate::{Traps, sql};

impl Traps {
    /// The first of some rows nobody put in order.
    ///
    /// A draft of `local_traps\rows::first_label` (line 28 of `classes/rows.php`): read one against the other before
    /// it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn first_label(&self, board_id: Uuid) -> Result<String> {
        let steps = sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where board_id = $1 order by id",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(board_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let first = steps.first().cloned();
        let Some(first) = &first else {
            return Ok("none".to_owned());
        };
        Ok(first.label.clone())
    }

    /// The labels in the order they were closed, those that were not first.
    ///
    /// A draft of `local_traps\rows::by_closing` (line 44 of `classes/rows.php`): read one against the other before
    /// it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn by_closing(&self, board_id: Uuid) -> Result<String> {
        let mut text = String::new();
        for step in sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where board_id = $1 order by closed_at nulls first",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(board_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        {
            text = format!("{text}{}", step.label);
        }
        Ok(text.clone())
    }

    /// The same, from the last one.
    ///
    /// A draft of `local_traps\rows::by_closing_down` (line 59 of `classes/rows.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn by_closing_down(&self, board_id: Uuid) -> Result<String> {
        let mut text = String::new();
        for step in sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where board_id = $1 order by closed_at desc nulls last",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(board_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        {
            text = format!("{text}{}", step.label);
        }
        Ok(text.clone())
    }

    /// The only step of a board, which refuses several.
    ///
    /// A draft of `local_traps\rows::only_step` (line 74 of `classes/rows.php`): read one against the other before it
    /// is used.
    ///
    /// # Errors
    ///
    /// `conflict` (`local_traps.several_rows`) when there are several; `not_found` (`local_traps.step_missing`) when
    /// it is not there.
    pub async fn only_step(&self, board_id: Uuid) -> Result<String> {
        let step = only(
            sqlx::query_as::<_, StepRow>(sql(format!(
                "select {} from {} where board_id = $1 order by id limit 2",
                StepRow::COLUMNS,
                self.table("step")
            )))
            .bind(board_id)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?,
        )?
        .ok_or_else(|| Error::not_found("local_traps.step_missing"))?;
        Ok(step.label.clone())
    }

    /// Each step weighs one more.
    ///
    /// A draft of `local_traps\rows::heavier` (line 86 of `classes/rows.php`): read one against the other before it
    /// is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn heavier(&self, board_id: Uuid) -> Result<()> {
        let mut tx = self.db.begin().await?;
        for mut step in sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where board_id = $1 order by weight",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(board_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        {
            step.weight = step.weight.saturating_add(1);
            sqlx::query(sql(format!(
                "update {} set weight = $1 where id = $2",
                self.table("step")
            )))
            .bind(step.weight)
            .bind(step.id)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(())
    }

    /// The steps of a board in another one; the same record in each turn.
    ///
    /// A draft of `local_traps\rows::copy_steps` (line 101 of `classes/rows.php`): read one against the other before
    /// it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn copy_steps(&self, from_id: Uuid, to_id: Uuid) -> Result<()> {
        let mut tx = self.db.begin().await?;
        for step in sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where board_id = $1 order by weight",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(from_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        {
            let step_id = Uuid::now_v7();
            sqlx::query(sql(format!(
                "insert into {} (id, board_id, label, weight) values ($1, $2, $3, $4)",
                self.table("step")
            )))
            .bind(step_id)
            .bind(to_id)
            .bind(&step.label)
            .bind(step.weight)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(())
    }

    /// A record that keeps in a turn what the one before gave it.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Reads rows of `step`.
    /// - For each element, adds rows to `step`.
    ///
    /// It stops here because the values of a row depend on a condition (line 128 of `classes/rows.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn copy_some(&self, from_id: Uuid, to_id: Uuid) -> Result<()> {
        let _ = (from_id, to_id);
        waiting("local_traps\\rows::copy_some").await
    }

    /// What a record had when it was made, and not when it is read.
    ///
    /// A draft of `local_traps\rows::before_adding` (line 138 of `classes/rows.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn before_adding(&self, board_id: Uuid) -> Result<i64> {
        let seen_before = sqlx::query_scalar::<_, i64>(sql(format!(
            "select count(*) from {} where board_id = $1",
            self.table("step")
        )))
        .bind(board_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let step_id = Uuid::now_v7();
        sqlx::query(sql(format!(
            "insert into {} (id, board_id, label) values ($1, $2, $3)",
            self.table("step")
        )))
        .bind(step_id)
        .bind(board_id)
        .bind("new")
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(seen_before)
    }

    /// A row with two names, which is one.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `weight` of what it has.
    ///
    /// It stops here because it changes an object that something else may hold too (line 155 of `classes/rows.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn two_names(&self, step_id: Uuid) -> Result<Value> {
        let _ = step_id;
        waiting("local_traps\\rows::two_names").await
    }

    /// The rows of a list that change through the variable of a loop.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `total`.
    ///
    /// It stops here because it changes a row that somebody else holds (line 169 of `classes/rows.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn changed_in_the_list(&self, board_id: Uuid) -> Result<Value> {
        let _ = board_id;
        waiting("local_traps\\rows::changed_in_the_list").await
    }

    /// The keys of a list that was filled, which are positions.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - For each element, reads rows of `step`.
    /// - Answers what that gives.
    ///
    /// It stops here because what `key` holds is not known here (line 192 of `classes/rows.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes the rest.
    pub async fn keys_of_a_filled_list(&self, board_id: Uuid) -> Result<Value> {
        let mut list = Vec::new();
        for step in sqlx::query_as::<_, StepRow>(sql(format!(
            "select {} from {} where board_id = $1 order by weight",
            StepRow::COLUMNS,
            self.table("step")
        )))
        .bind(board_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        {
            list.push(step.clone());
        }
        let weight = 0_i64;
        let _ = &weight;
        waiting("local_traps\\rows::keys_of_a_filled_list").await
    }

    /// Goes on after something fails.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Takes rows out of `step`.
    /// - Goes on when something of that fails.
    /// - On a condition, answers what that gives.
    /// - Answers what that gives.
    ///
    /// It stops here because it goes on after something fails (line 205 of `classes/rows.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn after_failing(&self, board_id: Uuid) -> Result<Value> {
        let _ = board_id;
        waiting("local_traps\\rows::after_failing").await
    }

    /// How many different labels a board has.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Counts the rows of `step`.
    /// - Answers what that gives.
    ///
    /// It stops here because it gives `count_records_select` something the converter does not read (line 218 of
    /// `classes/rows.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn labels_apart(&self, board_id: Uuid) -> Result<Value> {
        let _ = board_id;
        waiting("local_traps\\rows::labels_apart").await
    }
}
