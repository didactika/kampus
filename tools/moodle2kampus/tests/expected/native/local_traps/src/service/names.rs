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

//! What was in `names`.

use kampus_common::Result;
use serde_json::Value;
use uuid::Uuid;

use crate::support::waiting;

use crate::{Traps, sql};

impl Traps {
    /// A parameter that is given another value, and on a condition the first one again.
    ///
    /// A draft of `local_traps\names::shadowed` (line 28 of `classes/names.php`): read one against the other before
    /// it is used.
    #[must_use]
    pub fn shadowed(weight: i64) -> i64 {
        let kept_2 = weight;
        let mut weight = weight.saturating_mul(2);
        if kept_2 > 3 {
            weight = kept_2;
        }
        weight.saturating_add(kept_2)
    }

    /// A variable each block names.
    ///
    /// A draft of `local_traps\names::one_of_three` (line 44 of `classes/names.php`): read one against the other
    /// before it is used.
    #[must_use]
    pub fn one_of_three(first: bool, second: bool) -> i64 {
        if first {
            1_i64
        } else if second {
            2_i64
        } else {
            3_i64
        }
    }

    /// A variable that is nothing until a condition holds.
    ///
    /// A draft of `local_traps\names::found_or_not` (line 61 of `classes/names.php`): read one against the other
    /// before it is used.
    #[must_use]
    pub fn found_or_not(weight: i64) -> i64 {
        let mut found = None;
        if weight > 3 {
            found = Some(weight);
        }
        let Some(found) = found else {
            return -1;
        };
        found
    }

    /// A parameter that a block inside another one gives a value.
    ///
    /// A draft of `local_traps\names::filled_inside` (line 79 of `classes/names.php`): read one against the other
    /// before it is used.
    #[must_use]
    pub fn filled_inside(limit_value: Option<i64>, any_value: bool) -> i64 {
        let mut limit_value = limit_value;
        if any_value && limit_value.is_none() {
            limit_value = Some(7);
        }
        limit_value.unwrap_or(1)
    }

    /// Two variables of which each block changes one.
    ///
    /// A draft of `local_traps\names::given_both` (line 94 of `classes/names.php`): read one against the other before
    /// it is used.
    #[must_use]
    pub fn given_both(first: bool) -> i64 {
        let mut one = 1_i64;
        let mut two = 10_i64;
        if first {
            one = 5;
        } else {
            two = 50;
        }
        one.saturating_add(two)
    }

    /// A variable that is forgotten on a condition.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers one value or another, by a condition.
    ///
    /// It stops here because what `one` holds is not known here (line 116 of `classes/names.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn forgotten(&self, first: bool) -> Result<Value> {
        let _ = first;
        waiting("local_traps\\names::forgotten").await
    }

    /// A name that is another one for the same value.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `weight`.
    ///
    /// It stops here because it makes a variable another name of something (line 126 of `classes/names.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn by_reference(&self, weight: i64) -> Result<Value> {
        let _ = weight;
        waiting("local_traps\\names::by_reference").await
    }

    /// A parameter that changes the variable of whoever calls it.
    ///
    /// It stops here because it changes a variable of whoever calls it (line 137 of `classes/names.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn doubles(&self, weight: i64) -> Result<()> {
        let _ = weight;
        waiting("local_traps\\names::doubles").await
    }

    /// What is remembered from one call to the next.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `times`.
    ///
    /// It stops here because it remembers something from one call to the next (line 148 of `classes/names.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn times_called(&self, weight: i64) -> Result<Value> {
        let _ = weight;
        waiting("local_traps\\names::times_called").await
    }

    /// A variable that changes in the middle of an expression.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers a number it works out.
    ///
    /// It stops here because it does something in the middle of an expression (line 160 of `classes/names.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn in_the_middle(&self, weight: i64) -> Result<Value> {
        let _ = weight;
        waiting("local_traps\\names::in_the_middle").await
    }

    /// A record that is copied, which leaves the first one as it was.
    ///
    /// A draft of `local_traps\names::copied_list` (line 169 of `classes/names.php`): read one against the other
    /// before it is used.
    #[must_use]
    pub fn copied_list(weight: i64) -> i64 {
        weight.saturating_add(50)
    }

    /// How many steps of a board weigh more than a limit, ten when nobody says it.
    ///
    /// A draft of `local_traps\names::heavier_than` (line 183 of `classes/names.php`): read one against the other
    /// before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn heavier_than(&self, board_id: Uuid, limit_value: i64) -> Result<i64> {
        sqlx::query_scalar::<_, i64>(sql(format!(
            "select count(*) from {} where board_id = $1 and weight > $2",
            self.table("step")
        )))
        .bind(board_id)
        .bind(limit_value)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// The same with the limit nobody says.
    ///
    /// A draft of `local_traps\names::heavy` (line 194 of `classes/names.php`): read one against the other before it
    /// is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn heavy(&self, board_id: Uuid) -> Result<i64> {
        self.heavier_than(board_id, 10).await
    }
}
