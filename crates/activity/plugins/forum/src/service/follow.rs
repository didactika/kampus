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

//! What each person follows of a forum: how much of it they are told of, and the discussions they follow or do not want to
//! hear of. Whoever writes in a discussion follows it from then on, unless they said they do not want to.

use std::collections::HashSet;

use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::{Error, Result};
use kampus_module::ServiceContext;
use sqlx::PgConnection;
use uuid::Uuid;

use super::here::{Here, Placed};
use super::{author, sql};
use crate::{Following, Forums, Told};

/// How much of a forum somebody is told of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Level {
    /// Of what.
    pub(super) told: Told,
    /// Whether they chose it: it is of every group they read then, and only of their own without it.
    pub(super) chosen: bool,
}

impl Level {
    /// Whether they are told of each answer in a discussion they said nothing about.
    pub(super) fn follows(self, placed: &Placed, groups: &HashSet<Uuid>) -> bool {
        let near =
            self.chosen || !placed.of_group || placed.group.is_some_and(|group| groups.contains(&group));
        near && self.told == Told::Everything
    }
}

impl Forums {
    /// What somebody chose to be told of in a forum.
    pub(super) async fn chosen(&self, module: ModuleId, me: Uuid) -> Result<Option<Told>> {
        let told: Option<String> = sqlx::query_scalar(sql(format!(
            "select told from {} where course_module_id = $1 and account_id = $2",
            self.table("following")
        )))
        .bind(module.as_uuid())
        .bind(me)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(told.as_deref().map(Told::read))
    }

    /// What somebody follows of a forum, and whether they take it once a day.
    pub(super) async fn following_in(&self, conn: &mut PgConnection, here: &Here) -> Result<Following> {
        let daily: bool = sqlx::query_scalar(sql(format!(
            "select coalesce((select daily from {} where account_id = $1), false)",
            self.table("person")
        )))
        .bind(here.my_id())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(Following {
            told: here.level.told,
            always: here.rules.always,
            daily,
        })
    }

    /// Chooses how much of a forum the actor is told of. Where everybody is told of what starts, nobody chooses less.
    ///
    /// # Errors
    ///
    /// Those of opening the forum, `permission_denied` for whoever does not act as themselves, and `conflict`
    /// (`activity_forum.always_told`) for less than what everybody is told of.
    pub async fn follow(
        &self,
        actor: &Actor,
        id: ModuleId,
        told: Told,
        services: &ServiceContext,
    ) -> Result<Following> {
        let mut here = self.here(actor, id, services).await?;
        let me = author(actor)?;
        if here.rules.always && told < Told::Started {
            return Err(Error::conflict("activity_forum.always_told"));
        }
        sqlx::query(sql(format!(
            "insert into {} (id, course_module_id, account_id, told) values ($4, $1, $2, $3)
             on conflict (course_module_id, account_id) do update set told = excluded.told",
            self.table("following")
        )))
        .bind(id.as_uuid())
        .bind(me.as_uuid())
        .bind(told.name())
        .bind(Uuid::now_v7())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        here.level = Level { told, chosen: true };
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.following_in(&mut conn, &here).await
    }

    /// Follows a discussion, or stops hearing of it whatever the actor chose for the forum.
    ///
    /// # Errors
    ///
    /// Those of opening the forum, `not_found` (`activity_forum.discussion_not_found`) for a discussion they do not read,
    /// and `permission_denied` for whoever does not act as themselves.
    pub async fn follow_discussion(
        &self,
        actor: &Actor,
        discussion: Uuid,
        follows: bool,
        services: &ServiceContext,
    ) -> Result<()> {
        let module = self.module_of(discussion).await?;
        let here = self.here(actor, module, services).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.discussion_in(&mut conn, &here, discussion).await?;
        let me = author(actor)?;
        sqlx::query(sql(format!(
            "insert into {} (id, discussion_id, account_id, follows) values ($4, $1, $2, $3)
             on conflict (discussion_id, account_id) do update set follows = excluded.follows",
            self.table("discussion_following")
        )))
        .bind(discussion)
        .bind(me.as_uuid())
        .bind(follows)
        .bind(Uuid::now_v7())
        .execute(&mut *conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Follows a discussion somebody writes in, unless they said whether they do.
    pub(super) async fn follows_own_in(
        &self,
        conn: &mut PgConnection,
        (discussion, me): (Uuid, Uuid),
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {} (id, discussion_id, account_id, follows) values ($3, $1, $2, true)
             on conflict (discussion_id, account_id) do nothing",
            self.table("discussion_following")
        )))
        .bind(discussion)
        .bind(me)
        .bind(Uuid::now_v7())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Takes what the actor is told of all the forums at once, in a summary each day, or as it happens.
    ///
    /// # Errors
    ///
    /// `permission_denied` for whoever does not act as themselves.
    pub async fn take_daily(&self, actor: &Actor, daily: bool) -> Result<()> {
        let me = author(actor)?;
        sqlx::query(sql(format!(
            "insert into {} (id, account_id, daily) values ($3, $1, $2)
             on conflict (account_id) do update set daily = excluded.daily",
            self.table("person")
        )))
        .bind(me.as_uuid())
        .bind(daily)
        .bind(Uuid::now_v7())
        .execute(self.db.pool())
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
