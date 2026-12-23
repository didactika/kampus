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

use kampus_common::{Error, Result};
use sqlx::Row;

use crate::{Enrol, EnrolmentId, Expired, ExpiryAction, sql};

/// How many ended enrolments are read at once.
const BATCH: i64 = 200;

/// An enrolment `e` whose end has passed and that was not handled yet.
const ENDED: &str = "e.ends_at <= now() and e.expired_at is null and e.status = 'active'";

impl Enrol {
    /// Applies the expiry rule to every enrolment whose end has passed and that was not handled yet: it is
    /// suspended, removed, or kept without its role and without an end. One that fails is left for the next run and
    /// does not stop the others.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails, or the error of the last enrolment that failed once the others are done.
    pub async fn run_expiry(&self) -> Result<Expired> {
        let mut expired = Expired::default();
        let mut failed: Option<Error> = None;
        let mut after: Option<uuid::Uuid> = None;
        loop {
            let ended: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
                "select e.id from {} e where {ENDED} and ($1::uuid is null or e.id > $1) order by e.id limit $2",
                self.table("enrolment")
            )))
            .bind(after)
            .bind(BATCH)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            if ended.is_empty() {
                break;
            }
            after = ended.last().copied();
            for id in ended {
                match self.expire(EnrolmentId::from_uuid(id)).await {
                    Ok(Some(ExpiryAction::Suspend)) => expired.suspended += 1,
                    Ok(Some(ExpiryAction::KeepWithoutRole)) => expired.kept_without_role += 1,
                    Ok(Some(ExpiryAction::Remove)) => expired.removed += 1,
                    Ok(None) => {}
                    Err(error) => {
                        tracing::error!(enrolment = %id, %error, "an ended enrolment could not be handled");
                        failed = Some(error);
                    }
                }
            }
        }
        failed.map_or(Ok(expired), Err)
    }

    /// Applies the expiry rule to one enrolment in one transaction, with its outcome; none when it no longer has to be,
    /// because someone gave it more time or removed it meanwhile.
    async fn expire(&self, id: EnrolmentId) -> Result<Option<ExpiryAction>> {
        let mut tx = self.db.begin().await?;
        let due: Option<String> = sqlx::query_scalar(sql(format!(
            "select i.expiry_action from {} e join {} i on i.id = e.instance_id
             where e.id = $1 and {ENDED} for update of e skip locked",
            self.table("enrolment"),
            self.table("instance")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let Some(action) = due.map(|action| ExpiryAction::read(&action)) else {
            return Ok(None);
        };
        let stored = self.read_enrolment_in(&mut tx, id, false).await?;
        let course = self.courses.course_in(&mut tx, stored.course).await?;
        sqlx::query(sql(format!(
            "insert into {} (id, enrolment_id, instance_id, account_id, action) values ($1, $2, $3, $4, $5)",
            self.table("expiry_outcome")
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(id.as_uuid())
        .bind(stored.instance.as_uuid())
        .bind(stored.account.as_uuid())
        .bind(action.as_str())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if action == ExpiryAction::Remove {
            self.delete_enrolment_in(&mut tx, &course, &stored).await?;
        } else {
            self.revoke_grants_in(&mut tx, &[id]).await?;
            let change = if action == ExpiryAction::Suspend {
                "status = 'suspended', expired_at = now()"
            } else {
                "ends_at = null, expired_at = now()"
            };
            let status: String = sqlx::query(sql(format!(
                "update {} set {change}, version = version + 1 where id = $1 returning status",
                self.table("enrolment")
            )))
            .bind(id.as_uuid())
            .fetch_one(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .get("status");
            self.publish_in(
                &mut tx,
                crate::events::ENROLMENT_UPDATED,
                &course,
                &[(id, stored.account)],
                &serde_json::json!({ "status": status }),
            )
            .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(Some(action))
    }
}
