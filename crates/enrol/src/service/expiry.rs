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

//! Expiry: when an enrolment reaches its end, its instance's rule says what happens, and the outcome is
//! recorded with it. Records and progress are never touched.

use kampus_access::PrincipalId;
use kampus_common::{Error, Result};
use kampus_courses::CourseId;
use sqlx::Row;

use super::bulk::BATCH;
use crate::{Enrol, EnrolmentId, Expired, ExpiryAction, InstanceId, Status, sql};

/// An enrolment `e` whose end has passed and that was not handled yet.
const ENDED: &str = "e.ends_at <= now() and e.expired_at is null and e.status = 'active'";

impl Enrol {
    /// Applies the expiry rule to every enrolment whose end has passed and that was not handled yet: it is
    /// suspended, removed, or kept without its role and without an end. Those of an instance are handled together, a
    /// batch in each transaction. One that fails is left for the next run and does not stop the others.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails, or the error of the last enrolment that failed once the others are done.
    pub async fn run_expiry(&self) -> Result<Expired> {
        let mut expired = Expired::default();
        let mut failed: Option<Error> = None;
        let mut after: Option<(uuid::Uuid, uuid::Uuid)> = None;
        loop {
            let ended: Vec<(uuid::Uuid, uuid::Uuid)> = sqlx::query_as(sql(format!(
                "select e.instance_id, e.id from {} e
                 where {ENDED} and ($1::uuid is null or (e.instance_id, e.id) > ($1, $2))
                 order by e.instance_id, e.id limit $3",
                self.table("enrolment")
            )))
            .bind(after.map(|(instance, _)| instance))
            .bind(after.map(|(_, id)| id))
            .bind(i64::try_from(BATCH).unwrap_or(i64::MAX))
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            if ended.is_empty() {
                break;
            }
            after = ended.last().copied();
            for of_instance in ended.chunk_by(|a, b| a.0 == b.0) {
                let instance = InstanceId::from_uuid(of_instance[0].0);
                let ids: Vec<uuid::Uuid> = of_instance.iter().map(|(_, id)| *id).collect();
                match self.expire(instance, &ids).await {
                    Ok(done) => expired.add(done),
                    Err(error) if self.db.ping().await.is_err() => return Err(error),
                    Err(error) => {
                        tracing::warn!(%instance, error = %error.with_causes(), "ended enrolments are handled one at a time");
                        for id in ids {
                            match self.expire(instance, &[id]).await {
                                Ok(done) => expired.add(done),
                                Err(error) => {
                                    tracing::error!(enrolment = %id, error = %error.with_causes(), "an ended enrolment could not be handled");
                                    failed = Some(error);
                                }
                            }
                        }
                    }
                }
            }
        }
        failed.map_or(Ok(expired), Err)
    }

    /// Applies the expiry rule of an instance to some of its enrolments in one transaction, with their outcomes; one that
    /// no longer has to be handled, because someone gave it more time or removed it meanwhile, is left out.
    async fn expire(
        &self,
        instance: InstanceId,
        ids: &[uuid::Uuid],
    ) -> Result<Option<(ExpiryAction, usize)>> {
        let mut tx = self.db.begin().await?;
        let due = sqlx::query(sql(format!(
            "select e.id, e.account_id, i.course_id, i.expiry_action from {} e join {} i on i.id = e.instance_id
             where e.id = any($1) and {ENDED} order by e.id for update of e skip locked",
            self.table("enrolment"),
            self.table("instance")
        )))
        .bind(ids)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let Some(first) = due.first() else {
            return Ok(None);
        };
        let action = ExpiryAction::read(first.get("expiry_action"));
        let course = CourseId::from_uuid(first.get("course_id"));
        let course = self.courses.course_in(&mut tx, course).await?;
        let ended: Vec<(EnrolmentId, PrincipalId)> = due
            .iter()
            .map(|row| {
                (
                    EnrolmentId::from_uuid(row.get("id")),
                    PrincipalId::from_uuid(row.get("account_id")),
                )
            })
            .collect();
        let ids: Vec<EnrolmentId> = ended.iter().map(|(id, _)| *id).collect();
        let raw: Vec<uuid::Uuid> = ids.iter().map(EnrolmentId::as_uuid).collect();
        sqlx::query(sql(format!(
            "insert into {} (id, enrolment_id, instance_id, account_id, action)
             select o.id, o.enrolment_id, $4, o.account_id, $5
             from unnest($1::uuid[], $2::uuid[], $3::uuid[]) as o(id, enrolment_id, account_id)",
            self.table("expiry_outcome")
        )))
        .bind(ended.iter().map(|_| uuid::Uuid::now_v7()).collect::<Vec<_>>())
        .bind(&raw)
        .bind(
            ended
                .iter()
                .map(|(_, account)| account.as_uuid())
                .collect::<Vec<_>>(),
        )
        .bind(instance.as_uuid())
        .bind(action.as_str())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if action == ExpiryAction::Remove {
            self.delete_enrolments_in(&mut tx, &course, instance, &ended)
                .await?;
        } else {
            self.revoke_grants_in(&mut tx, &ids).await?;
            let (change, status) = if action == ExpiryAction::Suspend {
                ("status = 'suspended'", Status::Suspended)
            } else {
                ("ends_at = null", Status::Active)
            };
            sqlx::query(sql(format!(
                "update {} set {change}, expired_at = now(), version = version + 1 where id = any($1)",
                self.table("enrolment")
            )))
            .bind(&raw)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            self.publish_in(
                &mut tx,
                crate::events::ENROLMENT_UPDATED,
                &course,
                &ended,
                &serde_json::json!({ "status": status }),
            )
            .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(Some((action, ended.len())))
    }
}

impl Expired {
    /// Counts what one transaction did.
    const fn add(&mut self, done: Option<(ExpiryAction, usize)>) {
        let Some((action, many)) = done else {
            return;
        };
        match action {
            ExpiryAction::Suspend => self.suspended += many,
            ExpiryAction::Remove => self.removed += many,
            ExpiryAction::KeepWithoutRole => self.kept_without_role += many,
        }
    }
}
