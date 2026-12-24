// This file is part of local_keys, a plugin of Kampus.
//
// Converted from local_keys 1.0.0 (2026060100) with moodle2kampus on 2026-12-24, which changed it.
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
use sqlx::{FromRow, Row};
use uuid::Uuid;

/// A row of `key`: A key and the room it opens.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyRow {
    /// Its `id`.
    pub id: Uuid,
    /// What is written on it.
    pub code: String,
    /// Its `room`.
    pub room: String,
    /// Its `created_at`.
    pub created_at: Timestamp,
}

impl KeyRow {
    /// Its columns, as a statement asks for them.
    pub const COLUMNS: &'static str = "id, code, room, created_at";
}

impl<'r> FromRow<'r, PgRow> for KeyRow {
    fn from_row(row: &'r PgRow) -> sqlx::Result<Self> {
        Ok(Self {
            id: row.try_get("id")?,
            code: row.try_get("code")?,
            room: row.try_get("room")?,
            created_at: Timestamp::from_offset_date_time(row.try_get("created_at")?),
        })
    }
}
