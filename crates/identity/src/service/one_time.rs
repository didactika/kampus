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

//! One-time tokens: random, stored only as hashes, expiring and used once. Issuing a token
//! replaces the unused tokens of the same purpose, so only the latest link works.

use kampus_access::ScopeId;
use kampus_common::{Error, ErrorKind, FieldError, Result};
use sqlx::{PgConnection, Row};

use crate::service::sign_in::{Outcome, Tried, name_hash};
use crate::support::secret::{new_token, random_bytes, token_hash};
use crate::{AccountId, Identity, later, sql};

/// What a one-time token is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// Confirms the email of a new account.
    ConfirmEmail,
    /// Accepts an invitation and sets the password.
    Invitation,
    /// Sets a password asked by a manager.
    SetPassword,
    /// Recovers access.
    Recovery,
    /// A code sent by email as a second factor.
    EmailCode,
    /// A sign-in that waits for its second factor.
    SecondFactor,
    /// Confirms a new email of an account.
    EmailChange,
}

impl Purpose {
    /// The purpose as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConfirmEmail => "confirm_email",
            Self::Invitation => "invitation",
            Self::SetPassword => "set_password",
            Self::Recovery => "recovery",
            Self::EmailCode => "email_code",
            Self::SecondFactor => "second_factor",
            Self::EmailChange => "email_change",
        }
    }
}

/// The error of a token that is unknown, used, expired or of another purpose: one answer for all.
pub(crate) fn invalid_token() -> Error {
    Error::validation("identity.token_invalid", vec![FieldError::new("token", "valid")])
}

/// The hash an email code is stored as: tied to its account, since short codes of two accounts may match.
fn code_hash(account: AccountId, code: &str) -> Vec<u8> {
    token_hash(&format!("{account}:{}", code.trim()))
}

impl Identity {
    /// Issues a token for an account and returns it; only its hash is stored. The unused tokens of the
    /// same purpose stop working, so only the latest link does.
    pub(crate) async fn issue_in(
        &self,
        conn: &mut PgConnection,
        account: AccountId,
        purpose: Purpose,
        lifetime: time::Duration,
    ) -> Result<String> {
        let token = new_token()?;
        self.store_in(conn, account, purpose, lifetime, token_hash(&token), true)
            .await?;
        Ok(token)
    }

    /// Issues a token that leaves the earlier ones working, for links that several messages may carry at once.
    pub(crate) async fn issue_alongside_in(
        &self,
        conn: &mut PgConnection,
        account: AccountId,
        purpose: Purpose,
        lifetime: time::Duration,
    ) -> Result<String> {
        let token = new_token()?;
        self.store_in(conn, account, purpose, lifetime, token_hash(&token), false)
            .await?;
        Ok(token)
    }

    /// Issues an eight-digit code for an account, such as an email code, and returns it.
    pub(crate) async fn issue_code_in(
        &self,
        conn: &mut PgConnection,
        account: AccountId,
        purpose: Purpose,
        lifetime: time::Duration,
    ) -> Result<String> {
        let number = u32::from_be_bytes(random_bytes::<4>()?) % 100_000_000;
        let code = format!("{number:08}");
        self.store_in(conn, account, purpose, lifetime, code_hash(account, &code), true)
            .await?;
        Ok(code)
    }

    /// Stores the hash of a token.
    async fn store_in(
        &self,
        conn: &mut PgConnection,
        account: AccountId,
        purpose: Purpose,
        lifetime: time::Duration,
        hash: Vec<u8>,
        replace: bool,
    ) -> Result<()> {
        let table = self.table("one_time_token");
        if replace {
            sqlx::query(sql(format!(
                "delete from {table} where account_id = $1 and purpose = $2 and used_at is null"
            )))
            .bind(account.as_uuid())
            .bind(purpose.as_str())
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        let now = self.now();
        sqlx::query(sql(format!(
            "insert into {table} (id, account_id, purpose, hash, created_at, expires_at) values ($1, $2, $3, $4, $5, $6)"
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(account.as_uuid())
        .bind(purpose.as_str())
        .bind(hash)
        .bind(now.as_offset_date_time())
        .bind(later(now, lifetime).as_offset_date_time())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Voids the links and codes of an account that let someone in without its password: those of a recovery and of a
    /// sign-in that waits for its second factor.
    pub(crate) async fn void_links_in(&self, conn: &mut PgConnection, account: AccountId) -> Result<()> {
        sqlx::query(sql(format!(
            "delete from {} where account_id = $1 and used_at is null
                 and purpose in ('recovery', 'set_password', 'second_factor', 'email_code')",
            self.table("one_time_token")
        )))
        .bind(account.as_uuid())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Uses a token once and returns its account.
    ///
    /// # Errors
    ///
    /// `validation` (`identity.token_invalid`) when the token is unknown, used, expired or of another
    /// purpose.
    pub(crate) async fn consume_in(
        &self,
        conn: &mut PgConnection,
        purpose: Purpose,
        token: &str,
    ) -> Result<AccountId> {
        self.consume_hash_in(conn, purpose, &token_hash(token), None)
            .await
    }

    /// Uses a code of an account once.
    ///
    /// # Errors
    ///
    /// As [`Identity::consume_in`].
    pub(crate) async fn consume_code_in(
        &self,
        conn: &mut PgConnection,
        account: AccountId,
        purpose: Purpose,
        code: &str,
    ) -> Result<()> {
        self.consume_hash_in(conn, purpose, &code_hash(account, code), Some(account))
            .await
            .map(drop)
    }

    /// Marks the token with a hash used, of one account when given, and returns its account.
    async fn consume_hash_in(
        &self,
        conn: &mut PgConnection,
        purpose: Purpose,
        hash: &[u8],
        account: Option<AccountId>,
    ) -> Result<AccountId> {
        let now = self.now().as_offset_date_time();
        let row = sqlx::query(sql(format!(
            "update {} set used_at = $3 where hash = $1 and purpose = $2 and used_at is null and expires_at > $3
             and ($4::uuid is null or account_id = $4) returning account_id",
            self.table("one_time_token")
        )))
        .bind(hash)
        .bind(purpose.as_str())
        .bind(now)
        .bind(account.map(|a| a.as_uuid()))
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(invalid_token)?;
        Ok(AccountId::from_uuid(row.get("account_id")))
    }

    /// The account of a valid token, without using it.
    ///
    /// # Errors
    ///
    /// As [`Identity::consume_in`].
    pub(crate) async fn peek(&self, purpose: Purpose, token: &str) -> Result<AccountId> {
        sqlx::query_scalar(sql(format!(
            "select account_id from {} where hash = $1 and purpose = $2 and used_at is null and expires_at > $3",
            self.table("one_time_token")
        )))
        .bind(token_hash(token))
        .bind(purpose.as_str())
        .bind(self.now().as_offset_date_time())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .map(AccountId::from_uuid)
        .ok_or_else(invalid_token)
    }

    /// Whether one more message may be written to someone, named by a key: at most so many in an hour, whoever asks
    /// and whether the address has an account or not. Asking counts.
    pub(crate) async fn may_write_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        key: &str,
        per_hour: i64,
    ) -> Result<bool> {
        let hash = name_hash(campus, key);
        self.one_at_a_time_in(conn, &format!("message:{campus}:{key}"))
            .await?;
        let asked: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where campus_id = $1 and name_tried_hash = $2 and at > $3 and outcome = 'message'",
            self.table("sign_in_attempt")
        )))
        .bind(campus.as_uuid())
        .bind(&hash)
        .bind(self.now().as_offset_date_time() - time::Duration::hours(1))
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if asked >= per_hour {
            return Ok(false);
        }
        let tried = Tried {
            campus,
            account: None,
            hash: &hash,
            address: None,
        };
        let _ = self.record_attempt_in(conn, tried, Outcome::Message).await?;
        Ok(true)
    }

    /// Counts a request of an address for a message to someone, such as a sign-up or a recovery, and refuses it when
    /// the address made too many: as many in the window of the throttling as failed sign-ins lock an address.
    ///
    /// # Errors
    ///
    /// `rate_limited` (`identity.messages_throttled`, with `retry_after` in seconds).
    pub async fn count_message_request(&self, campus: ScopeId, address: Option<&str>) -> Result<()> {
        let Some(address) = address else {
            return Ok(());
        };
        let throttle = self.policies.policy(campus).await?.throttle;
        let hash = name_hash(campus, "message");
        let mut tx = self.db.begin().await?;
        self.one_at_a_time_in(&mut tx, &format!("messages:{campus}:{address}"))
            .await?;
        let asked: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where campus_id = $1 and address = $2 and at > $3 and outcome = 'message'",
            self.table("sign_in_attempt")
        )))
        .bind(campus.as_uuid())
        .bind(address)
        .bind(self.now().as_offset_date_time() - throttle.window)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if asked >= i64::from(throttle.address_lock_after) {
            return Err(Error::new(ErrorKind::RateLimited, "identity.messages_throttled")
                .with_param("retry_after", throttle.window.whole_seconds().to_string()));
        }
        let tried = Tried {
            campus,
            account: None,
            hash: &hash,
            address: Some(address),
        };
        let _ = self.record_attempt_in(&mut tx, tried, Outcome::Message).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }
}
