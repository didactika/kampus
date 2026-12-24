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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! Taking the second factors of another person away: for someone who lost their app, their mailbox and their recovery
//! codes. The person signs in again with their password, and sets a new factor up as they do when one is required.

use kampus_access::Actor;
use kampus_common::{Error, Result};
use serde_json::json;
use sqlx::PgConnection;

use crate::events::SECOND_FACTORS_RESET;
use crate::permissions::{ACCOUNT_READ, SECOND_FACTOR_RESET};
use crate::service::lifecycle::principal;
use crate::service::tell::Told;
use crate::{Account, AccountId, Identity, Notice, SecondFactor, Session, sql};

impl Identity {
    /// The second factors of an account, oldest first, for whoever may read the accounts of its campus: which kinds it
    /// has and when each was used, never a secret.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `identity.account.read` in the campus of the account, `not_found` for an unknown
    /// account.
    pub async fn second_factors_of(&self, actor: &Actor, account: AccountId) -> Result<Vec<SecondFactor>> {
        let campus = self.campus_of(account).await?;
        self.access.require(actor, ACCOUNT_READ, campus).await?;
        self.second_factors_of_account(account).await
    }

    /// Takes every second factor and every recovery code of another person away, signs them out everywhere and voids
    /// the links and codes on their way; a notice tells them. Needs `identity.second_factor.reset` in the campus of
    /// the account and a recent strong authentication, and never reaches someone who holds a permission with a risk
    /// that the one who asks does not hold.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, without a recent strong authentication
    /// (`identity.step_up_required`) and for someone who holds more (`identity.holds_more`), `not_found` for an unknown
    /// account, `conflict` for one's own account (`identity.own_account`) and for one without second factors
    /// (`identity.no_second_factor`).
    pub async fn reset_second_factors(&self, session: &Session, id: AccountId) -> Result<()> {
        let policy = self.policies.policy(session.campus).await?;
        let actor = Actor::Principal(session.account);
        let mut tx = self.db.begin().await?;
        let account = self
            .lock_for_change(&mut tx, &actor, SECOND_FACTOR_RESET, id, None)
            .await?;
        self.require_recent_strong_auth(session, &policy)?;
        if let Some(permission) = self.access.holds_more_in(&mut tx, id, &actor).await? {
            return Err(Error::permission_denied("identity.holds_more").with_param("permission", permission));
        }
        if self.forget_second_factors_in(&mut tx, &account).await? == 0 {
            return Err(Error::conflict("identity.no_second_factor"));
        }
        self.end_sessions_in(&mut tx, id).await?;
        self.void_links_in(&mut tx, id).await?;
        let told = Told {
            code: SECOND_FACTORS_RESET,
            campus: account.campus,
            account: Some(id),
            actor: principal(&actor),
            more: json!({}),
        };
        self.tell_in(&mut tx, told).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.tell_owner(&account, Notice::SecondFactorsReset).await;
        Ok(())
    }

    /// Deletes the second factors and the recovery codes of an account; returns how many factors it had.
    async fn forget_second_factors_in(&self, conn: &mut PgConnection, account: &Account) -> Result<u64> {
        let mut factors = 0;
        for table in ["recovery_code", "second_factor"] {
            factors = sqlx::query(sql(format!(
                "delete from {} where account_id = $1",
                self.table(table)
            )))
            .bind(account.id.as_uuid())
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
        }
        Ok(factors)
    }
}
