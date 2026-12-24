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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A role given by hand to who already holds it: the grant there is stays, with the period of the new one, and one
//! that ended gives way.

use std::sync::Arc;

use kampus_common::{Error, FieldError, FixedClock, Result, Timestamp};
use serde_json::json;
use sqlx::{PgConnection, Row};

use crate::events::GRANT_UPDATED;
use crate::service::history::Told;
use crate::{Access, GrantId, PrincipalId, RoleId, ScopeId, sql};

/// The microseconds of an instant, as the database keeps it.
fn stored(instant: Timestamp) -> i128 {
    instant.as_offset_date_time().unix_timestamp_nanos() / 1_000
}

impl Access {
    /// The manual grant a principal has of a role in a scope, with the period asked for, whose start stays when it is
    /// absent; `None` when there is none, and when the one there was had ended, which is gone. Changing its period is
    /// recorded and told, and refused when nobody could manage access in the campus until it starts or once it ends.
    pub(super) async fn renew_grant_in(
        &self,
        conn: &mut PgConnection,
        by: Option<PrincipalId>,
        role: RoleId,
        scope: ScopeId,
        to: PrincipalId,
        (from, until): (Option<Timestamp>, Option<Timestamp>),
    ) -> Result<Option<GrantId>> {
        let Some(row) = sqlx::query(sql(format!(
            "select id, valid_from, valid_until from {} where role_id = $1 and scope_id = $2 and principal_id = $3
                 and origin = 'manual' for update",
            self.table("grant")
        )))
        .bind(role.as_uuid())
        .bind(scope.as_uuid())
        .bind(to.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        else {
            return Ok(None);
        };
        let grant = GrantId::from_uuid(row.get("id"));
        let ends = row
            .get::<Option<time::OffsetDateTime>, _>("valid_until")
            .map(Timestamp::from_offset_date_time);
        if ends.is_some_and(|ends| ends <= self.now()) {
            sqlx::query(sql(format!("delete from {} where id = $1", self.table("grant"))))
                .bind(grant.as_uuid())
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
            return Ok(None);
        }
        let starts = Timestamp::from_offset_date_time(row.get("valid_from"));
        let from = from.unwrap_or(starts);
        if ends.map(stored) == until.map(stored) && stored(starts) == stored(from) {
            return Ok(Some(grant));
        }
        if until.is_some_and(|until| until <= from) {
            return Err(Error::validation(
                "access.grant_period",
                vec![FieldError::new("until", "after_from")],
            ));
        }
        let mut managed = Vec::new();
        for instant in [Some(self.now()), until].into_iter().flatten() {
            let then = Self::new(self.db.clone(), Arc::new(FixedClock::new(instant)));
            let campuses = then.managed_from(&mut *conn, &[scope]).await?;
            managed.push((then, campuses));
        }
        sqlx::query(sql(format!(
            "update {} set valid_from = $2, valid_until = $3 where id = $1",
            self.table("grant")
        )))
        .bind(grant.as_uuid())
        .bind(from.as_offset_date_time())
        .bind(until.map(|u| u.as_offset_date_time()))
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        for (then, campuses) in &managed {
            then.ensure_still_managed(&mut *conn, campuses).await?;
        }
        let whose = |from: Timestamp, until: Option<Timestamp>| json!({ "role": role, "scope": scope, "principal": to, "valid_from": from, "valid_until": until });
        self.record(
            &mut *conn,
            by,
            "grant",
            &grant.to_string(),
            Some(whose(starts, ends)),
            Some(whose(from, until)),
        )
        .await?;
        let told = Told {
            code: GRANT_UPDATED,
            scope,
            actor: by,
            object: grant.as_uuid(),
            payload: json!({
                "grant": grant, "role": role, "scope": scope, "principal": to, "module": null,
                "valid_from": from, "valid_until": until,
                "before": { "valid_from": starts, "valid_until": ends },
            }),
        };
        self.tell(&mut *conn, told).await?;
        Ok(Some(grant))
    }
}
