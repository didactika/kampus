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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The texts every course and category is searched by, folded once for the rows that existed before the catalogue
//! searched them; from then on each change writes its own.

use kampus_common::text::fold::folded;
use kampus_db::{ActionContext, ActionFuture};
use sqlx::{AssertSqlSafe, PgConnection, Row};

/// How many rows are folded at a time.
const CHUNK: i64 = 1000;

/// Folds the texts of every course and category.
pub fn fold_texts<'c>(conn: &'c mut PgConnection, context: &'c ActionContext) -> ActionFuture<'c> {
    Box::pin(async move {
        fold_table(
            conn,
            &context.table("course"),
            "short_name, full_name, code, summary",
            &["short_name", "full_name", "code", "summary"],
        )
        .await?;
        fold_table(conn, &context.table("category"), "name, code", &["name", "code"]).await
    })
}

/// Folds the texts of the rows of one table, in chunks in order of id.
async fn fold_table(
    conn: &mut PgConnection,
    table: &str,
    columns: &str,
    texts: &[&str],
) -> kampus_common::Result<()> {
    let mut after: Option<uuid::Uuid> = None;
    loop {
        let rows = sqlx::query(AssertSqlSafe(format!(
            "select id, {columns} from {table} where $1::uuid is null or id > $1 order by id limit $2"
        )))
        .bind(after)
        .bind(CHUNK)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let Some(last) = rows.last() else {
            return Ok(());
        };
        after = Some(last.get("id"));
        let ids: Vec<uuid::Uuid> = rows.iter().map(|r| r.get("id")).collect();
        let folded: Vec<String> = rows
            .iter()
            .map(|r| {
                let values: Vec<Option<String>> = texts.iter().map(|c| r.get(*c)).collect();
                folded(values.iter().map(Option::as_deref))
            })
            .collect();
        // One statement per chunk rather than one per row.
        sqlx::query(AssertSqlSafe(format!(
            "update {table} t set search_text = v.text from unnest($1::uuid[], $2::text[]) as v(id, text)
             where t.id = v.id"
        )))
        .bind(&ids)
        .bind(&folded)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
    }
}
