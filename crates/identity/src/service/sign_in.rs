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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The sign-in pipeline: every method identifies the account, checks throttling and the
//! status, verifies the credential, asks for the second factor when required, then opens the session.
//! Each method is one kind of [`Credential`]; none can skip a step.
//!
//! Failures give one answer whatever went wrong, and unknown names are throttled like real ones. An attempt is recorded
//! as a failure before its credential is looked at, one at a time for each account and address, and corrected once it is
//! known: a hundred guesses sent at once count as a hundred failures, not as the first one.

use base64::Engine;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use kampus_access::ScopeId;
use kampus_common::{Error, ErrorKind, Result};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row};

use crate::events::{SIGN_IN_FAILED, SIGNED_IN};
use crate::service::one_time::Purpose;
use crate::service::session::{Client, NewSession};
use crate::service::tell::Told;
use crate::{Account, AccountKind, AccountStatus, CampusPolicy, FactorKind, Identity, MfaLevel, sql};

/// How long a sign-in waits for its second factor.
const SECOND_FACTOR_LIFETIME: time::Duration = time::Duration::minutes(5);

/// The longest wait of the slow-down before the lock.
const LONGEST_WAIT: i64 = 15 * 60;

/// What a person proves themselves with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credential {
    /// A password.
    Password(String),
}

/// A sign-in request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignIn {
    /// The username or email.
    pub name: String,
    /// The credential.
    pub credential: Credential,
    /// Where the request comes from.
    pub client: Client,
}

/// The result of a sign-in that passed the credential.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInOutcome {
    /// A session is open.
    SignedIn(NewSession),
    /// The second factor is required; the challenge continues the sign-in.
    SecondFactorRequired {
        /// The one-time token of the pending sign-in.
        challenge: String,
        /// The kinds of factor the account has; empty when it must set up an authenticator app first
        /// ([`crate::service::second_factor::Proof::EnrolTotp`]). Recovery codes work whenever the account has a
        /// factor.
        methods: Vec<FactorKind>,
    },
}

/// Who an attempt is about and where it comes from.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tried<'a> {
    /// The campus.
    pub(crate) campus: ScopeId,
    /// The account, when what was tried has one.
    pub(crate) account: Option<crate::AccountId>,
    /// The hash of the name tried.
    pub(crate) hash: &'a [u8],
    /// The address it comes from.
    pub(crate) address: Option<&'a str>,
}

/// An attempt throttling let through: a failure until it is known otherwise.
#[derive(Debug)]
#[must_use = "an attempt that is not settled stays a failure"]
pub(crate) struct Attempt {
    /// The row it is recorded in.
    id: uuid::Uuid,
    /// The campus.
    campus: ScopeId,
    /// The account, when what was tried has one.
    account: Option<crate::AccountId>,
}

/// Where someone failed to prove who they are, as the event of it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Step {
    /// The password of a sign-in.
    Credential,
    /// The account a provider vouches for.
    Provider,
    /// The second factor of a sign-in.
    SecondFactor,
    /// The second factor of a recovery.
    Recovery,
    /// The password asked again in an open session.
    Confirmation,
}

/// The outcome of an attempt, as recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// Signed in.
    Success,
    /// The credential, the account or its status failed.
    Failure,
    /// Refused by throttling before the credential was looked at.
    Throttled,
    /// The credential passed; the second factor is pending.
    SecondFactorRequired,
    /// Not a sign-in: someone asked for a message to an address, which is counted here too.
    Message,
}

impl Outcome {
    /// The outcome as stored.
    const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Throttled => "throttled",
            Self::SecondFactorRequired => "second_factor_required",
            Self::Message => "message",
        }
    }
}

/// The hash a tried name is kept as, so the log holds no names.
pub(crate) fn name_hash(campus: ScopeId, name: &str) -> Vec<u8> {
    Sha256::digest(format!("{campus}:{name}").as_bytes()).to_vec()
}

/// The answer to a throttled sign-in, with the seconds to wait.
pub(crate) fn throttled_error(retry_after: i64) -> Error {
    Error::new(ErrorKind::RateLimited, "identity.sign_in_throttled")
        .with_param("retry_after", retry_after.to_string())
}

/// The answer to every failed sign-in.
fn failed() -> Error {
    Error::unauthenticated("identity.sign_in_failed")
}

impl Identity {
    /// Signs in to a campus through the pipeline.
    ///
    /// # Errors
    ///
    /// `rate_limited` (`identity.sign_in_throttled`, with `retry_after` in seconds) while throttled,
    /// `unauthenticated` (`identity.sign_in_failed`) for any failure.
    pub async fn sign_in(&self, campus: ScopeId, request: SignIn) -> Result<SignInOutcome> {
        let policy = self.policies.policy(campus).await?;
        let name = request.name.trim().to_lowercase();
        let hash = name_hash(campus, &name);

        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let account = self.find_in(&mut conn, campus, &name).await?;
        drop(conn);

        let tried = Tried {
            campus,
            account: account.as_ref().map(|a| a.id),
            hash: &hash,
            address: request.client.address.as_deref(),
        };
        let attempt = self.begin_attempt(&policy, tried).await?;
        let Some(account) = self.verify(account, &request.credential).await? else {
            self.tell_failed(&attempt, Step::Credential).await?;
            return Err(failed());
        };
        self.conclude(&account, &policy, &request.client, &attempt).await
    }

    /// The last steps of every method, once the credential passed: the second factor when required,
    /// otherwise the session.
    pub(crate) async fn conclude(
        &self,
        account: &Account,
        policy: &CampusPolicy,
        client: &Client,
        attempt: &Attempt,
    ) -> Result<SignInOutcome> {
        if self.second_factor_needed(account, policy).await? {
            let mut tx = self.db.begin().await?;
            let challenge = self
                .issue_in(&mut tx, account.id, Purpose::SecondFactor, SECOND_FACTOR_LIFETIME)
                .await?;
            let methods = self.factor_kinds_in(&mut tx, account.id).await?;
            tx.commit().await.map_err(kampus_db::classify)?;
            self.settle(attempt, Outcome::SecondFactorRequired).await?;
            return Ok(SignInOutcome::SecondFactorRequired { challenge, methods });
        }
        let session = self.open(account, MfaLevel::None, client, policy).await?;
        self.settle(attempt, Outcome::Success).await?;
        Ok(SignInOutcome::SignedIn(session))
    }

    /// Verifies the credential; the account passes only when it is an active person and the credential
    /// matches. The work is the same when there is no account, so timing tells nothing.
    async fn verify(&self, account: Option<Account>, credential: &Credential) -> Result<Option<Account>> {
        match credential {
            Credential::Password(password) => {
                let stored = match &account {
                    Some(account) => {
                        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
                        self.password_hash_in(&mut conn, account.id).await?
                    }
                    None => None,
                };
                let matches = self.hasher.verify(password, stored.as_deref()).await?;
                Ok(account.filter(|a| {
                    matches && a.status == AccountStatus::Active && a.kind == AccountKind::Person
                }))
            }
        }
    }

    /// Opens the session at the end of the pipeline and stamps the account's last sign-in.
    pub(crate) async fn open(
        &self,
        account: &Account,
        mfa_level: MfaLevel,
        client: &Client,
        policy: &CampusPolicy,
    ) -> Result<NewSession> {
        let mut tx = self.db.begin().await?;
        let session = self
            .create_session_in(&mut tx, account.id, account.campus, mfa_level, client, policy)
            .await?;
        sqlx::query(sql(format!(
            "update {} set last_sign_in_at = $2, last_seen_at = $2 where id = $1",
            self.table("account")
        )))
        .bind(account.id.as_uuid())
        .bind(self.now().as_offset_date_time())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let told = Told {
            code: SIGNED_IN,
            campus: account.campus,
            account: Some(account.id),
            actor: Some(account.id),
            more: json!({ "second_factor": mfa_level == MfaLevel::SecondFactor }),
        };
        self.tell_in(&mut tx, told).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(session)
    }

    /// Tells that an attempt failed. It is told for a name without an account too, so that the answer takes as long.
    pub(crate) async fn tell_failed(&self, attempt: &Attempt, step: Step) -> Result<()> {
        let mut tx = self.db.begin().await?;
        self.tell_failed_in(&mut tx, attempt, step).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// As [`Identity::tell_failed`], in the caller's transaction.
    pub(crate) async fn tell_failed_in(
        &self,
        conn: &mut PgConnection,
        attempt: &Attempt,
        step: Step,
    ) -> Result<()> {
        let told = Told {
            code: SIGN_IN_FAILED,
            campus: attempt.campus,
            account: attempt.account,
            actor: None,
            more: json!({ "step": step }),
        };
        self.tell_in(conn, told).await
    }

    /// Starts an attempt to prove who someone is: refused while throttled, otherwise recorded as a failure until
    /// [`Identity::settle`] or [`Identity::forget`] says otherwise. Attempts on one account, or on one name without
    /// an account, are taken one at a time, and so are those from one address.
    ///
    /// # Errors
    ///
    /// `rate_limited` (`identity.sign_in_throttled`, with `retry_after` in seconds) while throttled.
    pub(crate) async fn begin_attempt(&self, policy: &CampusPolicy, tried: Tried<'_>) -> Result<Attempt> {
        let mut tx = self.db.begin().await?;
        let who = match tried.account {
            Some(account) => account.to_string(),
            None => STANDARD_NO_PAD.encode(tried.hash),
        };
        self.one_at_a_time_in(&mut tx, &format!("attempt:{}:{who}", tried.campus))
            .await?;
        if let Some(address) = tried.address {
            self.one_at_a_time_in(&mut tx, &format!("address:{}:{address}", tried.campus))
                .await?;
        }
        let wait = self.throttled_in(&mut tx, policy, tried).await?;
        let outcome = if wait.is_some() {
            Outcome::Throttled
        } else {
            Outcome::Failure
        };
        let attempt = self.record_attempt_in(&mut tx, tried, outcome).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        match wait {
            Some(retry_after) => Err(throttled_error(retry_after)),
            None => Ok(attempt),
        }
    }

    /// Waits for its turn on something named by a key, and keeps it until the transaction ends.
    pub(crate) async fn one_at_a_time_in(&self, conn: &mut PgConnection, key: &str) -> Result<()> {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("identity:{}:{key}", self.db.prefix()))
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// The seconds to wait before trying again, when throttled: failures since the last success
    /// first slow down, doubling the wait, then lock; an address with too many failures locks too.
    async fn throttled_in(
        &self,
        conn: &mut PgConnection,
        policy: &CampusPolicy,
        tried: Tried<'_>,
    ) -> Result<Option<i64>> {
        let table = self.table("sign_in_attempt");
        let now = self.now().as_offset_date_time();
        let since = now - policy.throttle.window;
        let row = sqlx::query(sql(format!(
            "select count(*) as failures, max(at) as last from {table} f
             where f.campus_id = $1 and f.outcome = 'failure' and f.at > $4
             and (case when $2::uuid is null then f.account_id is null and f.name_tried_hash = $3 else f.account_id = $2 end)
             and f.at > coalesce((select max(s.at) from {table} s where s.account_id = $2 and s.outcome = 'success'), '-infinity')"
        )))
        .bind(tried.campus.as_uuid())
        .bind(tried.account.map(|a| a.as_uuid()))
        .bind(tried.hash)
        .bind(since)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let failures = u32::try_from(row.get::<i64, _>("failures")).unwrap_or(u32::MAX);
        let last: Option<time::OffsetDateTime> = row.get("last");
        let throttle = policy.throttle;
        let mut wait = match last {
            Some(last) if failures >= throttle.lock_after => {
                (throttle.lock_for - (now - last)).whole_seconds()
            }
            Some(last) if failures >= throttle.slow_after => {
                let exponent = (failures - throttle.slow_after).min(20);
                let delay = (1_i64 << exponent).min(LONGEST_WAIT);
                delay - (now - last).whole_seconds()
            }
            _ => 0,
        };
        if let Some(address) = tried.address {
            let row = sqlx::query(sql(format!(
                "select count(*) as failures, max(at) as last from {table}
                 where campus_id = $1 and address = $2 and outcome = 'failure' and at > $3"
            )))
            .bind(tried.campus.as_uuid())
            .bind(address)
            .bind(since)
            .fetch_one(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            let failures = u32::try_from(row.get::<i64, _>("failures")).unwrap_or(u32::MAX);
            if let (true, Some(last)) = (
                failures >= throttle.address_lock_after,
                row.get::<Option<time::OffsetDateTime>, _>("last"),
            ) {
                wait = wait.max((throttle.lock_for - (now - last)).whole_seconds());
            }
        }
        Ok((wait > 0).then_some(wait))
    }

    /// Records how an attempt that did not fail ended.
    pub(crate) async fn settle(&self, attempt: &Attempt, outcome: Outcome) -> Result<()> {
        sqlx::query(sql(format!(
            "update {} set outcome = $2 where id = $1",
            self.table("sign_in_attempt")
        )))
        .bind(attempt.id)
        .bind(outcome.as_str())
        .execute(self.db.pool())
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Forgets an attempt that proved who the person is without signing them in, so it counts for nothing.
    pub(crate) async fn forget(&self, attempt: &Attempt) -> Result<()> {
        sqlx::query(sql(format!(
            "delete from {} where id = $1",
            self.table("sign_in_attempt")
        )))
        .bind(attempt.id)
        .execute(self.db.pool())
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Records an attempt, for throttling and the account's security log.
    pub(crate) async fn record_attempt_in(
        &self,
        conn: &mut PgConnection,
        tried: Tried<'_>,
        outcome: Outcome,
    ) -> Result<Attempt> {
        let id = uuid::Uuid::now_v7();
        sqlx::query(sql(format!(
            "insert into {} (id, campus_id, account_id, name_tried_hash, address, outcome, at) values ($1, $2, $3, $4, $5, $6, $7)",
            self.table("sign_in_attempt")
        )))
        .bind(id)
        .bind(tried.campus.as_uuid())
        .bind(tried.account.map(|a| a.as_uuid()))
        .bind(tried.hash)
        .bind(tried.address)
        .bind(outcome.as_str())
        .bind(self.now().as_offset_date_time())
        .execute(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(Attempt {
            id,
            campus: tried.campus,
            account: tried.account,
        })
    }
}
