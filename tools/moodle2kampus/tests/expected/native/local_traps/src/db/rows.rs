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

//! The rows of the tables of the plugin, as its functions read them.

use kampus_common::Timestamp;
use sqlx::postgres::PgRow;
use sqlx::types::time::OffsetDateTime;
use sqlx::{FromRow, Row};
use uuid::Uuid;

/// A row of `step`: A step of a board.
#[derive(Debug, Clone, PartialEq)]
pub struct StepRow {
    /// Its `id`.
    pub id: Uuid,
    /// Its `board_id`.
    pub board_id: Uuid,
    /// The step after it, or zero.
    pub next_id: Option<Uuid>,
    /// Its `label`.
    pub label: String,
    /// Its `weight`.
    pub weight: i64,
    /// Its `done`.
    pub done: bool,
    /// One of several ways.
    pub mode: i64,
    /// When it was closed, or zero.
    pub closed_at: Option<Timestamp>,
    /// When somebody saw it, or nothing.
    pub seen_at: Option<Timestamp>,
}

impl StepRow {
    /// Its columns, as a statement asks for them.
    pub const COLUMNS: &'static str = "id, board_id, next_id, label, weight, done, mode, closed_at, seen_at";
}

impl<'r> FromRow<'r, PgRow> for StepRow {
    fn from_row(row: &'r PgRow) -> sqlx::Result<Self> {
        Ok(Self {
            id: row.try_get("id")?,
            board_id: row.try_get("board_id")?,
            next_id: row.try_get("next_id")?,
            label: row.try_get("label")?,
            weight: row.try_get("weight")?,
            done: row.try_get("done")?,
            mode: i64::from(row.try_get::<i32, _>("mode")?),
            closed_at: row
                .try_get::<Option<OffsetDateTime>, _>("closed_at")?
                .map(Timestamp::from_offset_date_time),
            seen_at: row
                .try_get::<Option<OffsetDateTime>, _>("seen_at")?
                .map(Timestamp::from_offset_date_time),
        })
    }
}
