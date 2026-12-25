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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What waits in an anonymous survey. A response comes in with those of other people and never alone: whoever read the
//! survey before and after one more, and knows who has just answered, would know whose it is.
//!
//! It is marked while it waits, without its moment, and so is the participation of whoever has something waiting, which
//! is how several responses of one person do not pass for those of several. Both marks go at once.

use kampus_activities::{ModuleId, Opened};
use kampus_common::{Clock, Result, SystemClock};
use sqlx::PgConnection;

use super::{FEWEST, sql};
use crate::Surveys;
use crate::module::NAME;

impl Surveys {
    /// Whether a survey is anonymous. Once nobody may answer it any more, what still waited comes in.
    pub(super) async fn settled(&self, opened: &Opened) -> Result<bool> {
        let id = opened.module.id;
        let anonymous = self.anonymous(id).await?;
        let over = anonymous
            && self
                .activities
                .closed_to_everybody(&opened.module, SystemClock.now())
                .await?;
        if over {
            let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
            let left = self.waiting_in(&mut conn, id).await?;
            drop(conn);
            if left > 0 {
                let mut tx = self.db.begin().await?;
                self.one_by_one_in(&mut tx, id).await?;
                self.let_in(&mut tx, id, true).await?;
                tx.commit().await.map_err(kampus_db::classify)?;
            }
        }
        Ok(anonymous)
    }

    /// How many responses of a survey wait.
    pub(super) async fn waiting_in(&self, conn: &mut PgConnection, id: ModuleId) -> Result<i64> {
        sqlx::query_scalar(sql(format!(
            "select count(*) from {} where course_module_id = $1 and waiting",
            self.table("response")
        )))
        .bind(id.as_uuid())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Waits for the other responses of an anonymous survey that are being kept, so that each counts those before it: of
    /// three sent at once, the last one lets them in. It is held until the transaction ends, so it is asked for last.
    pub(super) async fn one_by_one_in(&self, conn: &mut PgConnection, id: ModuleId) -> Result<()> {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("{NAME}.{id}.waiting"))
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// Lets in all that waits when it is of enough people; or, once the survey is over, when there are others it comes in
    /// with. With too few in all, it goes on waiting.
    pub(super) async fn let_in(&self, conn: &mut PgConnection, id: ModuleId, over: bool) -> Result<()> {
        sqlx::query(sql(format!(
            "with now as (
                select (select count(*) from {participation} where course_module_id = $1 and waiting) >= $2
                    or ($3 and exists (select 1 from {response} where course_module_id = $1 and not waiting)) as come
             ),
             people as (
                update {participation} set waiting = false
                where course_module_id = $1 and waiting and (select come from now)
             )
             update {response} set waiting = false
             where course_module_id = $1 and waiting and (select come from now)",
            participation = self.table("participation"),
            response = self.table("response"),
        )))
        .bind(id.as_uuid())
        .bind(FEWEST)
        .bind(over)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
