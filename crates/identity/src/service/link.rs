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

//! The identities of providers linked to an account, as its owner sees them, and taking one away.

use kampus_common::{Error, Result, Timestamp};
use serde::Serialize;
use sqlx::Row;

use crate::{Identity, ProviderId, Session, sql};

kampus_common::define_id! {
    /// Identifies the link between an account and an identity of a provider.
    pub struct LinkId;
}

/// An identity of a provider linked to an account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct IdentityLink {
    /// The link.
    pub id: LinkId,
    /// The provider.
    pub provider: ProviderId,
    /// The name of the provider, as the sign-in page shows it.
    pub name: String,
    /// The email the provider gave when it was linked.
    pub email: Option<String>,
    /// When it was linked.
    pub linked_at: Timestamp,
    /// When it was last used to sign in.
    pub last_used_at: Option<Timestamp>,
}

impl Identity {
    /// The policy of a campus, for whoever is about to come into it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown campus, `unavailable` when its settings cannot be read.
    pub(crate) async fn campus_policy(&self, campus: kampus_access::ScopeId) -> Result<crate::CampusPolicy> {
        self.policies.policy(campus).await
    }

    /// The identities linked to the session's account, the oldest first.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn identity_links(&self, session: &Session) -> Result<Vec<IdentityLink>> {
        let rows = sqlx::query(sql(format!(
            "select e.id, e.provider_id, p.name, p.issuer, e.email_at_link, e.linked_at, e.last_used_at
             from {} e join {} p on p.id = e.provider_id
             where e.account_id = $1 order by e.linked_at, e.id",
            self.table("external_identity"),
            self.table("identity_provider")
        )))
        .bind(session.account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| IdentityLink {
                id: LinkId::from_uuid(r.get("id")),
                provider: ProviderId::from_uuid(r.get("provider_id")),
                name: super::oidc::provider_name(r.get("name"), r.get("issuer")),
                email: r.get("email_at_link"),
                linked_at: Timestamp::from_offset_date_time(r.get("linked_at")),
                last_used_at: r
                    .get::<Option<time::OffsetDateTime>, _>("last_used_at")
                    .map(Timestamp::from_offset_date_time),
            })
            .collect())
    }

    /// Takes an identity away from the session's account; needs a recent strong authentication. The last way in of
    /// an account without a password stays.
    ///
    /// # Errors
    ///
    /// `not_found` for a link that is not of the account, `permission_denied` without a recent strong
    /// authentication, `conflict` (`identity.last_way_in`) for the only way in.
    pub async fn remove_identity_link(&self, session: &Session, link: LinkId) -> Result<()> {
        let policy = self.policies.policy(session.campus).await?;
        self.require_recent_strong_auth(session, &policy)?;
        let mut tx = self.db.begin().await?;
        let links: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where account_id = $1 for update",
            self.table("external_identity")
        )))
        .bind(session.account.as_uuid())
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if !links.contains(&link.as_uuid()) {
            return Err(Error::not_found("identity.link_not_found"));
        }
        if links.len() == 1 && self.password_hash_in(&mut tx, session.account).await?.is_none() {
            return Err(Error::conflict("identity.last_way_in"));
        }
        sqlx::query(sql(format!(
            "delete from {} where id = $1",
            self.table("external_identity")
        )))
        .bind(link.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)?;
        let account = self.read_account(session.account).await?;
        self.tell_owner(&account, crate::Notice::IdentityUnlinked).await;
        Ok(())
    }
}
