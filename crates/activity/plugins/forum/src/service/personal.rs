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

//! What the forums keep about an account, for the privacy handler.

use kampus_common::Result;
use kampus_files::FileId;
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::sql;
use crate::Forums;

impl Forums {
    /// What an account wrote, with the title of each discussion they started, up to where they read and what they
    /// follow.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn of_account(&self, account: Uuid) -> Result<Value> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let rows = sqlx::query(sql(format!(
            "select m.id, jsonb_build_object('module', d.course_module_id, 'discussion', d.id,
                    'title', case when m.number = 1 then d.title end, 'text', m.body, 'private', m.private,
                    'written_at', m.created_at, 'edited_at', m.edited_at,
                    'before', (select coalesce(jsonb_agg(jsonb_build_object('title', v.title, 'text', v.body,
                            'files', v.files, 'written_at', v.written_at) order by v.version), '[]'::jsonb)
                        from {} v where v.message_id = m.id and v.account_id = $1)) as told
             from {} m join {} d on d.id = m.discussion_id where m.account_id = $1 and m.deleted_at is null
             order by m.created_at, m.id",
            self.table("message_version"),
            self.table("message"),
            self.table("discussion")
        )))
        .bind(account)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let ids: Vec<Uuid> = rows.iter().map(|row| row.get("id")).collect();
        let mut files = self.files_among_in(&mut conn, &ids).await?;
        let messages: Vec<Value> = rows
            .iter()
            .map(|row| {
                let mut told: Value = row.get("told");
                told["files"] = json!(files.remove(&row.get("id")).unwrap_or_default());
                told
            })
            .collect();
        let read: Value = sqlx::query_scalar(sql(format!(
            "select coalesce(jsonb_agg(jsonb_build_object('module', d.course_module_id, 'discussion', d.id,
                    'until', (select max(m.created_at) from {} m where m.discussion_id = d.id
                        and m.number <= r.number and not m.private)) order by d.id), '[]'::jsonb)
             from {} r join {} d on d.id = r.discussion_id where r.account_id = $1",
            self.table("message"),
            self.table("reading"),
            self.table("discussion")
        )))
        .bind(account)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let follows: Value = sqlx::query_scalar(sql(format!(
            "select jsonb_build_object(
                 'forums', (select coalesce(jsonb_agg(jsonb_build_object('module', f.course_module_id, 'told', f.told)
                     order by f.course_module_id), '[]'::jsonb) from {} f where f.account_id = $1),
                 'discussions', (select coalesce(jsonb_agg(jsonb_build_object('discussion', f.discussion_id,
                     'follows', f.follows) order by f.discussion_id), '[]'::jsonb) from {} f where f.account_id = $1),
                 'once_a_day', coalesce((select p.daily from {} p where p.account_id = $1), false))",
            self.table("following"),
            self.table("discussion_following"),
            self.table("person")
        )))
        .bind(account)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(json!({ "messages": messages, "read": read, "follows": follows }))
    }

    /// Takes away what an account wrote and read: a message with answers leaves its place, without its text or its author,
    /// and the others go. A discussion they started stays with what others wrote in it, without its title.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn forget(&self, account: Uuid) -> Result<Value> {
        let mut tx = self.db.begin().await?;
        let (message, discussion) = (self.table("message"), self.table("discussion"));
        let touched: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {discussion} where account_id = $1 or last_by = $1
                 or id in (select discussion_id from {message} where account_id = $1 or to_account_id = $1)
             order by id for update"
        )))
        .bind(account)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let files: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "delete from {} f using {message} m where m.id = f.message_id and m.account_id = $1 returning f.file_id",
            self.table("message_file")
        )))
        .bind(account)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        for file in files {
            self.files.detach_in(&mut tx, FileId::from_uuid(file)).await?;
        }
        for change in [
            "delete from {v} v using {m} m where m.id = v.message_id and m.account_id = $1",
            "update {v} set account_id = null where account_id = $1",
            "update {m} set edited_by = null where edited_by = $1",
        ] {
            let versions = self.table("message_version");
            sqlx::query(sql(change.replace("{v}", &versions).replace("{m}", &message)))
                .bind(account)
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
        }
        let blanked = sqlx::query(sql(format!(
            "update {message} set body = '', words = '', deleted_at = coalesce(deleted_at, now()), account_id = null,
                 sent_key = null, version = version + 1 where account_id = $1"
        )))
        .bind(account)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        loop {
            let gone = sqlx::query(sql(format!(
                "delete from {message} m where m.discussion_id = any($1) and m.deleted_at is not null
                     and not exists (select 1 from {message} c where c.parent_id = m.id)
                     and (m.number > 1 or not exists (select 1 from {message} o where o.discussion_id = m.discussion_id
                         and o.id <> m.id))"
            )))
            .bind(&touched)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            if gone == 0 {
                break;
            }
        }
        for change in [
            "delete from {d} d where d.id = any($1) and not d.main
                 and not exists (select 1 from {m} m where m.discussion_id = d.id) and $2::uuid is not null",
            "update {d} set title = null, account_id = null where id = any($1) and account_id = $2",
            "update {d} d set messages = l.messages, private_messages = l.private_messages, last_at = coalesce(l.last_at, d.created_at), last_by = l.last_by
             from unnest($1::uuid[]) as t (id) cross join lateral (
                 select count(*) filter (where not m.private and (m.deleted_at is null or m.number = 1))::int as messages,
                     count(*) filter (where m.private and m.deleted_at is null)::int as private_messages,
                     max(m.created_at) filter (where not m.private and m.deleted_at is null) as last_at,
                     (array_agg(m.account_id order by m.number desc)
                         filter (where not m.private and m.deleted_at is null))[1] as last_by
                 from {m} m where m.discussion_id = t.id
             ) l where d.id = t.id and $2::uuid is not null",
        ] {
            sqlx::query(sql(change.replace("{d}", &discussion).replace("{m}", &message)))
                .bind(&touched)
                .bind(account)
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
        }
        self.forget_own_in(&mut tx, account).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(json!({ "messages": blanked }))
    }

    /// Takes away what is only about an account: what they read, how much they wrote and what they follow.
    async fn forget_own_in(&self, conn: &mut PgConnection, account: Uuid) -> Result<()> {
        for own in [
            "reading",
            "participant",
            "following",
            "discussion_following",
            "person",
            "summary_item",
        ] {
            sqlx::query(sql(format!(
                "delete from {} where account_id = $1",
                self.table(own)
            )))
            .bind(account)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(())
    }
}
