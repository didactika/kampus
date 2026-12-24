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

//! System group instances derive their enrolments from the group: a sync adds the members who are not
//! enrolled and removes the enrolments of those who left, a batch at a time, and touches nothing else.

use std::collections::BTreeSet;

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, ErrorKind, Result};
use sqlx::{PgConnection, Row};

use super::bulk::BATCH;
use crate::permissions::INSTANCE_MANAGE;
use crate::{Enrol, Instance, InstanceId, Method, Period, Synced, sql};

impl Enrol {
    /// Brings the enrolments of a system group instance in step with its group; needs
    /// `enrol.instance.manage` in the course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` for an instance of another method.
    pub async fn sync_instance(&self, actor: &Actor, id: InstanceId) -> Result<Synced> {
        let stored = self.instance(id).await?;
        let scope = self.courses.course(stored.course).await?.scope;
        self.access.require(actor, INSTANCE_MANAGE, scope).await?;
        self.sync(id).await
    }

    /// Brings every system group instance in step with its group, for the scheduled run. One that fails does not stop
    /// the others.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails, or the error of the last instance that failed once the others are done.
    pub async fn sync_all(&self) -> Result<Synced> {
        self.sync_where("$1::uuid is null", None).await
    }

    /// Brings in step every instance that follows a system group, when its members changed.
    ///
    /// # Errors
    ///
    /// As [`Enrol::sync_all`].
    pub async fn sync_group(&self, group: kampus_users::GroupId) -> Result<Synced> {
        self.sync_where("system_group_id = $1", Some(group.as_uuid()))
            .await
    }

    /// Queues the sync of an instance in the transaction that adds or changes it, when it follows a group and is
    /// enabled: the people of a large group enter in a job, and the request does not wait for them.
    pub(super) async fn queue_sync_in(&self, conn: &mut PgConnection, instance: &Instance) -> Result<()> {
        if instance.source.is_none() || !instance.enabled {
            return Ok(());
        }
        kampus_tasks::Tasks::new(self.db.clone())
            .enqueue_in(
                conn,
                crate::jobs::SYNC_INSTANCE,
                &serde_json::json!({ "instance": instance.id }),
                None,
            )
            .await
            .map(drop)
    }

    /// Brings in step the instance of a queued sync; one deleted since has nothing to do.
    pub(crate) async fn sync_queued(&self, id: InstanceId) -> Result<Synced> {
        match self.instance(id).await {
            Ok(_) => self.sync(id).await,
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Synced::default()),
            Err(e) => Err(e),
        }
    }

    /// Syncs the instances whose link meets a condition.
    async fn sync_where(&self, condition: &str, group: Option<uuid::Uuid>) -> Result<Synced> {
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select instance_id from {} where {condition} order by instance_id",
            self.table("linked_group")
        )))
        .bind(group)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut total = Synced::default();
        let mut failed: Option<Error> = None;
        for id in ids {
            match self.sync(InstanceId::from_uuid(id)).await {
                Ok(synced) => {
                    total.added += synced.added;
                    total.removed += synced.removed;
                    total.skipped += synced.skipped;
                }
                Err(error) => {
                    tracing::error!(instance = %id, %error, "an instance could not be brought in step with its group");
                    failed = Some(error);
                }
            }
        }
        failed.map_or(Ok(total), Err)
    }

    /// Syncs one instance: who left goes out first, which makes room, and one member who cannot be enrolled does not keep
    /// the others out.
    async fn sync(&self, id: InstanceId) -> Result<Synced> {
        let instance = self.instance(id).await?;
        let Some(source) = instance.source.filter(|_| instance.method == Method::SystemGroup) else {
            return Err(Error::validation(
                "enrol.method_not_system_group",
                vec![kampus_common::FieldError::new("instance", "system_group")],
            ));
        };
        let members: BTreeSet<PrincipalId> = self.users.member_accounts(source).await?.into_iter().collect();
        let rows = sqlx::query(sql(format!(
            "select e.id, e.account_id from {} e where e.instance_id = $1",
            self.table("enrolment")
        )))
        .bind(id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let (enrolled, left): (Vec<_>, Vec<_>) = rows
            .iter()
            .map(|row| {
                let enrolment = crate::EnrolmentId::from_uuid(row.get("id"));
                (PrincipalId::from_uuid(row.get("account_id")), enrolment)
            })
            .partition(|(account, _)| members.contains(account));
        let left: Vec<crate::EnrolmentId> = left.into_iter().map(|(_, enrolment)| enrolment).collect();
        let mut synced = Synced {
            removed: self.delete_enrolments(&instance, &left).await?,
            ..Synced::default()
        };
        let enrolled: BTreeSet<PrincipalId> = enrolled.into_iter().map(|(account, _)| account).collect();
        let missing: Vec<PrincipalId> = members.difference(&enrolled).copied().collect();
        let mut failed: Option<Error> = None;
        'entering: for batch in missing.chunks(BATCH) {
            let before = synced;
            for answer in self
                .create_enrolments(instance.id, batch, Period::default(), None)
                .await
            {
                match answer {
                    Ok(_) => synced.added += 1,
                    Err(e) if matches!(e.code(), "enrol.account_invalid" | "enrol.already_enrolled") => {
                        synced.skipped += 1;
                    }
                    Err(e) if matches!(e.code(), "enrol.instance_full" | "enrol.instance_closed") => {
                        break 'entering;
                    }
                    Err(e) => failed = Some(e),
                }
            }
            if synced == before {
                break;
            }
        }
        failed.map_or(Ok(synced), Err)
    }
}
