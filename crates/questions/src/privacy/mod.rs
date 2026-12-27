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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The personal data the question bank keeps, which is who wrote each version of a question. The questions stay when a
//! person goes: they belong to the course.

use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{Questions, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "questions.written",
    purpose: "The versions of the questions a person wrote",
    export,
    erase,
}];

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move { run.services.service::<Questions>()?.written_by(run.account).await })
}

/// Leaves the questions somebody wrote without their name.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Questions>()?
            .forget_writer(run.account)
            .await
    })
}

impl Questions {
    /// The versions a person wrote, by name and moment.
    async fn written_by(&self, account: Uuid) -> Result<Value> {
        let written: Value = sqlx::query_scalar(sql(format!(
            "select coalesce(jsonb_agg(jsonb_build_object('name', name, 'version', number, 'created_at', created_at)
                 order by created_at, id), '[]'::jsonb) from {} where account_id = $1",
            self.table("question_version")
        )))
        .bind(account)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(json!({ "question_version": written }))
    }

    /// Takes the name of a person from what they wrote.
    async fn forget_writer(&self, account: Uuid) -> Result<Value> {
        let left = sqlx::query(sql(format!(
            "update {} set account_id = null where account_id = $1",
            self.table("question_version")
        )))
        .bind(account)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(json!({ "anonymised": { "question_version": left.rows_affected() } }))
    }
}
