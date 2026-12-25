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

//! What was in `loops`.

use kampus_common::Result;
use serde_json::Value;
use uuid::Uuid;

use crate::db::rows::StepRow;
use crate::support::waiting;

use crate::{Traps, sql};

impl Traps {
    /// What the steps of a board weigh together.
    ///
    /// A draft of `local_traps\loops::total_weight` (line 28 of `classes/loops.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn total_weight(&self, board_id: Uuid) -> Result<i64> {
        let mut total = 0_i64;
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
            total = total.saturating_add(step.weight);
        }
        Ok(total)
    }

    /// The label of the last step of a board; the last row wins.
    ///
    /// A draft of `local_traps\loops::last_label` (line 43 of `classes/loops.php`): read one against the other before
    /// it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn last_label(&self, board_id: Uuid) -> Result<Option<String>> {
        let mut last = None;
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
            last = Some(step.label.clone());
        }
        Ok(last.clone())
    }

    /// How many times the label is another one than that of the step before.
    ///
    /// A draft of `local_traps\loops::changes_of_label` (line 58 of `classes/loops.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn changes_of_label(&self, board_id: Uuid) -> Result<i64> {
        let mut previous = None;
        let mut changes = 0_i64;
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
            if let Some(previous) = &previous
                && *previous != step.label
            {
                changes = changes.saturating_add(1);
            }
            previous = Some(step.label.clone());
        }
        Ok(changes)
    }

    /// The first label that weighs more than a limit; it leaves early.
    ///
    /// A draft of `local_traps\loops::first_over` (line 78 of `classes/loops.php`): read one against the other before
    /// it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn first_over(&self, board_id: Uuid, limit_value: i64) -> Result<String> {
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
            if step.weight > limit_value {
                return Ok(step.label.clone());
            }
        }
        Ok(String::new())
    }

    /// How many steps are left to do before the first one that is closed.
    ///
    /// A draft of `local_traps\loops::open_before_closed` (line 94 of `classes/loops.php`): read one against the
    /// other before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn open_before_closed(&self, board_id: Uuid) -> Result<i64> {
        let mut count_2 = 0_i64;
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
            if step.done {
                continue;
            }
            if step.closed_at.is_some() {
                break;
            }
            count_2 = count_2.saturating_add(1);
        }
        Ok(count_2)
    }

    /// The label of the last done step before the first pending one.
    ///
    /// A draft of `local_traps\loops::done_before_pending` (line 115 of `classes/loops.php`): read one against the
    /// other before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn done_before_pending(&self, board_id: Uuid) -> Result<String> {
        let mut skipped = None;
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
            if step.done {
                skipped = Some(step.label.clone());
                continue;
            }
            if let Some(skipped) = &skipped {
                return Ok(skipped.to_owned());
            }
        }
        Ok("none".to_owned())
    }

    /// The label a loop had when it was left.
    ///
    /// A draft of `local_traps\loops::label_where_left` (line 136 of `classes/loops.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn label_where_left(&self, board_id: Uuid) -> Result<String> {
        let mut label = "none".to_owned();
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
            label.clone_from(&step.label);
            if step.done {
                "done".clone_into(&mut label);
                break;
            }
        }
        Ok(label.clone())
    }

    /// How many steps of a board weigh as much as another one of it, twice for each pair.
    ///
    /// A draft of `local_traps\loops::pairs` (line 155 of `classes/loops.php`): read one against the other before it
    /// is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn pairs(&self, board_id: Uuid) -> Result<i64> {
        let mut pairs = 0_i64;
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
            let mut same = 0_i64;
            for other in sqlx::query_as::<_, StepRow>(sql(format!(
                "select {} from {} where board_id = $1 order by weight",
                StepRow::COLUMNS,
                self.table("step")
            )))
            .bind(board_id)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?
            {
                if other.weight == step.weight {
                    same = same.saturating_add(1);
                }
            }
            pairs = pairs.saturating_add(same.saturating_sub(1));
        }
        Ok(pairs)
    }

    /// The labels of a board, one after the other.
    ///
    /// A draft of `local_traps\loops::joined` (line 176 of `classes/loops.php`): read one against the other before it
    /// is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn joined(&self, board_id: Uuid) -> Result<String> {
        let mut text = String::new();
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
            text = format!("{text}{};", step.label);
        }
        Ok(text.clone())
    }

    /// What the variable of a loop holds after it.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `label` of what it has.
    ///
    /// It stops here because what `step` holds is not known here (line 197 of `classes/loops.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn after_the_loop(&self, board_id: Uuid) -> Result<String> {
        let _ = board_id;
        waiting("local_traps\\loops::after_the_loop").await
    }

    /// What a variable holds after a loop that may have given it a value.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `label`.
    ///
    /// It stops here because what `label` holds is not known here (line 211 of `classes/loops.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn one_of_two(&self, board_id: Uuid) -> Result<String> {
        let _ = board_id;
        waiting("local_traps\\loops::one_of_two").await
    }

    /// A loop inside another one that leaves both.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Reads rows of `step`.
    /// - For each element, reads rows of `step`.
    /// - Answers `count`.
    ///
    /// It stops here because the converter does not read this statement (line 226 of `classes/loops.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn left_two_levels(&self, board_id: Uuid) -> Result<Value> {
        let _ = board_id;
        waiting("local_traps\\loops::left_two_levels").await
    }

    /// How many times a weight is halved.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `times`.
    ///
    /// It stops here because a loop repeats while a condition holds (line 242 of `classes/loops.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn halves(&self, weight: i64) -> Result<Value> {
        let _ = weight;
        waiting("local_traps\\loops::halves").await
    }
}
