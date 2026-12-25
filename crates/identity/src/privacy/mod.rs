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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The personal data identity keeps and how to export it, for the privacy module. Secrets are never exported, not even
//! as the hashes they are kept as.

use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{AccountId, Identity, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "identity.account",
    purpose: "Who the person is for the campus, how they sign in and from where",
    export,
    erase,
}];

/// Leaves the account for the end: it becomes a tombstone, without any of this data, once every other part of the
/// request is erased.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        if run.purge {
            Ok(json!({ "purged": {} }))
        } else {
            Ok(json!({ "erased": "with the account, once the other parts are" }))
        }
    })
}

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Identity>()?
            .personal_data(AccountId::from_uuid(run.account))
            .await
    })
}

impl Identity {
    /// Everything identity keeps about an account but its secrets, as JSON by table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn personal_data(&self, account: AccountId) -> Result<Value> {
        let rows = |table: &str, owner: &str, columns: &[&str], order: &str| {
            let fields: Vec<String> = columns.iter().map(|c| format!("'{c}', t.\"{c}\"")).collect();
            format!(
                "'{table}', (select coalesce(jsonb_agg(jsonb_build_object({}) order by t.\"{order}\"), '[]'::jsonb)
                     from {} t where t.\"{owner}\" = $1)",
                fields.join(", "),
                self.table(table)
            )
        };
        let parts = [
            rows(
                "account",
                "id",
                &[
                    "username",
                    "email",
                    "pending_email",
                    "email_verified_at",
                    "status",
                    "status_reason",
                    "created_at",
                    "last_sign_in_at",
                    "last_seen_at",
                ],
                "id",
            ),
            rows(
                "account_transition",
                "account_id",
                &["to_status", "reason", "at"],
                "at",
            ),
            rows(
                "account_reference",
                "record_id",
                &["system", "identifier", "created_at"],
                "system",
            ),
            rows(
                "session",
                "account_id",
                &["created_at", "last_seen_at", "client", "address"],
                "created_at",
            ),
            rows(
                "sign_in_attempt",
                "account_id",
                &["at", "outcome", "address"],
                "at",
            ),
            rows(
                "external_identity",
                "account_id",
                &["subject", "email_at_link", "linked_at", "last_used_at"],
                "linked_at",
            ),
            rows(
                "second_factor",
                "account_id",
                &["kind", "label", "created_at", "last_used_at"],
                "created_at",
            ),
            rows(
                "api_token",
                "account_id",
                &[
                    "name",
                    "prefix",
                    "created_at",
                    "expires_at",
                    "last_used_at",
                    "revoked_at",
                ],
                "created_at",
            ),
        ];
        sqlx::query_scalar(sql(format!("select jsonb_build_object({})", parts.join(", "))))
            .bind(account.as_uuid())
            .fetch_one(self.db.pool())
            .await
            .map_err(kampus_db::classify)
    }
}
