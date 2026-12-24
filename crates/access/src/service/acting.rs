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

//! The limit of an API token: a request with one may do only what the token carries in the scope or above it, besides
//! what its actor holds.
//!
//! The limit goes with the request: while [`within_token`] serves it, every check about the account of the token also
//! asks for the permission in what the token carries, whichever operation makes the check. A route that forgets
//! [`Access::acting`] therefore gives a token nothing it does not carry.
//!
//! What a person has as themselves, such as their inbox or their personal calendar, has no permission a token could
//! carry: [`person_only`] refuses it to every token, wherever it is asked.

use std::future::Future;

use kampus_common::{Error, Result};

use crate::{Access, Acting, Actor, PrincipalId, ScopeId};

tokio::task_local! {
    /// What the request being served acts with, when it comes with an API token.
    static LIMITED: Acting;
}

/// Serves a request under the limit of its API token, if it comes with one.
pub async fn within_token<F: Future>(acting: Acting, request: F) -> F::Output {
    if acting.carried.is_some() {
        LIMITED.scope(acting, request).await
    } else {
        request.await
    }
}

/// The scopes where the token of the request being served carries a permission for an actor; `None` without a token,
/// and for any actor but the account of the token.
pub(super) fn carried_by_token(actor: &Actor, permission: &str) -> Option<Vec<ScopeId>> {
    LIMITED
        .try_with(|acting| {
            acting
                .carried
                .as_ref()
                .filter(|_| acting.actor == *actor)
                .map(|carried| {
                    carried
                        .iter()
                        .filter(|c| c.permission == permission)
                        .map(|c| c.scope)
                        .collect()
                })
        })
        .ok()
        .flatten()
}

/// Refuses the request being served when it comes with an API token, for what a person has as themselves and no
/// permission covers. Outside a request, and with a session, it refuses nothing.
///
/// # Errors
///
/// `permission_denied` (`access.token_personal`) with a token.
pub fn person_only() -> Result<()> {
    if LIMITED.try_with(|_| ()).is_ok() {
        Err(Error::permission_denied("access.token_personal"))
    } else {
        Ok(())
    }
}

/// Whether the request being served comes with an API token of a principal.
pub(super) fn limited(principal: PrincipalId) -> bool {
    LIMITED
        .try_with(|acting| acting.actor == Actor::Principal(principal))
        .unwrap_or(false)
}

impl Access {
    /// Refuses a sensitive operation to a browser whose last sign-in is too old, so a session somebody left open or
    /// took does not do it. An API token has no sign-in to repeat: it acts within what it carries.
    ///
    /// # Errors
    ///
    /// `permission_denied` (`access.step_up_required`) when the last sign-in is too old.
    pub fn require_recent_sign_in(&self, acting: &Acting) -> Result<()> {
        if acting
            .session
            .is_some_and(|browser| browser.proven_until < self.now())
        {
            return Err(Error::permission_denied("access.step_up_required"));
        }
        Ok(())
    }

    /// Whether what a request acts with lets it use a permission in a scope: always without a token; with
    /// one, when the token carries the permission in the scope or a scope above it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope, `unavailable` when the database fails.
    pub async fn carries(&self, acting: &Acting, permission: &str, scope: ScopeId) -> Result<bool> {
        let Some(carried) = &acting.carried else {
            return Ok(true);
        };
        if !carried.iter().any(|c| c.permission == permission) {
            return Ok(false);
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let path = self.path(&mut conn, scope).await?;
        Ok(carried
            .iter()
            .any(|c| c.permission == permission && path.iter().any(|p| p.id == c.scope)))
    }

    /// The actor of an operation that needs a permission in a scope, once the token of the request, if
    /// any, carries it there. The service that does the operation still checks the actor holds it.
    ///
    /// # Errors
    ///
    /// `permission_denied` (`access.token_scope`) when the token does not carry the permission there, and
    /// the errors of [`Access::carries`].
    pub async fn acting<'a>(
        &self,
        acting: &'a Acting,
        permission: &str,
        scope: ScopeId,
    ) -> Result<&'a Actor> {
        if self.carries(acting, permission, scope).await? {
            Ok(&acting.actor)
        } else {
            Err(Error::permission_denied("access.token_scope")
                .with_param("permission", permission.to_owned()))
        }
    }
}
