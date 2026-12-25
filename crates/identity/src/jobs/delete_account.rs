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

//! Deleting an account: the personal data identity holds is erased and the row stays as a tombstone with a pseudonym,
//! so academic records keep a valid reference. Each module erases its own data through its privacy handler first,
//! which is why privacy runs the deletions whose grace period ended.

use kampus_common::Result;
use sqlx::PgConnection;

use crate::support::secret::random_hex;
use crate::{AccountId, AccountStatus, Identity, sql};

/// The tables of identity that hold an account's personal data, erased with it.
const PERSONAL: &[&str] = &[
    "password",
    "second_factor",
    "passkey",
    "recovery_code",
    "one_time_token",
    "session",
    "api_token",
    "external_identity",
    "sign_in_attempt",
];

impl Identity {
    /// The accounts whose deletion is due, because their grace period ended, longest due first and at most `limit`.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn due_deletions(&self, limit: u32) -> Result<Vec<AccountId>> {
        let due: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where status = 'suspended' and deletion_due_at <= $1
             order by deletion_due_at, id limit $2",
            self.table("account")
        )))
        .bind(self.now().as_offset_date_time())
        .bind(i64::from(limit))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(due.into_iter().map(AccountId::from_uuid).collect())
    }

    /// Erases the personal data of an account now and leaves its tombstone, without waiting for the grace
    /// period: the deletion was approved through a privacy request. Erasing a deleted account changes nothing.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown account, `conflict` (`access.campus_unmanaged`) for the last one able to manage
    /// access in its campus.
    pub async fn erase_account(&self, id: AccountId) -> Result<()> {
        let mut tx = self.db.begin().await?;
        self.erase_in(&mut tx, id).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Erases an account's personal data and leaves its tombstone; one deleted already stays as it is.
    async fn erase_in(&self, conn: &mut PgConnection, id: AccountId) -> Result<()> {
        let account = self.lock_account_in(&mut *conn, id).await?;
        if account.status == AccountStatus::Deleted {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "delete from {} where record_id = $1",
            self.table("account_reference")
        )))
        .bind(id.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        for table in PERSONAL {
            sqlx::query(sql(format!(
                "delete from {} where account_id = $1",
                self.table(table)
            )))
            .bind(id.as_uuid())
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        let pseudonym = format!("deleted-{}", random_hex::<6>()?);
        let now = self.now().as_offset_date_time();
        sqlx::query(sql(format!(
            "update {} set username = null, email = null, pending_email = null, email_verified_at = null, last_sign_in_at = null,
             last_seen_at = null,
             status = 'deleted', status_reason = null, status_changed_at = $2, status_changed_by = null,
             pseudonym = $3, deletion_due_at = null, deleted_at = $2, version = version + 1 where id = $1",
            self.table("account")
        )))
        .bind(id.as_uuid())
        .bind(now)
        .bind(pseudonym)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "update {} set reason = null where account_id = $1",
            self.table("account_transition")
        )))
        .bind(id.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.record_transition_in(
            conn,
            &account,
            Some(account.status),
            AccountStatus::Deleted,
            None,
            None,
        )
        .await?;
        self.access.set_principal_active_in(conn, id, false).await
    }
}
