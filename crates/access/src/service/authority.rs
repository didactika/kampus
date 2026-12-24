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

//! Access as the modules below it see it: what their routes ask about whoever makes a request, answered through the
//! port of the contract of modules.

use std::collections::BTreeSet;
use std::sync::Arc;

use async_trait::async_trait;
use kampus_common::{Error, Result};
use kampus_module::http::{Authority, Authorized, Reach};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::role::principal;
use crate::{Access, Actor, ScopeId, ScopeKind, sql};

/// Whoever makes a request, with the service that answers about them.
#[derive(Debug, Clone)]
struct Holder {
    /// The service.
    access: Access,
    /// Who they are.
    actor: Actor,
}

impl Access {
    /// Whoever makes a request, for the modules below this one.
    #[must_use]
    pub fn authorized(&self, actor: Actor) -> Authorized {
        Authorized(Arc::new(Holder {
            access: self.clone(),
            actor,
        }))
    }
}

#[async_trait]
impl Authority for Holder {
    async fn require_everywhere(&self, permission: &str) -> Result<()> {
        let campuses = self.access.campuses().await?;
        if campuses.is_empty() {
            return Err(Error::permission_denied("access.permission_denied"));
        }
        for campus in campuses {
            self.access.require(&self.actor, permission, campus).await?;
        }
        Ok(())
    }

    async fn require(&self, permission: &str, scope: Uuid) -> Result<()> {
        self.access
            .require(&self.actor, permission, ScopeId::from_uuid(scope))
            .await
    }

    async fn hidden_among(&self, permission: &str, scopes: &[Uuid]) -> Result<BTreeSet<Uuid>> {
        let existing: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where id = any($1)",
            self.access.table("scope")
        )))
        .bind(scopes)
        .fetch_all(self.access.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let asked: Vec<ScopeId> = existing.iter().copied().map(ScopeId::from_uuid).collect();
        let allowed = self.access.allowed_among(&self.actor, permission, &asked).await?;
        Ok(existing
            .into_iter()
            .filter(|scope| !allowed.contains(&ScopeId::from_uuid(*scope)))
            .collect())
    }

    async fn reach(&self, scope: Uuid) -> Result<Reach> {
        let path = self.access.path_of(ScopeId::from_uuid(scope)).await?;
        let kind = path.first().map(|s| s.kind);
        let whole = match kind {
            Some(ScopeKind::Platform) => true,
            Some(ScopeKind::Campus) => self.access.campuses().await?.len() == 1,
            _ => false,
        };
        if whole {
            return Ok(Reach::Everything);
        }
        let below: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select descendant_id from {} where ancestor_id = $1",
            self.access.table("scope_closure")
        )))
        .bind(scope)
        .fetch_all(self.access.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(if kind == Some(ScopeKind::Campus) {
            Reach::Campus(scope, below)
        } else {
            Reach::Scopes(below)
        })
    }

    async fn tell_in(
        &self,
        conn: &mut PgConnection,
        code: &str,
        object: Option<Uuid>,
        payload: Value,
    ) -> Result<()> {
        let mut event = kampus_events::Publish::new(code, object, payload);
        event.actor = principal(&self.actor).map(|p| p.as_uuid());
        kampus_events::Events::new(self.access.db.clone())
            .publish_in(conn, event)
            .await
            .map(drop)
    }
}
