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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a message was before each change, for whoever keeps the forum in order.

use kampus_access::Actor;
use kampus_common::{Cursor, Error, FieldError, PageRequest, Result, Timestamp};
use kampus_module::ServiceContext;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::list::named;
use super::{denied, sql};
use crate::{Forums, Version, Versions};

/// The version a page starts after.
fn before(cursor: Option<&Cursor>) -> Result<Option<i32>> {
    let wrong = || Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")]);
    cursor
        .map(|cursor| {
            cursor
                .as_bytes()
                .try_into()
                .map(i32::from_be_bytes)
                .map_err(|_| wrong())
        })
        .transpose()
}

impl Forums {
    /// Keeps a message as it is, before a change, with the names of its files, which go with the change.
    pub(super) async fn keep_version_in(&self, conn: &mut PgConnection, message: Uuid) -> Result<()> {
        let files = self.files_among_in(&mut *conn, &[message]).await?;
        let files: Vec<&str> = files
            .get(&message)
            .into_iter()
            .flatten()
            .map(|file| file.name.as_str())
            .collect();
        sqlx::query(sql(format!(
            "insert into {} (id, message_id, version, title, body, files, account_id, written_at)
             select $3, m.id, m.version, case when m.number = 1 then d.title end, m.body, $2,
                 case when m.edited_at is null then m.account_id else m.edited_by end,
                 coalesce(m.edited_at, m.created_at)
             from {} m join {} d on d.id = m.discussion_id where m.id = $1",
            self.table("message_version"),
            self.table("message"),
            self.table("discussion")
        )))
        .bind(message)
        .bind(files)
        .bind(Uuid::now_v7())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// What a message was before each change, the latest first. Needs `activity_forum.message.manage`.
    ///
    /// # Errors
    ///
    /// Those of opening the forum; `not_found` (`activity_forum.message_not_found`) for a message they do not read;
    /// `permission_denied`; and `validation` (`common.page_invalid`) for a cursor of another list.
    pub async fn versions(
        &self,
        actor: &Actor,
        message: Uuid,
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<Versions> {
        let (here, _) = self.readable(actor, message, services).await?;
        if !here.rights.manage {
            return Err(denied());
        }
        let limit = i64::from(page.limit());
        let mut rows = sqlx::query(sql(format!(
            "select version, title, body, files, account_id, written_at from {}
             where message_id = $1 and ($2::int is null or version < $2) order by version desc limit $3",
            self.table("message_version")
        )))
        .bind(message)
        .bind(before(page.after())?)
        .bind(limit + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let more = rows.len() > limit;
        rows.truncate(limit);
        let people: Vec<Uuid> = rows.iter().filter_map(|row| row.get("account_id")).collect();
        let names = self.names(people).await?;
        Ok(Versions {
            next: rows
                .last()
                .filter(|_| more)
                .map(|row| Cursor::from_bytes(row.get::<i32, _>("version").to_be_bytes().to_vec())),
            items: rows
                .iter()
                .map(|row| Version {
                    title: row.get("title"),
                    body: row.get("body"),
                    files: row.get("files"),
                    author: row
                        .get::<Option<Uuid>, _>("account_id")
                        .map(|person| named(&names, person)),
                    written_at: Timestamp::from_offset_date_time(row.get("written_at")),
                })
                .collect(),
        })
    }
}
