// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! The personal data activities keeps, the exceptions granted to a person, and how to export and erase it, for the privacy
//! module.

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{Activities, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "activities.exceptions",
    purpose: "The dates, time and attempts agreed with the person for some course modules, and why",
    export,
    erase,
}];

/// Erases the data of the account of a request.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Activities>()?
            .erase_personal_data(PrincipalId::from_uuid(run.account), run.purge)
            .await
    })
}

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Activities>()?
            .personal_data(PrincipalId::from_uuid(run.account))
            .await
    })
}

impl Activities {
    /// Forgets why each exception of an account was granted, and keeps its dates, time and attempts, which its grades were
    /// given with; with `purge`, deletes the exceptions, and who granted others or deleted course modules. Returns how
    /// many rows of each table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, account: PrincipalId, purge: bool) -> Result<Value> {
        let mut tx = self.db.begin().await?;
        let exceptions = if purge {
            "delete from {t} where account_id = $1"
        } else {
            "update {t} set reason = null where account_id = $1 and reason is not null"
        };
        let mut report = serde_json::Map::new();
        let mut statements = vec![("exception", exceptions)];
        if purge {
            statements.push((
                "exception",
                "update {t} set created_by = null where created_by = $1",
            ));
            statements.push((
                "bin_item",
                "update {t} set deleted_by = null where deleted_by = $1",
            ));
        }
        for (table, statement) in statements {
            let changed = sqlx::query(sql(statement.replace("{t}", &self.table(table))))
                .bind(account.as_uuid())
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?
                .rows_affected();
            let before = report.get(table).and_then(Value::as_u64).unwrap_or(0);
            report.insert(table.to_owned(), json!(before + changed));
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(json!({ "erased": report, "purged": purge }))
    }

    /// Everything this module keeps about an account, as JSON by table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn personal_data(&self, account: PrincipalId) -> Result<Value> {
        sqlx::query_scalar(sql(format!(
            "select jsonb_build_object(
                 'exception', (select coalesce(jsonb_agg(to_jsonb(e) - 'created_by' - 'group_id' - 'version'
                         order by e.created_at), '[]'::jsonb) from {exception} e where e.account_id = $1),
                 'deleted_module', (select coalesce(jsonb_agg(jsonb_build_object('module', b.course_module_id,
                         'at', b.deleted_at) order by b.deleted_at), '[]'::jsonb) from {bin} b where b.deleted_by = $1))",
            exception = self.table("exception"),
            bin = self.table("bin_item"),
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }
}
