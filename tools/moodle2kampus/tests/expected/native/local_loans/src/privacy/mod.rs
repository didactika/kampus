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

//! What the plugin keeps of each person, how it is exported and how it is erased.

use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{Loans, sql};

/// The handlers of this plugin.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[
    PrivacyHandlerDeclaration {
        code: "local_loans.item",
        purpose: "What a course lends",
        export: export_item,
        erase: erase_item,
    },
    PrivacyHandlerDeclaration {
        code: "local_loans.loan",
        purpose: "What each person has borrowed",
        export: export_loan,
        erase: erase_loan,
    },
];

/// The columns of `item` that name a person, and whether the row goes with them.
const ITEM: &[(&str, bool)] = &[("modified_by", false)];

/// Exports the rows of `item` that name the person of a request.
fn export_item(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Loans>()?
            .held("item", ITEM, run.account)
            .await
    })
}

/// Takes the person of a request out of `item`.
fn erase_item(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Loans>()?
            .erase("item", ITEM, run.account)
            .await
    })
}

/// The columns of `loan` that name a person, and whether the row goes with them.
const LOAN: &[(&str, bool)] = &[("account_id", true)];

/// Exports the rows of `loan` that name the person of a request.
fn export_loan(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Loans>()?
            .held("loan", LOAN, run.account)
            .await
    })
}

/// Takes the person of a request out of `loan`.
fn erase_loan(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Loans>()?
            .erase("loan", LOAN, run.account)
            .await
    })
}

impl Loans {
    /// The rows of a table that name an account in one of some columns, as JSON.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn held(&self, table: &str, columns: &[(&str, bool)], account: Uuid) -> Result<Value> {
        let named: Vec<String> = columns.iter().map(|(c, _)| format!("t.\"{c}\" = $1")).collect();
        let rows: Value = sqlx::query_scalar(sql(format!(
            "select coalesce(jsonb_agg(to_jsonb(t)), '[]'::jsonb) from {} t where {}",
            self.table(table),
            named.join(" or ")
        )))
        .bind(account)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(json!({ table: rows }))
    }

    /// Deletes the rows that are of an account, and forgets it in those it only touched; answers how many there were.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase(&self, table: &str, columns: &[(&str, bool)], account: Uuid) -> Result<Value> {
        let mut tx = self.db.begin().await?;
        let (mut deleted, mut forgotten) = (0, 0);
        for (column, deletes) in columns {
            let name = self.table(table);
            let statement = if *deletes {
                format!("delete from {name} where \"{column}\" = $1")
            } else {
                format!("update {name} set \"{column}\" = null where \"{column}\" = $1")
            };
            let rows = sqlx::query(sql(statement))
                .bind(account)
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?
                .rows_affected();
            if *deletes {
                deleted += rows;
            } else {
                forgotten += rows;
            }
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(json!({ table: { "deleted": deleted, "forgotten": forgotten } }))
    }
}
