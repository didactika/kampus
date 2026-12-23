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
// @package   kampus-files
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! The personal data files keeps, who uploaded each file, and how to export and erase it, for the privacy module. The files
//! themselves belong to the record that owns them, and the module of that record answers for them.

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{Files, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "files.uploads",
    purpose: "The files the person uploaded and the room they take",
    export,
    erase,
}];

/// Erases the data of the account of a request.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Files>()?
            .erase_personal_data(PrincipalId::from_uuid(run.account), run.purge)
            .await
    })
}

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Files>()?
            .personal_data(PrincipalId::from_uuid(run.account))
            .await
    })
}

impl Files {
    /// Deletes the uploads of an account in progress and its files nobody attached. The attached ones stay with the records
    /// that own them, pointing to the tombstone of the account until `purge` forgets who uploaded them. Returns how many
    /// of each.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, account: PrincipalId, purge: bool) -> Result<Value> {
        let uploads = sqlx::query(sql(format!(
            "delete from {} where uploader = $1",
            self.table("upload")
        )))
        .bind(account.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        let drafts: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where uploader = $1 and not attached order by id",
            self.table("file")
        )))
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut files = 0_u64;
        for draft in drafts {
            files += u64::from(self.remove_unattached(draft).await?);
        }
        if purge {
            let mut tx = self.db.begin().await?;
            for statement in [
                format!(
                    "update {} set uploader = null where uploader = $1",
                    self.table("file")
                ),
                format!(
                    "delete from {} where principal_id = $1",
                    self.table("principal_quota")
                ),
            ] {
                sqlx::query(sql(statement))
                    .bind(account.as_uuid())
                    .execute(&mut *tx)
                    .await
                    .map_err(kampus_db::classify)?;
            }
            tx.commit().await.map_err(kampus_db::classify)?;
        }
        Ok(json!({ "erased": { "upload": uploads, "file": files }, "purged": purge }))
    }

    /// Everything this module keeps about an account, as JSON by table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn personal_data(&self, account: PrincipalId) -> Result<Value> {
        sqlx::query_scalar(sql(format!(
            "select jsonb_build_object(
                 'file', (select coalesce(jsonb_agg(jsonb_build_object('id', f.id, 'name', f.name,
                         'area', f.area_code, 'media_type', f.media_type, 'size', f.size, 'created_at', f.created_at)
                         order by f.created_at), '[]'::jsonb) from {file} f where f.uploader = $1),
                 'upload', (select coalesce(jsonb_agg(jsonb_build_object('name', u.name, 'area', u.area_code,
                         'created_at', u.created_at) order by u.created_at), '[]'::jsonb)
                     from {upload} u where u.uploader = $1 and u.file_id is null),
                 'quota', (select to_jsonb(q) - 'principal_id' from {quota} q where q.principal_id = $1))",
            file = self.table("file"),
            upload = self.table("upload"),
            quota = self.table("principal_quota"),
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }
}
