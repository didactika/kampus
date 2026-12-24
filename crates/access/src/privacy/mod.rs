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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! The personal data access keeps, the roles of a person, and how to export and erase it, for the privacy module.

use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{Access, PrincipalId, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "access.roles",
    purpose: "The roles the person holds and where, and what they changed in the access of others",
    export,
    erase,
}];

/// Erases the data of the account of a request.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Access>()?
            .erase_personal_data(PrincipalId::from_uuid(run.account), run.purge)
            .await
    })
}

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Access>()?
            .personal_data(PrincipalId::from_uuid(run.account))
            .await
    })
}

impl Access {
    /// Deletes the times an account looked at the campus as another role. Its roles tell in what capacity it did what the
    /// records keep, so they stay, useless once the account is a tombstone, until `purge` deletes them and forgets who
    /// granted others and changed roles. Returns how many rows of each table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, account: PrincipalId, purge: bool) -> Result<Value> {
        let mut statements = vec![("view_as_session", "delete from {t} where principal_id = $1")];
        if purge {
            statements.push(("grant", "delete from {t} where principal_id = $1"));
            statements.push(("change", "update {t} set actor = null where actor = $1"));
        }
        let mut tx = self.db.begin().await?;
        let mut report = serde_json::Map::new();
        for (table, statement) in statements {
            let changed = sqlx::query(sql(statement.replace("{t}", &self.table(table))))
                .bind(account.as_uuid())
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?
                .rows_affected();
            report.insert(table.to_owned(), json!(changed));
        }
        if purge {
            sqlx::query(sql(format!(
                "update {} set granted_by = null where granted_by = $1",
                self.table("grant")
            )))
            .bind(account.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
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
                 'grant', (select coalesce(jsonb_agg(jsonb_build_object('role', r.short_name, 'scope', g.scope_id,
                         'scope_kind', s.kind, 'origin', coalesce(g.origin_module, g.origin), 'from', g.valid_from,
                         'until', g.valid_until) order by g.valid_from), '[]'::jsonb)
                     from {grant} g join {role} r on r.id = g.role_id join {scope} s on s.id = g.scope_id
                     where g.principal_id = $1),
                 'view_as_session', (select coalesce(jsonb_agg(jsonb_build_object('role', r.short_name,
                         'scope', v.scope_id, 'from', v.started_at, 'until', coalesce(v.ended_at, v.expires_at)) order by v.started_at),
                         '[]'::jsonb) from {view_as} v join {role} r on r.id = v.role_id where v.principal_id = $1),
                 'change', (select coalesce(jsonb_agg(jsonb_build_object('entity', c.entity, 'at', c.at)
                         order by c.at), '[]'::jsonb) from {change} c where c.actor = $1))",
            grant = self.table("grant"),
            role = self.table("role"),
            scope = self.table("scope"),
            view_as = self.table("view_as_session"),
            change = self.table("change"),
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }
}
