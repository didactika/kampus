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

//! Tells the other modules and the audit log what happens to accounts, in the transaction of the change itself.

use kampus_access::ScopeId;
use kampus_common::Result;
use serde_json::json;
use sqlx::PgConnection;

use crate::events::{
    ACCOUNT_CONFIRMED, ACCOUNT_CREATED, ACCOUNT_DELETED, ACCOUNT_INVITED, ACCOUNT_REACTIVATED,
    ACCOUNT_SUSPENDED,
};
use crate::{AccountId, AccountStatus, Identity};

/// Something that happened to an account, as its event tells it.
pub(crate) struct Told<'a> {
    /// The code of the event.
    pub(crate) code: &'a str,
    /// The campus.
    pub(crate) campus: ScopeId,
    /// The account, unless what was tried has none.
    pub(crate) account: Option<AccountId>,
    /// Who did it.
    pub(crate) actor: Option<AccountId>,
    /// What happened, besides the account.
    pub(crate) more: serde_json::Value,
}

impl Identity {
    /// Tells something that happened to an account.
    pub(crate) async fn tell_in(&self, conn: &mut PgConnection, told: Told<'_>) -> Result<()> {
        let mut payload = told.more;
        payload["account"] = json!(told.account);
        let object = told.account.map(|a| a.as_uuid());
        let mut event = kampus_events::Publish::new(told.code, object, payload);
        event.scope = Some(told.campus.as_uuid());
        event.campus = event.scope;
        event.actor = told.actor.map(|a| a.as_uuid());
        kampus_events::Events::new(self.db.clone())
            .publish_in(conn, event)
            .await
            .map(drop)
    }
}

/// The event that tells a step of the lifecycle of an account.
pub(crate) const fn of_transition(from: Option<AccountStatus>, to: AccountStatus) -> &'static str {
    match (from, to) {
        (_, AccountStatus::Invited) => ACCOUNT_INVITED,
        (None, _) | (_, AccountStatus::PendingConfirmation) => ACCOUNT_CREATED,
        (_, AccountStatus::Suspended) => ACCOUNT_SUSPENDED,
        (_, AccountStatus::Deleted) => ACCOUNT_DELETED,
        (Some(AccountStatus::Suspended), AccountStatus::Active) => ACCOUNT_REACTIVATED,
        (_, AccountStatus::Active) => ACCOUNT_CONFIRMED,
    }
}
