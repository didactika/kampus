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
//! The personal data courses keeps, who is in its groups and who owns its courses, and how to export and erase it, for the
//! privacy module.

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{Courses, sql};

/// The handlers of this module.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "courses.groups",
    purpose: "The groups of courses the person is in, the courses they own, the marks they put on their courses and the searches they saved for others",
    export,
    erase,
}];

/// Erases the data of the account of a request.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Courses>()?
            .erase_personal_data(PrincipalId::from_uuid(run.account), run.purge)
            .await
    })
}

/// Exports the data of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Courses>()?
            .personal_data(PrincipalId::from_uuid(run.account))
            .await
    })
}

impl Courses {
    /// Takes an account out of its groups and forgets its ownership of courses and its marks on them; `purge` forgets who saved each search.
    /// Returns how many rows of each table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, account: PrincipalId, purge: bool) -> Result<Value> {
        let mut statements = vec![
            ("course_owner", "delete from {t} where account_id = $1"),
            ("group_member", "delete from {t} where account_id = $1"),
            ("course_mark", "delete from {t} where account_id = $1"),
        ];
        if purge {
            statements.push((
                "saved_search",
                "update {t} set created_by = null where created_by = $1",
            ));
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
                 'group_member', (select coalesce(jsonb_agg(jsonb_build_object('group', g.name, 'course', c.full_name,
                         'origin', m.origin, 'added_at', m.added_at) order by c.full_name, g.name, m.origin),
                         '[]'::jsonb)
                     from {member} m join {group} g on g.id = m.group_id join {course} c on c.id = g.course_id
                     where m.account_id = $1),
                 'course_owner', (select coalesce(jsonb_agg(jsonb_build_object('course', c.full_name,
                         'since', o.since) order by o.since), '[]'::jsonb)
                     from {owner} o join {course} c on c.id = o.course_id where o.account_id = $1),
                 'course_mark', (select coalesce(jsonb_agg(jsonb_build_object('course', c.full_name,
                         'starred', m.starred, 'put_away', m.put_away) order by c.full_name), '[]'::jsonb)
                     from {mark} m join {course} c on c.id = m.course_id where m.account_id = $1),
                 'saved_search', (select coalesce(jsonb_agg(jsonb_build_object('code', s.code, 'labels', s.labels,
                         'created_at', s.created_at) order by s.created_at), '[]'::jsonb)
                     from {search} s where s.created_by = $1))",
            member = self.table("group_member"),
            group = self.table("group"),
            course = self.table("course"),
            owner = self.table("course_owner"),
            mark = self.table("course_mark"),
            search = self.table("saved_search"),
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }
}
