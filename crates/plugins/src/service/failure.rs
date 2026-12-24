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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! How plugins fail: each failure is kept some days for whoever makes the plugin, and one that fails several times in a
//! row is disabled, so it bothers nobody until somebody looks at it.

use kampus_access::Actor;
use kampus_common::{Cursor, Error, FieldError, Page, PageRequest, Result, Timestamp};
use kampus_plugin_host::engine::Failure;
use serde_json::json;
use sqlx::Row;

use super::load::{IN_A_ROW, Loaded};
use super::{about, not_found, with};
use crate::events::{DISABLED, FAILED};
use crate::{Plugins, Reason, Recorded, sql};

/// How long failures are kept, in days.
const KEPT_DAYS: i32 = 30;

impl Plugins {
    /// Writes down that a plugin failed, and disables it when it was one time too many.
    pub(super) async fn failed(&self, loaded: &Loaded, failure: &Failure) -> Result<()> {
        tracing::warn!(
            plugin = loaded.component,
            version = loaded.version,
            during = failure.during,
            kind = failure.kind.as_str(),
            detail = failure.detail,
            "a plugin failed"
        );
        let mut tx = self.0.db.begin().await?;
        sqlx::query(sql(format!(
            "insert into {} (id, plugin_id, version, during, kind, detail)
             select $1, p.id, $3, $4, $5, $6 from {} p where p.id = $2",
            self.table("failure"),
            self.table("plugin")
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(&loaded.id)
        .bind(&loaded.version)
        .bind(failure.during)
        .bind(failure.kind.as_str())
        .bind(failure.detail.replace('\0', ""))
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let stops = loaded.went_wrong() && self.stop_in(&mut tx, loaded).await?;
        if stops {
            let told = about(&loaded.id, &loaded.component, &loaded.version);
            let how = json!({ "kind": failure.kind.as_str(), "during": failure.during });
            self.tell_in(&mut tx, FAILED, None, with(told.clone(), how))
                .await?;
            let why = json!({ "reason": Reason::Failures.as_str() });
            self.tell_in(&mut tx, DISABLED, None, with(told, why)).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        if stops {
            tracing::error!(
                plugin = loaded.component,
                times = IN_A_ROW,
                "a plugin was disabled: it kept failing"
            );
            self.settle().await?;
        }
        Ok(())
    }

    /// Disables a plugin that keeps failing, unless it changed since this process loaded it.
    async fn stop_in(&self, conn: &mut sqlx::PgConnection, loaded: &Loaded) -> Result<bool> {
        let stopped = sqlx::query(sql(format!(
            "update {} set state = 'disabled', reason = $3, revision = revision + 1, changed_at = now()
             where id = $1 and state = 'enabled' and revision = $2",
            self.table("plugin")
        )))
        .bind(&loaded.id)
        .bind(loaded.revision)
        .bind(Reason::Failures.as_str())
        .execute(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(stopped.rows_affected() == 1)
    }

    /// The failures of a plugin, the last one first.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage`, `not_found` for an unknown plugin, `validation`
    /// (`common.page_invalid`) for a cursor of another list.
    pub async fn failures(
        &self,
        actor: &Actor,
        component: &str,
        page: &PageRequest,
    ) -> Result<Page<Recorded>> {
        self.require_manager(actor).await?;
        let before = page
            .after()
            .map(|cursor| uuid::Uuid::from_slice(cursor.as_bytes()))
            .transpose()
            .map_err(|_| {
                Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")])
            })?;
        let Some((id, _)) = self.state_of(component).await? else {
            return if self.native(component).is_some() {
                Ok(Page {
                    items: Vec::new(),
                    next: None,
                })
            } else {
                Err(not_found())
            };
        };
        let rows = sqlx::query(sql(format!(
            "select id, version, during, kind, detail, at from {}
             where plugin_id = $1 and ($2::uuid is null or id < $2) order by id desc limit $3",
            self.table("failure")
        )))
        .bind(&id)
        .bind(before)
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut items: Vec<Recorded> = rows
            .iter()
            .map(|r| Recorded {
                id: r.get("id"),
                version: r.get("version"),
                during: r.get("during"),
                kind: r.get("kind"),
                detail: r.get("detail"),
                at: Timestamp::from_offset_date_time(r.get("at")),
            })
            .collect();
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let more = items.len() > limit;
        items.truncate(limit);
        let next = items
            .last()
            .filter(|_| more)
            .map(|f| Cursor::from_bytes(f.id.as_bytes().to_vec()));
        Ok(Page { items, next })
    }

    /// Forgets the failures that are old; returns how many.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn purge(&self) -> Result<u64> {
        Ok(sqlx::query(sql(format!(
            "delete from {} where at < now() - make_interval(days => $1)",
            self.table("failure")
        )))
        .bind(KEPT_DAYS)
        .execute(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected())
    }
}
