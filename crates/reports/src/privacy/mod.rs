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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The personal data reports keeps, which is what each person took to a file and the
//! reports they have sent or are sent, for the privacy module.

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_files::Files;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{Reports, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "reports.exports",
    purpose: "The reports a person took to a file, for a week, and those they have sent or are sent",
    export,
    erase,
}];

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Reports>()?
            .personal_data(PrincipalId::from_uuid(run.account))
            .await
    })
}

/// Removes the data of the account of a request, with its files.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        let files = run.services.service::<Files>()?;
        let reports = run.services.service::<Reports>()?;
        let person = PrincipalId::from_uuid(run.account);
        let sent = reports.send_nothing_of(person).await?;
        let gone = reports.remove_exports_of(person, &files).await?;
        Ok(json!({ "erased": { "export": gone, "schedule": sent } }))
    })
}

impl Reports {
    /// What a person took to a file, has sent and is sent, as JSON.
    async fn personal_data(&self, account: PrincipalId) -> Result<Value> {
        let rows: Value = sqlx::query_scalar(sql(format!(
            "select coalesce(jsonb_agg(jsonb_build_object('report', report, 'choices', choices, 'state', state,
                 'created_at', created_at) order by created_at), '[]'::jsonb) from {} where requested_by = $1",
            self.table("export")
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let sent: Value = sqlx::query_scalar(sql(format!(
            "select coalesce(jsonb_agg(jsonb_build_object('report', s.report, 'choices', s.choices, 'every', s.every,
                 'arranged', s.owner_id = $1, 'created_at', s.created_at) order by s.created_at), '[]'::jsonb)
             from {} s where s.owner_id = $1
                 or exists (select 1 from {} r where r.schedule_id = s.id and r.account_id = $1)",
            self.table("schedule"),
            self.table("schedule_reader")
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(json!({ "export": rows, "schedule": sent }))
    }

    /// Removes what a person has sent, and them from what others have sent; returns how many.
    async fn send_nothing_of(&self, account: PrincipalId) -> Result<i64> {
        sqlx::query_scalar(sql(format!(
            "with no_more as (delete from {} where owner_id = $1 returning id),
                  left_out as (delete from {} where account_id = $1 returning schedule_id)
             select (select count(*) from no_more) + (select count(*) from left_out)",
            self.table("schedule"),
            self.table("schedule_reader")
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }
}
