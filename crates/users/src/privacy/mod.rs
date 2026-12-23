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
// @package   kampus-users
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The personal data users keeps, how to export it and how to erase it, for the privacy module.

use kampus_common::Result;
use kampus_identity::AccountId;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{GroupId, Users, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "users.profile",
    purpose: "The name, picture, language and preferences of the person, and the system groups they are in",
    export,
    erase,
}];

/// Erases the data of the account of a request.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Users>()?
            .erase_personal_data(AccountId::from_uuid(run.account))
            .await
    })
}

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Users>()?
            .personal_data(AccountId::from_uuid(run.account))
            .await
    })
}

impl Users {
    /// Everything this module keeps about an account, as JSON by table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn personal_data(&self, account: AccountId) -> Result<Value> {
        sqlx::query_scalar(sql(format!(
            "select jsonb_build_object(
                 'profile', (select to_jsonb(p) - 'campus_id' - 'version' from {profile} p where p.account_id = $1),
                 'profile_picture', (select file_id from {picture} where account_id = $1),
                 'preference', (select coalesce(jsonb_object_agg(key, value), '{{}}'::jsonb) from {preference}
                     where account_id = $1),
                 'system_group', (select coalesce(jsonb_agg(jsonb_build_object('code', g.code, 'name', g.name,
                         'origin', m.origin, 'added_at', m.added_at) order by g.name, m.origin), '[]'::jsonb)
                     from {member} m join {group} g on g.id = m.group_id where m.account_id = $1))",
            profile = self.table("profile"),
            picture = self.table("profile_picture"),
            preference = self.table("preference"),
            member = self.table("system_group_member"),
            group = self.table("system_group"),
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Erases what this module keeps about an account: the profile with its picture, the preferences and the
    /// memberships of system groups, whose followers are told. Returns how many rows of each table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, account: AccountId) -> Result<Value> {
        let mut tx = self.db.begin().await?;
        let picture = self.detach_picture_in(&mut tx, account).await?;
        let mut report =
            serde_json::Map::from_iter([("profile_picture".to_owned(), json!(u8::from(picture)))]);
        for table in ["profile_picture", "profile", "preference"] {
            let deleted = sqlx::query(sql(format!(
                "delete from {} where account_id = $1",
                self.table(table)
            )))
            .bind(account.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            report.entry(table).or_insert_with(|| json!(deleted));
        }
        let mut groups: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "delete from {} where account_id = $1 returning group_id",
            self.table("system_group_member")
        )))
        .bind(account.as_uuid())
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        report.insert("system_group_member".to_owned(), json!(groups.len()));
        groups.sort_unstable();
        groups.dedup();
        for group in groups {
            self.members_changed_in(&mut tx, GroupId::from_uuid(group))
                .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(json!({ "erased": report }))
    }
}
