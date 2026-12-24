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

//! What the operations of the plugin take and answer.

use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// What `get_items` takes.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct GetItems {
    /// The course.
    pub course_id: Uuid,
}

/// One of the entries of: What `get_items` answers.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct GetItemsAnswerEntry {
    /// The thing.
    pub id: Uuid,
    /// Its code.
    pub code: String,
    /// Its name.
    pub name: String,
    /// What it costs.
    pub price: Option<Decimal>,
    /// Whether people see it.
    pub visible: bool,
}

/// What `lend` takes.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct Lend {
    /// What is lent.
    pub item_id: Uuid,
    /// To whom.
    pub account_id: Uuid,
    /// For how many days.
    #[serde(default = "lend_days")]
    pub days: i64,
}

/// The `days` of `Lend` when nobody says it.
const fn lend_days() -> i64 {
    14
}

/// What `lend` answers.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct LendAnswer {
    /// The loan.
    pub id: Uuid,
}
