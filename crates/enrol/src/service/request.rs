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
// @package   kampus-enrol
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Requests to join: they wait for someone with `enrol.request.decide`; approving one creates the
//! enrolment, and every decision is kept with who made it.

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, Result};
use kampus_courses::{CourseId, GroupId};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::enrolment::principal;
use super::instant;
use crate::permissions::REQUEST_DECIDE;
use crate::{Enrol, Instance, InstanceId, Period, Request, RequestId, RequestState, sql};

/// A request from its row.
fn request(row: &PgRow) -> Request {
    Request {
        id: RequestId::from_uuid(row.get("id")),
        instance: InstanceId::from_uuid(row.get("instance_id")),
        account: PrincipalId::from_uuid(row.get("account_id")),
        message: row.get("message"),
        group: row
            .get::<Option<uuid::Uuid>, _>("group_id")
            .map(GroupId::from_uuid),
        state: RequestState::read(row.get::<String, _>("state").as_str()),
        reason: row.get("reason"),
        created_at: instant(row, "created_at").unwrap_or_else(|| {
            kampus_common::Timestamp::from_offset_date_time(time::OffsetDateTime::UNIX_EPOCH)
        }),
    }
}

impl Enrol {
    /// The requests of a course that wait for a decision with the names their people show, oldest first.
    ///
    /// # Errors
    ///
    /// As [`Enrol::pending_requests`].
    pub async fn named_requests(&self, actor: &Actor, course: CourseId) -> Result<Vec<crate::NamedRequest>> {
        let requests = self.pending_requests(actor, course).await?;
        let ids: Vec<_> = requests.iter().map(|r| r.account).collect();
        let names = self.users.names(&ids).await?;
        Ok(requests
            .into_iter()
            .map(|request| crate::NamedRequest {
                name: names.get(&request.account).cloned().unwrap_or_default(),
                request,
            })
            .collect())
    }

    /// The requests of a course that wait for a decision, oldest first; needs `enrol.request.decide`.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission.
    pub async fn pending_requests(&self, actor: &Actor, course: CourseId) -> Result<Vec<Request>> {
        let scope = self.courses.course(course).await?.scope;
        self.access
            .require_while_frozen(actor, REQUEST_DECIDE, scope)
            .await?;
        let rows = sqlx::query(sql(format!(
            "select r.id, r.instance_id, r.account_id, r.message, r.group_id, r.state, r.reason, r.created_at
             from {} r join {} i on i.id = r.instance_id where i.course_id = $1 and r.state = 'pending'
             order by r.created_at, r.id",
            self.table("request"),
            self.table("instance")
        )))
        .bind(course.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(request).collect())
    }

    /// Approves or rejects a request; approving creates the enrolment, with the group of the key given.
    /// Needs `enrol.request.decide` in the course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `conflict` (`enrol.request_decided`) for a request that
    /// does not wait any more, and the errors of enrolling.
    pub async fn decide_request(
        &self,
        actor: &Actor,
        id: RequestId,
        approve: bool,
        reason: Option<&str>,
    ) -> Result<Request> {
        let mut tx = self.db.begin().await?;
        let stored = self.request_in(&mut tx, id, true).await?;
        let instance = self.read_instance_in(&mut tx, stored.instance, false).await?;
        let scope = self.courses.course_in(&mut tx, instance.course).await?.scope;
        self.access
            .require_in(&mut tx, actor, REQUEST_DECIDE, scope)
            .await?;
        if stored.state != RequestState::Pending {
            return Err(Error::conflict("enrol.request_decided"));
        }
        if approve {
            self.create_enrolment_in(
                &mut tx,
                instance.id,
                stored.account,
                Period::default(),
                principal(actor),
            )
            .await?;
            if let Some(group) = stored.group {
                self.join_group_in(&mut tx, instance.id, group, stored.account)
                    .await?;
            }
        }
        sqlx::query(sql(format!(
            "update {} set state = $2, decided_by = $3, decided_at = now(), reason = $4 where id = $1",
            self.table("request")
        )))
        .bind(id.as_uuid())
        .bind(if approve { "approved" } else { "rejected" })
        .bind(principal(actor).map(|p| p.as_uuid()))
        .bind(reason.map(str::trim).filter(|r| !r.is_empty()))
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.publish_request_in(
            &mut tx,
            crate::events::REQUEST_DECIDED,
            &instance,
            (id, stored.account),
            Some(approve),
        )
        .await?;
        let decided = self.request_in(&mut tx, id, false).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(decided)
    }

    /// Publishes an event about a request to join in the transaction of its change, with the decision when there is one.
    pub(super) async fn publish_request_in(
        &self,
        conn: &mut PgConnection,
        code: &str,
        instance: &Instance,
        (request, account): (RequestId, PrincipalId),
        approved: Option<bool>,
    ) -> Result<()> {
        let course = self.courses.course_in(&mut *conn, instance.course).await?;
        let mut payload = serde_json::json!({ "request": request, "course": course.id, "account": account });
        if let Some(approved) = approved {
            payload["approved"] = approved.into();
        }
        let mut event = kampus_events::Publish::new(code, Some(request.as_uuid()), payload);
        event.scope = Some(course.scope.as_uuid());
        event.campus = Some(course.campus.as_uuid());
        event.summary = Some(format!("{code} {request}"));
        kampus_events::Events::new(self.db.clone())
            .publish_in(conn, event)
            .await
            .map(drop)
    }

    /// Withdraws the actor's own request while it waits.
    ///
    /// # Errors
    ///
    /// `not_found` for a request of someone else, `conflict` for one already decided.
    pub async fn withdraw_request(&self, actor: &Actor, id: RequestId) -> Result<()> {
        let stored = self.request(id).await?;
        if principal(actor) != Some(stored.account) {
            return Err(Error::not_found("enrol.request_not_found"));
        }
        let changed = sqlx::query(sql(format!(
            "update {} set state = 'withdrawn', decided_at = now() where id = $1 and state = 'pending'",
            self.table("request")
        )))
        .bind(id.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if changed == 0 {
            return Err(Error::conflict("enrol.request_decided"));
        }
        Ok(())
    }

    /// A request.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown request.
    pub async fn request(&self, id: RequestId) -> Result<Request> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.request_in(&mut conn, id, false).await
    }

    /// Reads a request, held for a change when `lock`.
    async fn request_in(&self, conn: &mut PgConnection, id: RequestId, lock: bool) -> Result<Request> {
        let lock = if lock { " for update" } else { "" };
        sqlx::query(sql(format!(
            "select id, instance_id, account_id, message, group_id, state, reason, created_at from {} where id = $1{lock}",
            self.table("request")
        )))
        .bind(id.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .map(|row| request(&row))
        .ok_or_else(|| Error::not_found("enrol.request_not_found"))
    }
}
