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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! The personal data customise keeps, the pages a person arranged and the values that name them, and how to export and
//! erase it, for the privacy module.

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{Customise, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "customise.pages",
    purpose: "The pages the person arranged for themselves, and where the campus names them in its customisation",
    export,
    erase,
}];

/// Erases the data of the account of a request.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Customise>()?
            .erase_personal_data(PrincipalId::from_uuid(run.account), run.purge)
            .await
    })
}

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Customise>()?
            .personal_data(PrincipalId::from_uuid(run.account))
            .await
    })
}

impl Customise {
    /// Deletes the pages an account arranged for itself with the history of them, the values of custom fields that name it
    /// and its place in the audiences of page templates. What it customised for others is the history of the campus: it
    /// points to the tombstone of the account until `purge` forgets who did it. Returns how many rows of each table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, account: PrincipalId, purge: bool) -> Result<Value> {
        let mut tx = self.db.begin().await?;
        let own: Vec<uuid::Uuid> = self
            .owners
            .scopes_of_in(&mut tx, &[account])
            .await?
            .iter()
            .map(kampus_access::ScopeId::as_uuid)
            .collect();
        let mut report = serde_json::Map::new();
        for table in ["layout", "change", "package_import"] {
            let deleted = sqlx::query(sql(format!(
                "delete from {} where scope_id = any($1)",
                self.table(table)
            )))
            .bind(&own)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            report.insert(table.to_owned(), json!(deleted));
        }
        for (table, column) in [
            ("field_value", "account_id"),
            ("page_template_account", "principal_id"),
        ] {
            let deleted = sqlx::query(sql(format!(
                "delete from {} where {column} = $1",
                self.table(table)
            )))
            .bind(account.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            report.insert(table.to_owned(), json!(deleted));
        }
        if purge {
            for (table, column) in [
                ("change", "actor"),
                ("package_import", "actor"),
                ("page_template", "created_by"),
            ] {
                sqlx::query(sql(format!(
                    "update {} set {column} = null where {column} = $1",
                    self.table(table)
                )))
                .bind(account.as_uuid())
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
            }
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
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let own: Vec<uuid::Uuid> = self
            .owners
            .scopes_of_in(&mut conn, &[account])
            .await?
            .iter()
            .map(kampus_access::ScopeId::as_uuid)
            .collect();
        sqlx::query_scalar(sql(format!(
            "select jsonb_build_object(
                 'layout', (select coalesce(jsonb_agg(jsonb_build_object('page', l.page_kind_code, 'widgets',
                         (select coalesce(jsonb_agg(to_jsonb(p) - 'id' - 'layout_id' order by p.id), '[]'::jsonb)
                             from {placement} p where p.layout_id = l.id)) order by l.page_kind_code), '[]'::jsonb)
                     from {layout} l where l.scope_id = any($2)),
                 'field_value', (select coalesce(jsonb_agg(jsonb_build_object('field', f.name, 'kind', f.kind_code)
                         order by f.name), '[]'::jsonb)
                     from {value} v join {field} f on f.id = v.field_id where v.account_id = $1),
                 'page_template', (select coalesce(jsonb_agg(t.labels order by t.code), '[]'::jsonb)
                     from {audience} a join {template} t on t.id = a.template_id where a.principal_id = $1),
                 'rule', (select coalesce(jsonb_agg(jsonb_build_object('name', r.name, 'created_at', r.created_at)
                         order by r.created_at), '[]'::jsonb) from {rule} r where r.owner = $1),
                 'change', (select coalesce(jsonb_agg(jsonb_build_object('kind', c.kind, 'object', c.object, 'at', c.at)
                         order by c.at), '[]'::jsonb) from {change} c where c.actor = $1))",
            placement = self.table("placement"),
            layout = self.table("layout"),
            value = self.table("field_value"),
            field = self.table("field"),
            audience = self.table("page_template_account"),
            template = self.table("page_template"),
            rule = self.table("rule"),
            change = self.table("change"),
        )))
        .bind(account.as_uuid())
        .bind(&own)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)
    }
}
