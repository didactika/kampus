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
// @package   kampus-module
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the routes of the modules below access ask about whoever makes a request. Those modules cannot depend on
//! access, which is built on them, so it answers through this port, which comes with every request.

use std::collections::BTreeSet;
use std::sync::Arc;

use async_trait::async_trait;
use kampus_common::Result;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// What may be read of what happened in a scope and below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// Everything of the installation: the scope is the whole of it, or its only campus.
    Everything,
    /// What happened in a campus and in the scopes it has now.
    Campus(Uuid, Vec<Uuid>),
    /// What happened in these scopes.
    Scopes(Vec<Uuid>),
}

/// Whoever makes a request, as the modules below access see them.
#[async_trait]
pub trait Authority: Send + Sync + std::fmt::Debug {
    /// Fails unless they hold a permission in every campus of the installation, for what all of them share, such as the
    /// background work.
    async fn require_everywhere(&self, permission: &str) -> Result<()>;

    /// Fails unless they hold a permission in a scope.
    async fn require(&self, permission: &str, scope: Uuid) -> Result<()>;

    /// The scopes, among those given, that exist and where they do not hold a permission.
    async fn hidden_among(&self, permission: &str, scopes: &[Uuid]) -> Result<BTreeSet<Uuid>>;

    /// What is read when asking about a scope.
    async fn reach(&self, scope: Uuid) -> Result<Reach>;

    /// Tells, in the transaction of the change, that they did something about an object: an event of a declared type
    /// with its payload.
    async fn tell_in(
        &self,
        conn: &mut PgConnection,
        code: &str,
        object: Option<Uuid>,
        payload: Value,
    ) -> Result<()>;
}

/// Whoever makes a request, in the extensions of every request.
#[derive(Debug, Clone)]
pub struct Authorized(pub Arc<dyn Authority>);
