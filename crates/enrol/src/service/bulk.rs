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

//! People who enter or leave a way in together, in a number of queries that does not grow with how many they are. Each
//! one is checked, answered, told and audited as if they came alone; the instance is locked once for all of them.

use std::collections::HashSet;

use kampus_access::{GrantPeriod, PrincipalId};
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_courses::Course;
use sqlx::{PgConnection, Row};

use crate::{Enrol, EnrolmentId, Instance, InstanceId, Period, sql};

/// How many people enter or leave in one transaction: enough to make thousands quick, and few enough to let others
/// use the instance in between.
pub(super) const BATCH: usize = 500;

/// What happened to each person of a batch, in their order.
type Answers = Vec<Result<EnrolmentId>>;

impl Enrol {
    /// Enrols people through an instance, a batch in each transaction, and tells what happened to each in their order.
    /// A batch that fails for a reason none of its people gives is tried again one person at a time, so that nobody
    /// answers for another, unless it failed because the database is out of reach.
    pub(super) async fn create_enrolments(
        &self,
        instance: InstanceId,
        accounts: &[PrincipalId],
        period: Period,
        created_by: Option<PrincipalId>,
    ) -> Answers {
        let mut answers = Vec::with_capacity(accounts.len());
        for batch in accounts.chunks(BATCH) {
            match self.create_batch(instance, batch, period, created_by).await {
                Ok(of_batch) => answers.extend(of_batch),
                Err(e) if self.db.ping().await.is_err() => {
                    tracing::error!(%instance, error = %e.with_causes(), "a batch of people could not be enrolled");
                    answers.extend(batch.iter().map(|_| Err(Error::unavailable(e.code()))));
                }
                Err(e) => {
                    tracing::warn!(%instance, error = %e.with_causes(), "people are enrolled one at a time");
                    for account in batch {
                        let alone = self
                            .create_batch(instance, std::slice::from_ref(account), period, created_by)
                            .await;
                        answers.push(alone.and_then(only));
                    }
                }
            }
        }
        answers
    }

    /// Enrols the people of a batch in one transaction.
    async fn create_batch(
        &self,
        instance: InstanceId,
        accounts: &[PrincipalId],
        period: Period,
        created_by: Option<PrincipalId>,
    ) -> Result<Answers> {
        let mut tx = self.db.begin().await?;
        let answers = self
            .create_enrolments_in(&mut tx, instance, accounts, period, created_by)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(answers)
    }

    /// Creates the enrolment of a person in the caller's transaction, as [`Enrol::create_enrolments_in`].
    pub(crate) async fn create_enrolment_in(
        &self,
        conn: &mut PgConnection,
        instance: InstanceId,
        account: PrincipalId,
        period: Period,
        created_by: Option<PrincipalId>,
    ) -> Result<EnrolmentId> {
        self.create_enrolments_in(conn, instance, &[account], period, created_by)
            .await
            .and_then(only)
    }

    /// Creates the enrolments of some people through an instance, each with its grant, in the caller's transaction,
    /// which holds the instance until it ends; tells what happened to each in their order. Everything is read on its
    /// connection: a transaction that waits for a second one while many enrol at once starves the pool.
    async fn create_enrolments_in(
        &self,
        conn: &mut PgConnection,
        instance: InstanceId,
        accounts: &[PrincipalId],
        period: Period,
        created_by: Option<PrincipalId>,
    ) -> Result<Answers> {
        let instance = self.read_instance_in(&mut *conn, instance, true).await?;
        let course = self.courses.course_in(&mut *conn, instance.course).await?;
        let campuses = self.access.campuses_of_in(&mut *conn, accounts).await?;
        let mut door = self.door_in(&mut *conn, &instance, accounts).await?;
        let starts_at = period.starts_at.unwrap_or_else(|| self.now());
        let ends_at = match (period.ends_at, instance.default_days) {
            (Some(end), _) => Some(end),
            (None, Some(days)) => Some(Timestamp::from_offset_date_time(
                starts_at.as_offset_date_time() + time::Duration::days(i64::from(days)),
            )),
            (None, None) => None,
        };
        let mut entering: Vec<(EnrolmentId, GrantPeriod)> = Vec::new();
        let mut answers: Answers = Vec::with_capacity(accounts.len());
        for account in accounts {
            let answer = if campuses.get(account) != Some(&course.campus) {
                Err(Error::validation(
                    "enrol.account_invalid",
                    vec![FieldError::new("account", "campus")],
                ))
            } else if !door.open {
                Err(Error::conflict("enrol.instance_closed"))
            } else if door.room == Some(0) {
                Err(Error::conflict("enrol.instance_full"))
            } else if ends_at.is_some_and(|end| end <= starts_at) {
                Err(Error::validation(
                    "enrol.enrolment_invalid",
                    vec![FieldError::new("ends_at", "after_starts_at")],
                ))
            } else if door.enrolled.insert(*account) {
                door.room = door.room.map(|room| room - 1);
                let id = EnrolmentId::generate();
                entering.push((id, (*account, starts_at, ends_at)));
                Ok(id)
            } else {
                Err(already_enrolled())
            };
            answers.push(answer);
        }
        self.insert_in(conn, &instance, &course, &entering, created_by)
            .await?;
        Ok(answers)
    }

    /// What decides who enters an instance the caller holds, read after everyone else let it go.
    async fn door_in(
        &self,
        conn: &mut PgConnection,
        instance: &Instance,
        accounts: &[PrincipalId],
    ) -> Result<Door> {
        let row = sqlx::query(sql(format!(
            "select ($2::timestamptz is null or $2 <= now()) and ($3::timestamptz is null or now() < $3) as open,
                 case when $4 then (select count(*) from {e} where instance_id = $1) else 0 end as taken,
                 array(select account_id from {e} where instance_id = $1 and account_id = any($5)) as enrolled",
            e = self.table("enrolment")
        )))
        .bind(instance.id.as_uuid())
        .bind(instance.open_from.map(|t| t.as_offset_date_time()))
        .bind(instance.open_until.map(|t| t.as_offset_date_time()))
        .bind(instance.capacity.is_some())
        .bind(accounts.iter().map(PrincipalId::as_uuid).collect::<Vec<_>>())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        let taken: i64 = row.get("taken");
        Ok(Door {
            open: instance.enabled && row.get::<bool, _>("open"),
            room: instance.capacity.map(|c| (i64::from(c) - taken).max(0)),
            enrolled: row
                .get::<Vec<uuid::Uuid>, _>("enrolled")
                .into_iter()
                .map(PrincipalId::from_uuid)
                .collect(),
        })
    }

    /// Writes the enrolments of people who may enter, with their grants, and tells each one.
    async fn insert_in(
        &self,
        conn: &mut PgConnection,
        instance: &Instance,
        course: &Course,
        entering: &[(EnrolmentId, GrantPeriod)],
        created_by: Option<PrincipalId>,
    ) -> Result<()> {
        let Some((_, (_, starts_at, ends_at))) = entering.first() else {
            return Ok(());
        };
        let people: Vec<(EnrolmentId, PrincipalId)> = entering
            .iter()
            .map(|(id, (account, _, _))| (*id, *account))
            .collect();
        sqlx::query(sql(format!(
            "insert into {} (id, instance_id, account_id, starts_at, ends_at, created_by)
             select n.id, $3, n.account_id, $4, $5, $6 from unnest($1::uuid[], $2::uuid[]) as n(id, account_id)",
            self.table("enrolment")
        )))
        .bind(people.iter().map(|(id, _)| id.as_uuid()).collect::<Vec<_>>())
        .bind(people.iter().map(|(_, account)| account.as_uuid()).collect::<Vec<_>>())
        .bind(instance.id.as_uuid())
        .bind(starts_at.as_offset_date_time())
        .bind(ends_at.map(|e| e.as_offset_date_time()))
        .bind(created_by.map(|c| c.as_uuid()))
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)
        .map_err(|e| {
            if e.code() == "db.unique_violation" {
                already_enrolled()
            } else {
                e
            }
        })?;
        self.grant_in(&mut *conn, instance.role, course.scope, entering)
            .await?;
        self.publish_in(
            conn,
            crate::events::ENROLMENT_CREATED,
            course,
            &people,
            &serde_json::json!({ "instance": instance.id }),
        )
        .await
    }

    /// Deletes enrolments of an instance in the caller's transaction, with their grants and the group memberships the
    /// instance owns for their people, and tells each one.
    pub(crate) async fn delete_enrolments_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        instance: InstanceId,
        leaving: &[(EnrolmentId, PrincipalId)],
    ) -> Result<()> {
        let ids: Vec<EnrolmentId> = leaving.iter().map(|(id, _)| *id).collect();
        let accounts: Vec<PrincipalId> = leaving.iter().map(|(_, account)| *account).collect();
        self.revoke_grants_in(&mut *conn, &ids).await?;
        sqlx::query(sql(format!(
            "delete from {} where id = any($1)",
            self.table("enrolment")
        )))
        .bind(ids.iter().map(EnrolmentId::as_uuid).collect::<Vec<_>>())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.release_memberships_in(&mut *conn, instance, Some(&accounts))
            .await?;
        self.publish_in(
            conn,
            crate::events::ENROLMENT_REMOVED,
            course,
            leaving,
            &serde_json::json!({}),
        )
        .await
    }

    /// Takes people out of an instance, a batch in each transaction; one whose enrolment was removed since is left out.
    /// Returns how many left.
    pub(super) async fn delete_enrolments(
        &self,
        instance: &Instance,
        enrolments: &[EnrolmentId],
    ) -> Result<usize> {
        let mut left = 0;
        for batch in enrolments.chunks(BATCH) {
            let mut tx = self.db.begin().await?;
            let leaving: Vec<(EnrolmentId, PrincipalId)> = sqlx::query(sql(format!(
                "select id, account_id from {} where id = any($1) and instance_id = $2 order by id for update",
                self.table("enrolment")
            )))
            .bind(batch.iter().map(EnrolmentId::as_uuid).collect::<Vec<_>>())
            .bind(instance.id.as_uuid())
            .fetch_all(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .iter()
            .map(|r| {
                (
                    EnrolmentId::from_uuid(r.get("id")),
                    PrincipalId::from_uuid(r.get("account_id")),
                )
            })
            .collect();
            if leaving.is_empty() {
                continue;
            }
            let course = self.courses.course_in(&mut tx, instance.course).await?;
            self.delete_enrolments_in(&mut tx, &course, instance.id, &leaving)
                .await?;
            tx.commit().await.map_err(kampus_db::classify)?;
            left += leaving.len();
        }
        Ok(left)
    }
}

/// What decides who enters an instance.
struct Door {
    /// Whether it is enabled and within its period.
    open: bool,
    /// How many more people fit; anyone when absent.
    room: Option<i64>,
    /// Who is enrolled through it already, among those who ask.
    enrolled: HashSet<PrincipalId>,
}

/// The answer to who is enrolled through an instance already.
fn already_enrolled() -> Error {
    Error::conflict("enrol.already_enrolled")
}

/// The answer to the only person of a batch.
fn only(mut answers: Answers) -> Result<EnrolmentId> {
    answers
        .pop()
        .unwrap_or_else(|| Err(Error::internal("enrol.not_answered")))
}
