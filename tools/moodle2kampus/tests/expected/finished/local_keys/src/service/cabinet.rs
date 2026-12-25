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

//! What was in `cabinet`.

use kampus_common::{Error, Result};
use uuid::Uuid;

use crate::db::rows::KeyRow;

use crate::{Keys, sql};

/// What a name is ordered by: its parts without capitals, where a number goes by its value.
fn natural(name: &str) -> Vec<(bool, u64, String)> {
    let mut parts: Vec<(bool, u64, String)> = Vec::new();
    for c in name.to_lowercase().chars() {
        let digit = c.to_digit(10).map(u64::from);
        match (parts.last_mut(), digit) {
            (Some((false, number, _)), Some(digit)) => {
                *number = number.saturating_mul(10).saturating_add(digit);
            }
            (Some((true, _, text)), None) => text.push(c),
            (_, Some(digit)) => parts.push((false, digit, String::new())),
            (_, None) => parts.push((true, 0, c.to_string())),
        }
    }
    parts
}

impl Keys {
    /// Hangs a key.
    ///
    /// A draft of `local_keys\cabinet::hang` (line 32 of `classes/cabinet.php`): read one against the other before it
    /// is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn hang(&self, code: &str, room: &str) -> Result<Uuid> {
        let key_id = Uuid::now_v7();
        sqlx::query(sql(format!(
            "insert into {} (id, code, room, created_at) values ($1, $2, $3, $4)",
            self.table("key")
        )))
        .bind(key_id)
        .bind(code)
        .bind(room)
        .bind(self.now().as_offset_date_time())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(key_id)
    }

    /// A key by its identifier.
    ///
    /// A draft of `local_keys\cabinet::get_key` (line 43 of `classes/cabinet.php`): read one against the other before
    /// it is used.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_keys.key_missing`) when it is not there.
    pub async fn get_key(&self, key_id: Uuid) -> Result<KeyRow> {
        sqlx::query_as::<_, KeyRow>(sql(format!(
            "select {} from {} where id = $1",
            KeyRow::COLUMNS,
            self.table("key")
        )))
        .bind(key_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_keys.key_missing"))
    }

    /// The code of the key that goes after another one: K-009 after K-008.
    #[must_use]
    pub fn next_code(code: &str) -> String {
        if code.is_empty() {
            return "K-001".to_owned();
        }
        let (prefix, number) = code.split_once('-').unwrap_or((code, ""));
        let digits: String = number.chars().take_while(char::is_ascii_digit).collect();
        let number: i64 = digits.parse().unwrap_or(0);
        format!("{prefix}-{:03}", number.saturating_add(1))
    }

    /// Some rooms in one line, each one once and in order.
    #[must_use]
    pub fn rooms_line(rooms: &[String]) -> String {
        let mut once: Vec<&str> = Vec::new();
        for room in rooms.iter().map(|room| room.trim()) {
            if !matches!(room, "" | "0") && !once.contains(&room) {
                once.push(room);
            }
        }
        once.sort_by_cached_key(|room| natural(room));
        once.join(", ")
    }
}
