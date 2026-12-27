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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where banks are and who reads them. A course has one and so does a category, whose questions whoever prepares a course
//! below it may read and take, and only whoever manages the category may write.

use kampus_access::{Actor, PathScope, ScopeId, ScopeKind};
use kampus_common::{Error, Result};
use sqlx::Row;
use uuid::Uuid;

use crate::permissions::{MANAGE, VIEW};
use crate::{Place, Questions, sql};

impl Questions {
    /// Whether an actor may read a bank: they hold the permission there or, in a category, in something below it.
    pub(super) async fn may_read(&self, actor: &Actor, scope: ScopeId) -> Result<bool> {
        if self.access.check(actor, VIEW, scope).await?.allowed {
            return Ok(true);
        }
        let path = self.access.path_of(scope).await?;
        if path.first().is_none_or(|own| own.kind != ScopeKind::Category) {
            return Ok(false);
        }
        let held = self.access.allowed_scopes(actor, VIEW).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let paths = self.access.paths_in(&mut conn, &held).await?;
        Ok(paths.values().flatten().any(|above| above.id == scope))
    }

    /// Requires that an actor may read the bank of a course or a category.
    ///
    /// # Errors
    ///
    /// `not_found` (`questions.bank_not_found`) for one they may not read or that is no course nor category, which answer
    /// the same.
    pub(super) async fn require_read(&self, actor: &Actor, scope: ScopeId) -> Result<Vec<PathScope>> {
        let unknown = || Error::not_found("questions.bank_not_found");
        let path = self.access.path_of(scope).await?;
        let has_bank = |own: &PathScope| matches!(own.kind, ScopeKind::Course | ScopeKind::Category);
        if !path.first().is_some_and(has_bank) || !self.may_read(actor, scope).await? {
            return Err(unknown());
        }
        Ok(path)
    }

    /// Requires that an actor may write in the bank of a course or a category.
    ///
    /// # Errors
    ///
    /// Those of [`Questions::require_read`], and `permission_denied`.
    pub(super) async fn require_manage(&self, actor: &Actor, scope: ScopeId) -> Result<()> {
        self.require_read(actor, scope).await?;
        self.access.require(actor, MANAGE, scope).await
    }

    /// Some places with their names, how many questions each has and whether the actor writes there, in the order given.
    pub(super) async fn places(&self, actor: &Actor, scopes: &[PathScope]) -> Result<Vec<Place>> {
        let ids: Vec<ScopeId> = scopes.iter().map(|s| s.id).collect();
        let named = self.courses.named(&ids).await?;
        let manages = self.access.allowed_among(actor, MANAGE, &ids).await?;
        let rows = sqlx::query(sql(format!(
            "select scope_id, count(*) as questions from {} where scope_id = any($1) group by scope_id",
            self.table("question")
        )))
        .bind(ids.iter().map(ScopeId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let counted = |scope: ScopeId| {
            let row = rows
                .iter()
                .find(|r| r.get::<Uuid, _>("scope_id") == scope.as_uuid());
            row.map_or(0, |r| r.get("questions"))
        };
        let places = scopes.iter().filter_map(|scope| {
            let name = named.iter().find(|n| n.scope == scope.id)?.name.clone();
            Some(Place {
                scope: scope.id,
                kind: scope.kind,
                name,
                questions: counted(scope.id),
                may_manage: manages.contains(&scope.id),
            })
        });
        Ok(places.collect())
    }

    /// Whether an actor may read a file of the bank: they read a bank with a question whose text names it.
    pub(crate) async fn file_readable(&self, actor: &Actor, file: Uuid) -> Result<bool> {
        let scopes: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct q.scope_id from {} f join {} v on v.id = f.version_id join {} q on q.id = v.question_id
             where f.file_id = $1",
            self.table("version_file"),
            self.table("question_version"),
            self.table("question")
        )))
        .bind(file)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for scope in scopes {
            if self.may_read(actor, ScopeId::from_uuid(scope)).await? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
