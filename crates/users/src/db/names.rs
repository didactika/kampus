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

//! The folded names of the profiles there were before they were kept: filled by the upgrade step that adds the column,
//! a chunk at a time.

use kampus_db::{ActionContext, ActionFuture};
use sqlx::{AssertSqlSafe, Row};

use crate::service::profile::search_name;

/// How many profiles are folded with each statement.
const CHUNK: i64 = 1000;

/// Folds the name of every profile.
pub fn fold_names<'c>(conn: &'c mut sqlx::PgConnection, context: &'c ActionContext) -> ActionFuture<'c> {
    Box::pin(async move {
        let table = context.table("profile");
        let mut after: Option<uuid::Uuid> = None;
        loop {
            let rows = sqlx::query(AssertSqlSafe(format!(
                "select account_id, display_name, given_name, family_name from {table}
                 where $1::uuid is null or account_id > $1 order by account_id limit $2"
            )))
            .bind(after)
            .bind(CHUNK)
            .fetch_all(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            let Some(last) = rows.last() else {
                return Ok(());
            };
            after = Some(last.get("account_id"));
            let (accounts, names): (Vec<uuid::Uuid>, Vec<String>) = rows
                .iter()
                .map(|r| {
                    let name = search_name(r.get("display_name"), r.get("given_name"), r.get("family_name"));
                    (r.get::<uuid::Uuid, _>("account_id"), name)
                })
                .unzip();
            sqlx::query(AssertSqlSafe(format!(
                "update {table} p set search_name = v.name from unnest($1::uuid[], $2::text[]) as v (account_id, name)
                 where p.account_id = v.account_id"
            )))
            .bind(&accounts)
            .bind(&names)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
    })
}
