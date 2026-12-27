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

//! What each person has read: of a discussion, one number, up to which nothing is left. It moves on with what was shown to
//! them, never back, and stops before the first message they were not shown.

use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::Result;
use kampus_module::ServiceContext;
use serde::Deserialize;
use sqlx::PgConnection;
use uuid::Uuid;

use super::list::{Kept, READ_BY};
use super::sql;
use crate::Forums;

/// What of a discussion was shown to somebody.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Through {
    /// The first message shown after the one that starts the discussion; all from its start without it.
    #[serde(default)]
    pub from: Option<Uuid>,
    /// The last one shown; all to its end without it.
    #[serde(default)]
    pub through: Option<Uuid>,
}

impl Forums {
    /// Notes that somebody read what was shown to them of a discussion. Whoever sees it as another role notes nothing.
    ///
    /// # Errors
    ///
    /// Those of opening the forum, and `not_found` (`activity_forum.discussion_not_found`) for one they do not read.
    pub async fn read(
        &self,
        actor: &Actor,
        discussion: Uuid,
        shown: Through,
        services: &ServiceContext,
    ) -> Result<()> {
        let module = self.module_of(discussion).await?;
        let here = self.here(actor, module, services).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let of = self.discussion_in(&mut conn, &here, discussion).await?;
        let Some(me) = here.my_id() else {
            return Ok(());
        };
        let place = "select e.thread, e.number from {t} e where e.id = {id} and e.discussion_id = $1";
        let end = |id: &str| place.replace("{t}", &self.table("message")).replace("{id}", id);
        let left: Option<i32> = sqlx::query_scalar(sql(format!(
            "select m.number from {} m
             where m.discussion_id = $1 and m.number > $4 and (m.number > 1 or $5) and m.deleted_at is null
                 and m.account_id is distinct from $2 and {READ_BY}
                 and ($6 or coalesce((m.thread, m.number) < ({}), false)
                     or coalesce((m.thread, m.number) > ({}), false))
             order by m.number limit 1",
            self.table("message"),
            end("$7"),
            end("$8"),
        )))
        .bind(of.id)
        .bind(me)
        .bind(here.reads_private)
        .bind(of.read)
        .bind(of.placed.main)
        .bind(of.waits)
        .bind(shown.from)
        .bind(shown.through)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let number = left.map_or(of.last_number, |left| left - 1);
        self.has_read_in(&mut conn, (&of, me), number).await
    }

    /// Notes up to which message of a discussion somebody has read, unless they had read further.
    async fn has_read_in(&self, conn: &mut PgConnection, (of, me): (&Kept, Uuid), number: i32) -> Result<()> {
        if number <= of.read {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "insert into {} as r (id, discussion_id, account_id, number) values ($4, $1, $2, $3)
             on conflict (discussion_id, account_id) do update set number = greatest(r.number, excluded.number)",
            self.table("reading")
        )))
        .bind(of.id)
        .bind(me)
        .bind(number)
        .bind(Uuid::now_v7())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Notes that whoever writes a message has read it, when they had read all before it.
    pub(super) async fn reads_own_in(
        &self,
        conn: &mut PgConnection,
        (discussion, me): (Uuid, Uuid),
        number: i32,
    ) -> Result<()> {
        let reading = self.table("reading");
        let noted = if number == 1 {
            sqlx::query(sql(format!(
                "insert into {reading} (discussion_id, account_id, number, id) values ($1, $2, $3, $4)
                 on conflict (discussion_id, account_id) do nothing"
            )))
        } else {
            sqlx::query(sql(format!(
                "update {reading} set number = $3 where discussion_id = $1 and account_id = $2 and number = $3 - 1"
            )))
        };
        let noted = noted.bind(discussion).bind(me).bind(number);
        let noted = if number == 1 {
            noted.bind(Uuid::now_v7())
        } else {
            noted
        };
        noted.execute(conn).await.map(drop).map_err(kampus_db::classify)
    }

    /// Notes that somebody has read everything of a forum, in one statement however much there is, which gives its rows
    /// their ids: how many there are is known when it ends. What waits for their answer goes on as something they have not
    /// read.
    ///
    /// # Errors
    ///
    /// Those of opening the forum.
    pub async fn read_all(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<()> {
        let here = self.here(actor, id, services).await?;
        let Some(me) = here.my_id() else {
            return Ok(());
        };
        let groups: Vec<Uuid> = here.groups.iter().copied().collect();
        let kept = self.discussions_sql(&here, "and d.last_number > coalesce(r.number, 0)");
        sqlx::query(sql(format!(
            "insert into {} as r (id, discussion_id, account_id, number)
             select gen_random_uuid(), k.id, $2, case when k.waits then 1 else k.last_number end from ({kept}) as k
             on conflict (discussion_id, account_id) do update set number = greatest(r.number, excluded.number)",
            self.table("reading")
        )))
        .bind(id.as_uuid())
        .bind(me)
        .bind(here.reads_private)
        .bind(here.every_group())
        .bind(&groups)
        .bind(here.answers_first())
        .execute(self.db.pool())
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
