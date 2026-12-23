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
// @package   kampus-enrol
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The personal data enrolment keeps and how to export and erase it, for the privacy module.

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{Enrol, EnrolmentId, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "enrol.enrolments",
    purpose: "The courses the person takes or took part in, and how they asked to join them",
    export,
    erase,
}];

/// The tables that keep something about a person.
const TABLES: &[&str] = &["enrolment", "request", "expiry_outcome", "self_attempt"];

/// Deletes what the person wrote to join and the attempts with keys, with the address they came from. The enrolments
/// are part of the academic record: they stay pointing to the tombstone of the account until they are purged.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Enrol>()?
            .erase_personal_data(PrincipalId::from_uuid(run.account), run.purge)
            .await
    })
}

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Enrol>()?
            .personal_data(PrincipalId::from_uuid(run.account))
            .await
    })
}

impl Enrol {
    /// Deletes what an account wrote to join courses and its attempts with keys; with `purge`, also its enrolments with
    /// their grants, its requests and the outcomes of its enrolments that ended. Returns how many rows of each table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, account: PrincipalId, purge: bool) -> Result<Value> {
        let mut tx = self.db.begin().await?;
        let mut deleted = serde_json::Map::new();
        if purge {
            let enrolments: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
                "select id from {} where account_id = $1 order by id for update",
                self.table("enrolment")
            )))
            .bind(account.as_uuid())
            .fetch_all(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            for id in &enrolments {
                let stored = self
                    .read_enrolment_in(&mut tx, EnrolmentId::from_uuid(*id), false)
                    .await?;
                let course = self.courses.course_in(&mut tx, stored.course).await?;
                self.delete_enrolment_in(&mut tx, &course, &stored).await?;
            }
            deleted.insert("enrolment".to_owned(), json!(enrolments.len()));
        }
        let gone: &[&str] = if purge {
            &["request", "expiry_outcome", "self_attempt"]
        } else {
            &["self_attempt"]
        };
        for table in gone {
            let rows = sqlx::query(sql(format!(
                "delete from {} where account_id = $1",
                self.table(table)
            )))
            .bind(account.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            deleted.insert((*table).to_owned(), json!(rows));
        }
        let emptied = sqlx::query(sql(format!(
            "update {} set message = null where account_id = $1 and message is not null",
            self.table("request")
        )))
        .bind(account.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(json!({ "deleted": deleted, "messages": emptied }))
    }

    /// Everything this module keeps about an account, as JSON by table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn personal_data(&self, account: PrincipalId) -> Result<Value> {
        let mut data = serde_json::Map::new();
        for table in TABLES {
            let rows: Value = sqlx::query_scalar(sql(format!(
                "select coalesce(jsonb_agg(to_jsonb(t)), '[]'::jsonb) from {} t where t.account_id = $1",
                self.table(table)
            )))
            .bind(account.as_uuid())
            .fetch_one(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            data.insert((*table).to_owned(), rows);
        }
        Ok(json!(data))
    }
}
