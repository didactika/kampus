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

//! Enrolments: created through an instance with its capacity and opening period checked in the same
//! transaction, with the instance locked, so concurrent requests never exceed it. An enrolment owns the
//! grant of its role, and only its own grants and group memberships go with it.

use kampus_access::{Actor, GrantId, GrantPeriod, PrincipalId, RoleId, ScopeId};
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_courses::{Course, CourseId, GroupId};
use kampus_db::references::ExternalReference;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::{check_version, instant};
use crate::permissions::ENROLMENT_MANAGE;
use crate::{
    Enrol, Enrolment, EnrolmentChange, EnrolmentId, Instance, InstanceId, Method, Period, Status, sql,
};

/// The origin of the group memberships enrolment owns in courses.
pub(crate) const ORIGIN: &str = "enrol";

/// The columns of an enrolment `e` with the course of its instance `i`.
pub(super) const COLUMNS: &str = "e.id, e.instance_id, i.course_id, e.account_id, e.status, e.starts_at, e.ends_at, \
    e.created_by, e.reason, e.version";

/// An enrolment from its row.
pub(super) fn enrolment(row: &PgRow) -> Enrolment {
    Enrolment {
        id: EnrolmentId::from_uuid(row.get("id")),
        instance: InstanceId::from_uuid(row.get("instance_id")),
        course: CourseId::from_uuid(row.get("course_id")),
        account: PrincipalId::from_uuid(row.get("account_id")),
        status: Status::read(row.get::<String, _>("status").as_str()),
        starts_at: instant(row, "starts_at")
            .unwrap_or_else(|| Timestamp::from_offset_date_time(time::OffsetDateTime::UNIX_EPOCH)),
        ends_at: instant(row, "ends_at"),
        created_by: row
            .get::<Option<uuid::Uuid>, _>("created_by")
            .map(PrincipalId::from_uuid),
        reason: row.get("reason"),
        version: row.get("version"),
    }
}

/// The principal of an actor, if it acts as one.
pub(crate) const fn principal(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(p) => Some(*p),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}

impl Enrol {
    /// Enrols people through a manual instance, each one with the same rules as alone; the answer says
    /// what happened to each. Needs `enrol.enrolment.manage` in the course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` for an instance that is not manual; the
    /// error of each person is in its place of the answer.
    pub async fn enrol(
        &self,
        actor: &Actor,
        instance: InstanceId,
        accounts: &[PrincipalId],
        period: Period,
    ) -> Result<Vec<(PrincipalId, Result<EnrolmentId>)>> {
        let stored = self.instance(instance).await?;
        let scope = self.courses.course(stored.course).await?.scope;
        self.access.require(actor, ENROLMENT_MANAGE, scope).await?;
        if stored.method != Method::Manual {
            return Err(Error::validation(
                "enrol.method_not_manual",
                vec![FieldError::new("instance", "manual")],
            ));
        }
        let mut report = Vec::with_capacity(accounts.len());
        for account in accounts {
            let result = self
                .create_enrolment(&stored, *account, period, principal(actor))
                .await;
            report.push((*account, result));
        }
        Ok(report)
    }

    /// An enrolment.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown enrolment.
    pub async fn enrolment(&self, id: EnrolmentId) -> Result<Enrolment> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.read_enrolment_in(&mut conn, id, false).await
    }

    /// Changes the status, period or reason of an enrolment: suspending it takes its role away until it
    /// is active again, and a new end moves the end of its role. Needs `enrol.enrolment.manage`.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` for an end before the start,
    /// `precondition_failed` when it changed since it was read.
    pub async fn update_enrolment(
        &self,
        actor: &Actor,
        id: EnrolmentId,
        change: EnrolmentChange,
        expected_version: Option<i32>,
    ) -> Result<Enrolment> {
        let mut tx = self.db.begin().await?;
        let (locked, course) = self.managed_in(&mut tx, actor, id).await?;
        check_version(expected_version, locked.version, "enrol.enrolment_changed")?;
        let starts_at = change.starts_at.unwrap_or(locked.starts_at);
        if change.ends_at.is_some_and(|e| e <= starts_at) {
            return Err(Error::validation(
                "enrol.enrolment_invalid",
                vec![FieldError::new("ends_at", "after_starts_at")],
            ));
        }
        let instance = self.read_instance_in(&mut tx, locked.instance, false).await?;
        sqlx::query(sql(format!(
            "update {} set status = $2, starts_at = $3, ends_at = $4, reason = $5, expired_at = null,
             version = version + 1 where id = $1",
            self.table("enrolment")
        )))
        .bind(id.as_uuid())
        .bind(change.status.as_str())
        .bind(starts_at.as_offset_date_time())
        .bind(change.ends_at.map(|e| e.as_offset_date_time()))
        .bind(
            change
                .reason
                .map(|r| r.trim().to_owned())
                .filter(|r| !r.is_empty()),
        )
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.revoke_grants_in(&mut tx, &[id]).await?;
        if change.status == Status::Active && instance.enabled {
            let given = [(id, (locked.account, starts_at, change.ends_at))];
            self.grant_in(&mut tx, instance.role, course.scope, &given)
                .await?;
        }
        let updated = self.read_enrolment_in(&mut tx, id, false).await?;
        self.publish_in(
            &mut tx,
            crate::events::ENROLMENT_UPDATED,
            &course,
            &[(id, updated.account)],
            &serde_json::json!({ "status": updated.status }),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(updated)
    }

    /// Removes an enrolment with its grants and the group memberships it brought; records and progress
    /// stay. One that a system group gives is removed by leaving the group. Needs
    /// `enrol.enrolment.manage`.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `conflict` (`enrol.enrolment_linked`) for an enrolment
    /// a system group gives, `precondition_failed` when it changed since it was read.
    pub async fn remove_enrolment(
        &self,
        actor: &Actor,
        id: EnrolmentId,
        expected_version: Option<i32>,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let (stored, course) = self.managed_in(&mut tx, actor, id).await?;
        check_version(expected_version, stored.version, "enrol.enrolment_changed")?;
        if self
            .read_instance_in(&mut tx, stored.instance, false)
            .await?
            .method
            == Method::SystemGroup
        {
            return Err(Error::conflict("enrol.enrolment_linked"));
        }
        self.delete_enrolment_in(&mut tx, &course, &stored).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// An enrolment held for a change, with its course, once the actor may manage it.
    async fn managed_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        id: EnrolmentId,
    ) -> Result<(Enrolment, Course)> {
        let stored = self.read_enrolment_in(&mut *conn, id, true).await?;
        let course = self.courses.course_in(&mut *conn, stored.course).await?;
        self.access
            .require_in(conn, actor, ENROLMENT_MANAGE, course.scope)
            .await?;
        Ok((stored, course))
    }

    /// Creates an enrolment through an instance after its checks, with its grant.
    pub(crate) async fn create_enrolment(
        &self,
        instance: &Instance,
        account: PrincipalId,
        period: Period,
        created_by: Option<PrincipalId>,
    ) -> Result<EnrolmentId> {
        self.create_enrolment_with(instance, account, period, created_by, None)
            .await
    }

    /// Creates an enrolment, with the identifier a system gives it when one is given, in one transaction.
    pub(crate) async fn create_enrolment_with(
        &self,
        instance: &Instance,
        account: PrincipalId,
        period: Period,
        created_by: Option<PrincipalId>,
        reference: Option<(ScopeId, &ExternalReference)>,
    ) -> Result<EnrolmentId> {
        let mut tx = self.db.begin().await?;
        let id = self
            .create_enrolment_in(&mut tx, instance.id, account, period, created_by)
            .await?;
        if let Some((campus, reference)) = reference {
            self.enrolment_references()
                .set_in(&mut tx, campus.as_uuid(), id.as_uuid(), reference)
                .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(id)
    }

    /// Creates an enrolment in the caller's transaction, which holds the instance until it ends. Everything is read on
    /// its connection: a transaction that waits for a second one while many enrol at once starves the pool.
    pub(crate) async fn create_enrolment_in(
        &self,
        conn: &mut PgConnection,
        instance: InstanceId,
        account: PrincipalId,
        period: Period,
        created_by: Option<PrincipalId>,
    ) -> Result<EnrolmentId> {
        let instance = self.read_instance_in(&mut *conn, instance, true).await?;
        let course = self.courses.course_in(&mut *conn, instance.course).await?;
        if !self.in_campus(&mut *conn, account, course.campus).await? {
            return Err(Error::validation(
                "enrol.account_invalid",
                vec![FieldError::new("account", "campus")],
            ));
        }
        let checks = sqlx::query(sql(format!(
            "select ($2::timestamptz is null or $2 <= now()) and ($3::timestamptz is null or now() < $3) as open,
                 case when $4 then (select count(*) from {} where instance_id = $1) else 0 end as taken",
            self.table("enrolment")
        )))
        .bind(instance.id.as_uuid())
        .bind(instance.open_from.map(|t| t.as_offset_date_time()))
        .bind(instance.open_until.map(|t| t.as_offset_date_time()))
        .bind(instance.capacity.is_some())
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if !instance.enabled || !checks.get::<bool, _>("open") {
            return Err(Error::conflict("enrol.instance_closed"));
        }
        if instance
            .capacity
            .is_some_and(|c| checks.get::<i64, _>("taken") >= i64::from(c))
        {
            return Err(Error::conflict("enrol.instance_full"));
        }
        let starts_at = period.starts_at.unwrap_or_else(|| self.now());
        let ends_at = match (period.ends_at, instance.default_days) {
            (Some(end), _) => Some(end),
            (None, Some(days)) => Some(Timestamp::from_offset_date_time(
                starts_at.as_offset_date_time() + time::Duration::days(i64::from(days)),
            )),
            (None, None) => None,
        };
        if ends_at.is_some_and(|e| e <= starts_at) {
            return Err(Error::validation(
                "enrol.enrolment_invalid",
                vec![FieldError::new("ends_at", "after_starts_at")],
            ));
        }
        let id = EnrolmentId::generate();
        sqlx::query(sql(format!(
            "insert into {} (id, instance_id, account_id, starts_at, ends_at, created_by) values ($1, $2, $3, $4, $5, $6)",
            self.table("enrolment")
        )))
        .bind(id.as_uuid())
        .bind(instance.id.as_uuid())
        .bind(account.as_uuid())
        .bind(starts_at.as_offset_date_time())
        .bind(ends_at.map(|e| e.as_offset_date_time()))
        .bind(created_by.map(|c| c.as_uuid()))
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)
        .map_err(|e| {
            if e.code() == "db.unique_violation" {
                Error::conflict("enrol.already_enrolled")
            } else {
                e
            }
        })?;
        self.grant_in(
            &mut *conn,
            instance.role,
            course.scope,
            &[(id, (account, starts_at, ends_at))],
        )
        .await?;
        self.publish_in(
            conn,
            crate::events::ENROLMENT_CREATED,
            &course,
            &[(id, account)],
            &serde_json::json!({ "instance": instance.id }),
        )
        .await?;
        Ok(id)
    }

    /// Deletes an enrolment in the caller's transaction, with its grants and the group memberships its instance owns for
    /// the person.
    pub(crate) async fn delete_enrolment_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        stored: &Enrolment,
    ) -> Result<()> {
        self.revoke_grants_in(&mut *conn, &[stored.id]).await?;
        sqlx::query(sql(format!(
            "delete from {} where id = $1",
            self.table("enrolment")
        )))
        .bind(stored.id.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.release_memberships_in(&mut *conn, stored.instance, Some(stored.account))
            .await?;
        self.publish_in(
            conn,
            crate::events::ENROLMENT_REMOVED,
            course,
            &[(stored.id, stored.account)],
            &serde_json::json!({}),
        )
        .await
    }

    /// Grants a role in the course to the person of each enrolment for its period, owned by the enrolment.
    pub(crate) async fn grant_in(
        &self,
        conn: &mut PgConnection,
        role: RoleId,
        scope: ScopeId,
        enrolments: &[(EnrolmentId, GrantPeriod)],
    ) -> Result<()> {
        let periods: Vec<GrantPeriod> = enrolments.iter().map(|(_, period)| *period).collect();
        let grants = self
            .access
            .grant_many_for_module_in(&mut *conn, crate::module::NAME, role, scope, &periods)
            .await?;
        sqlx::query(sql(format!(
            "insert into {} (enrolment_id, grant_id) select * from unnest($1::uuid[], $2::uuid[])",
            self.table("enrolment_grant")
        )))
        .bind(enrolments.iter().map(|(id, _)| id.as_uuid()).collect::<Vec<_>>())
        .bind(grants.iter().map(GrantId::as_uuid).collect::<Vec<_>>())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Removes the grants some enrolments own.
    pub(crate) async fn revoke_grants_in(
        &self,
        conn: &mut PgConnection,
        enrolments: &[EnrolmentId],
    ) -> Result<()> {
        let grants: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "delete from {} where enrolment_id = any($1) returning grant_id",
            self.table("enrolment_grant")
        )))
        .bind(enrolments.iter().map(EnrolmentId::as_uuid).collect::<Vec<_>>())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let grants: Vec<GrantId> = grants.into_iter().map(GrantId::from_uuid).collect();
        self.access
            .revoke_many_for_module_in(conn, crate::module::NAME, &grants)
            .await
    }

    /// The enrolments of an instance that give its role, or would if it were enabled, held for a change: those active
    /// that did not end keeping their participation without it.
    pub(crate) async fn giving_role_in(
        &self,
        conn: &mut PgConnection,
        instance: InstanceId,
    ) -> Result<Vec<(EnrolmentId, GrantPeriod)>> {
        let rows = sqlx::query(sql(format!(
            "select id, account_id, starts_at, ends_at from {} where instance_id = $1 and status = 'active'
             and expired_at is null order by id for update",
            self.table("enrolment")
        )))
        .bind(instance.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|row| {
                let period = (
                    PrincipalId::from_uuid(row.get("account_id")),
                    instant(row, "starts_at").unwrap_or_else(|| self.now()),
                    instant(row, "ends_at"),
                );
                (EnrolmentId::from_uuid(row.get("id")), period)
            })
            .collect())
    }

    /// Takes back the group memberships an instance owns, for one account or all, and removes from the course those no
    /// other instance owns.
    pub(crate) async fn release_memberships_in(
        &self,
        conn: &mut PgConnection,
        instance: InstanceId,
        account: Option<PrincipalId>,
    ) -> Result<()> {
        let rows = sqlx::query(sql(format!(
            "with released as (
                 delete from {t} where instance_id = $1 and ($2::uuid is null or account_id = $2)
                 returning group_id, account_id
             ) select r.group_id, r.account_id from released r where not exists (
                 select 1 from {t} o where o.group_id = r.group_id and o.account_id = r.account_id
                     and o.instance_id <> $1)",
            t = self.table("enrolment_group_member")
        )))
        .bind(instance.as_uuid())
        .bind(account.map(|a| a.as_uuid()))
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if rows.is_empty() {
            return Ok(());
        }
        let members: Vec<(GroupId, PrincipalId)> = rows
            .iter()
            .map(|r| {
                (
                    GroupId::from_uuid(r.get("group_id")),
                    PrincipalId::from_uuid(r.get("account_id")),
                )
            })
            .collect();
        self.courses
            .remove_module_members_in(conn, ORIGIN, &members)
            .await
    }

    /// Puts an enrolled person in a group of the course, owned by the instance, in the transaction that enrols them.
    pub(crate) async fn join_group_in(
        &self,
        conn: &mut PgConnection,
        instance: InstanceId,
        group: GroupId,
        account: PrincipalId,
    ) -> Result<()> {
        self.courses
            .add_module_member_in(&mut *conn, ORIGIN, group, account)
            .await?;
        sqlx::query(sql(format!(
            "insert into {} (instance_id, group_id, account_id) values ($1, $2, $3) on conflict do nothing",
            self.table("enrolment_group_member")
        )))
        .bind(instance.as_uuid())
        .bind(group.as_uuid())
        .bind(account.as_uuid())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Whether an account belongs to a campus.
    async fn in_campus(
        &self,
        conn: &mut PgConnection,
        account: PrincipalId,
        campus: ScopeId,
    ) -> Result<bool> {
        match self.access.principal_campus_in(conn, account).await {
            Ok(of) => Ok(of == campus),
            Err(e) if e.kind() == kampus_common::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Reads an enrolment, locked for a change when `lock`.
    pub(crate) async fn read_enrolment_in(
        &self,
        conn: &mut PgConnection,
        id: EnrolmentId,
        lock: bool,
    ) -> Result<Enrolment> {
        let lock = if lock { " for update of e" } else { "" };
        let row = sqlx::query(sql(format!(
            "select {COLUMNS} from {} e join {} i on i.id = e.instance_id where e.id = $1{lock}",
            self.table("enrolment"),
            self.table("instance")
        )))
        .bind(id.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("enrol.enrolment_not_found"))?;
        Ok(enrolment(&row))
    }
}

impl Enrol {
    /// Publishes an event about each of some enrolments of a course in the transaction of their change, with what they
    /// share besides the enrolment, the course and the person.
    pub(crate) async fn publish_in(
        &self,
        conn: &mut PgConnection,
        code: &str,
        course: &Course,
        enrolments: &[(EnrolmentId, PrincipalId)],
        extra: &serde_json::Value,
    ) -> Result<()> {
        let events = enrolments
            .iter()
            .map(|(enrolment, account)| {
                let mut payload =
                    serde_json::json!({ "enrolment": enrolment, "course": course.id, "account": account });
                if let (Some(target), Some(more)) = (payload.as_object_mut(), extra.as_object()) {
                    target.extend(more.clone());
                }
                let mut event = kampus_events::Publish::new(code, Some(enrolment.as_uuid()), payload);
                event.scope = Some(course.scope.as_uuid());
                event.campus = Some(course.campus.as_uuid());
                event.summary = Some(format!("{code} {enrolment}"));
                event
            })
            .collect();
        kampus_events::Events::new(self.db.clone())
            .publish_many_in(conn, events)
            .await
            .map(drop)
    }
}
