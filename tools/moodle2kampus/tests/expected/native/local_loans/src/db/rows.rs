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

//! The rows of the tables of the plugin, as its functions read them.

use kampus_common::Timestamp;
use rust_decimal::Decimal;
use sqlx::postgres::PgRow;
use sqlx::types::time::OffsetDateTime;
use sqlx::{FromRow, Row};
use uuid::Uuid;

/// A row of `item`: What a course lends.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemRow {
    /// Its `id`.
    pub id: Uuid,
    /// Its `course_id`.
    pub course_id: Uuid,
    /// Its `code`.
    pub code: String,
    /// Its `name`.
    pub name: String,
    /// Its `description`.
    pub description: Option<String>,
    /// Its `quantity`.
    pub quantity: i64,
    /// Its `price`.
    pub price: Option<Decimal>,
    /// Its `visible`.
    pub visible: bool,
    /// Its `modified_by`.
    pub modified_by: Option<Uuid>,
    /// Its `created_at`.
    pub created_at: Timestamp,
    /// Its `updated_at`.
    pub updated_at: Timestamp,
}

impl ItemRow {
    /// Its columns, as a statement asks for them.
    pub const COLUMNS: &'static str = "id, course_id, code, name, description, quantity, price, visible, modified_by, created_at, updated_at";
}

impl<'r> FromRow<'r, PgRow> for ItemRow {
    fn from_row(row: &'r PgRow) -> sqlx::Result<Self> {
        Ok(Self {
            id: row.try_get("id")?,
            course_id: row.try_get("course_id")?,
            code: row.try_get("code")?,
            name: row.try_get("name")?,
            description: row.try_get("description")?,
            quantity: row.try_get("quantity")?,
            price: row.try_get("price")?,
            visible: row.try_get("visible")?,
            modified_by: row.try_get("modified_by")?,
            created_at: Timestamp::from_offset_date_time(row.try_get("created_at")?),
            updated_at: Timestamp::from_offset_date_time(row.try_get("updated_at")?),
        })
    }
}

/// A row of `loan`: Who has what, and until when.
#[derive(Debug, Clone, PartialEq)]
pub struct LoanRow {
    /// Its `id`.
    pub id: Uuid,
    /// What was lent.
    pub item_id: Uuid,
    /// Who has it.
    pub account_id: Uuid,
    /// Its `quantity`.
    pub quantity: i64,
    /// Its `notes`.
    pub notes: Option<String>,
    /// Its `lent_at`.
    pub lent_at: Timestamp,
    /// Zero when it has no end.
    pub due_at: Option<Timestamp>,
    /// Its `returned_at`.
    pub returned_at: Option<Timestamp>,
}

impl LoanRow {
    /// Its columns, as a statement asks for them.
    pub const COLUMNS: &'static str =
        "id, item_id, account_id, quantity, notes, lent_at, due_at, returned_at";
}

impl<'r> FromRow<'r, PgRow> for LoanRow {
    fn from_row(row: &'r PgRow) -> sqlx::Result<Self> {
        Ok(Self {
            id: row.try_get("id")?,
            item_id: row.try_get("item_id")?,
            account_id: row.try_get("account_id")?,
            quantity: row.try_get("quantity")?,
            notes: row.try_get("notes")?,
            lent_at: Timestamp::from_offset_date_time(row.try_get("lent_at")?),
            due_at: row
                .try_get::<Option<OffsetDateTime>, _>("due_at")?
                .map(Timestamp::from_offset_date_time),
            returned_at: row
                .try_get::<Option<OffsetDateTime>, _>("returned_at")?
                .map(Timestamp::from_offset_date_time),
        })
    }
}
