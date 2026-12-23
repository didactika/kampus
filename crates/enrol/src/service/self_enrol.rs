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

//! Enrolling oneself through a self instance: with its key when it has one, a group's key putting the
//! person in that group, and a request instead of an enrolment when the instance asks for approval. A
//! wrong key never says what was wrong, and attempts are limited.

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, ErrorKind, Result};
use kampus_courses::GroupId;
use sqlx::{PgConnection, Row};

use crate::permissions::SELF;
use crate::{Enrol, Instance, InstanceId, Joined, Method, Period, RequestId, sql};

/// How many wrong keys a person may give an instance in [`WINDOW`].
const ATTEMPTS: i64 = 5;

/// How many wrong keys may reach an instance from one address in [`WINDOW`], whoever gives them: enough for a classroom
/// behind one address, not for someone with many accounts.
const ADDRESS_ATTEMPTS: i64 = 50;

/// The window of the attempts, in minutes.
const WINDOW: i32 = 60;

/// The longest message to whoever approves, in characters.
const MESSAGE_LIMIT: usize = 2000;

/// How many days the attempts with keys are kept.
const KEPT_DAYS: i32 = 30;

/// The answer to a wrong or missing key.
fn wrong_key() -> Error {
    Error::validation(
        "enrol.key_wrong",
        vec![kampus_common::FieldError::new("key", "wrong")],
    )
}

impl Enrol {
    /// Enrols the actor through a self instance, with a key when it has one; needs `enrol.self` in the
    /// course. With an approval, the answer is a request that waits for it.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission or for a visitor, `not_found` for a course the actor does not see,
    /// `validation` for a wrong key or an
    /// instance that is not a self one, `rate_limited` after too many wrong keys, `conflict` for a closed
    /// or full instance, an enrolment or a request that exists, and (`enrol.prerequisites_missing`) while courses the
    /// course requires first are not completed.
    pub async fn self_enrol(
        &self,
        actor: &Actor,
        instance: InstanceId,
        key: Option<&str>,
        message: Option<&str>,
        address: Option<&str>,
    ) -> Result<Joined> {
        let Actor::Principal(account) = actor else {
            return Err(Error::permission_denied("enrol.sign_in_required"));
        };
        let stored = self.instance(instance).await?;
        let scope = self.courses.course(stored.course).await?.scope;
        self.access.require(actor, SELF, scope).await?;
        if !self.courses.sees(actor, scope).await? {
            return Err(Error::not_found("enrol.instance_not_found"));
        }
        if stored.method != Method::SelfEnrol {
            return Err(Error::validation(
                "enrol.method_not_self",
                vec![kampus_common::FieldError::new("instance", "self")],
            ));
        }
        if let Some(gate) = &self.gate {
            let missing = gate.missing(stored.course, *account).await?;
            if !missing.is_empty() {
                let courses: Vec<String> = missing.iter().map(ToString::to_string).collect();
                return Err(
                    Error::conflict("enrol.prerequisites_missing").with_param("courses", courses.join(","))
                );
            }
        }
        let group = if stored.has_key {
            let key = key.ok_or_else(wrong_key)?;
            let attempt = self.start_attempt(instance, *account, address).await?;
            let group = self.matching_key(instance, key).await?.ok_or_else(wrong_key)?;
            self.succeed(attempt).await?;
            group
        } else {
            None
        };
        let mut tx = self.db.begin().await?;
        let joined = if stored.requires_approval {
            let request = self
                .open_request_in(&mut tx, &stored, *account, group, message)
                .await?;
            Joined::Requested { request }
        } else {
            let enrolment = self
                .create_enrolment_in(&mut tx, instance, *account, Period::default(), Some(*account))
                .await?;
            if let Some(group) = group {
                self.join_group_in(&mut tx, instance, group, *account).await?;
            }
            Joined::Enrolled { enrolment }
        };
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(joined)
    }

    /// Records an attempt with a key before the key is looked at, as a wrong one until it proves right, and refuses it
    /// when the person or the address gave too many wrong ones lately. The attempts of one person, and those from one
    /// address, are counted one after another, so guesses sent at once count as if they came in turn.
    async fn start_attempt(
        &self,
        instance: InstanceId,
        account: PrincipalId,
        address: Option<&str>,
    ) -> Result<uuid::Uuid> {
        let mut tx = self.db.begin().await?;
        for of in [Some(account.to_string()), address.map(str::to_owned)]
            .into_iter()
            .flatten()
        {
            sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
                .bind(format!("{}:{instance}:{of}", self.table("self_attempt")))
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
        }
        let counts = sqlx::query(sql(format!(
            "select count(*) filter (where account_id = $2) as mine, count(*) filter (where address = $3) as near
             from {} where instance_id = $1 and not succeeded and at > now() - make_interval(mins => $4)",
            self.table("self_attempt")
        )))
        .bind(instance.as_uuid())
        .bind(account.as_uuid())
        .bind(address)
        .bind(WINDOW)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if counts.get::<i64, _>("mine") >= ATTEMPTS || counts.get::<i64, _>("near") >= ADDRESS_ATTEMPTS {
            return Err(Error::new(ErrorKind::RateLimited, "enrol.key_throttled")
                .with_param("retry_after", (i64::from(WINDOW) * 60).to_string()));
        }
        let id = uuid::Uuid::now_v7();
        sqlx::query(sql(format!(
            "insert into {} (id, instance_id, account_id, address, succeeded) values ($1, $2, $3, $4, false)",
            self.table("self_attempt")
        )))
        .bind(id)
        .bind(instance.as_uuid())
        .bind(account.as_uuid())
        .bind(address)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(id)
    }

    /// Records that the key of an attempt was right.
    async fn succeed(&self, attempt: uuid::Uuid) -> Result<()> {
        sqlx::query(sql(format!(
            "update {} set succeeded = true where id = $1",
            self.table("self_attempt")
        )))
        .bind(attempt)
        .execute(self.db.pool())
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Deletes the attempts with keys that are too old to count or to look into; returns how many.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn purge_attempts(&self) -> Result<u64> {
        Ok(sqlx::query(sql(format!(
            "delete from {} where at < now() - make_interval(days => $1)",
            self.table("self_attempt")
        )))
        .bind(KEPT_DAYS)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected())
    }

    /// The key a given key matches: `Some(None)` for the instance's own, `Some(Some(group))` for a group's.
    async fn matching_key(&self, instance: InstanceId, key: &str) -> Result<Option<Option<GroupId>>> {
        let rows = sqlx::query(sql(format!(
            "select group_id, hash from {} where instance_id = $1 order by group_id nulls first",
            self.table("self_key")
        )))
        .bind(instance.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for row in rows {
            let hash: String = row.get("hash");
            if self.hasher.verify(key, Some(&hash)).await? {
                return Ok(Some(
                    row.get::<Option<uuid::Uuid>, _>("group_id")
                        .map(GroupId::from_uuid),
                ));
            }
        }
        Ok(None)
    }

    /// Opens a request to join, once per instance and person while it waits.
    async fn open_request_in(
        &self,
        conn: &mut PgConnection,
        instance: &Instance,
        account: PrincipalId,
        group: Option<GroupId>,
        message: Option<&str>,
    ) -> Result<RequestId> {
        let message = message.map(str::trim).filter(|m| !m.is_empty());
        if message.is_some_and(|m| m.chars().count() > MESSAGE_LIMIT) {
            return Err(Error::validation(
                "enrol.request_invalid",
                vec![kampus_common::FieldError::new("message", "length")],
            ));
        }
        if !self.is_open_in(&mut *conn, instance).await? {
            return Err(Error::conflict("enrol.instance_closed"));
        }
        if self.is_enrolled_in(&mut *conn, instance.id, account).await? {
            return Err(Error::conflict("enrol.already_enrolled"));
        }
        let id = RequestId::generate();
        sqlx::query(sql(format!(
            "insert into {} (id, instance_id, account_id, message, group_id) values ($1, $2, $3, $4, $5)",
            self.table("request")
        )))
        .bind(id.as_uuid())
        .bind(instance.id.as_uuid())
        .bind(account.as_uuid())
        .bind(message)
        .bind(group.map(|g| g.as_uuid()))
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)
        .map_err(|e| {
            if e.code() == "db.unique_violation" {
                Error::conflict("enrol.request_pending")
            } else {
                e
            }
        })?;
        self.publish_request_in(
            conn,
            crate::events::REQUEST_CREATED,
            instance,
            (id, account),
            None,
        )
        .await?;
        Ok(id)
    }

    /// Whether an instance takes people now.
    async fn is_open_in(&self, conn: &mut PgConnection, instance: &Instance) -> Result<bool> {
        let open: bool = sqlx::query_scalar(
            "select ($1::timestamptz is null or $1 <= now()) and ($2::timestamptz is null or now() < $2)",
        )
        .bind(instance.open_from.map(|t| t.as_offset_date_time()))
        .bind(instance.open_until.map(|t| t.as_offset_date_time()))
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(open && instance.enabled)
    }

    /// Whether the account has an enrolment through the instance, whatever its status.
    async fn is_enrolled_in(
        &self,
        conn: &mut PgConnection,
        instance: InstanceId,
        account: PrincipalId,
    ) -> Result<bool> {
        sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where instance_id = $1 and account_id = $2)",
            self.table("enrolment")
        )))
        .bind(instance.as_uuid())
        .bind(account.as_uuid())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)
    }
}
