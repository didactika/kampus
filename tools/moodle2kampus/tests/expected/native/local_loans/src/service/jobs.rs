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

//! What the jobs do.

use kampus_common::Result;
use serde_json::json;
use uuid::Uuid;

use crate::db::rows::LoanRow;

use crate::{Loans, sql};

impl Loans {
    /// Remind whoever has something past its time.
    ///
    /// A draft of `local_loans\task\send_reminders::execute` (line 34 of `classes/task/send_reminders.php`): read one
    /// against the other before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn send_reminders(&self) -> Result<()> {
        if !self
            .setting_on(crate::settings::campus::REMIND, self.platform().await?)
            .await?
        {
            return Ok(());
        }
        let rows = sqlx::query_as::<_, LoanRow>(sql(format!(
            "select {} from {} where returned_at is null and (due_at is null or due_at < $1) order by id",
            LoanRow::COLUMNS,
            self.table("loan")
        )))
        .bind(self.now().as_offset_date_time())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for loan in &rows {
            self.tell(
                crate::settings::notifications::OVERDUE,
                loan.account_id,
                json!({}),
                &Uuid::now_v7().to_string(),
            )
            .await?;
        }
        Ok(())
    }
}
