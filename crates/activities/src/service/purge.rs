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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Purging: course modules whose time in the recycle bin ended are removed for good with their files and what their type keeps of them; one
//! that cannot be removed keeps its place in the bin with the reason, so teachers see it, and the next run
//! tries again.

use kampus_common::Result;
use kampus_courses::CourseId;
use kampus_files::FileId;
use kampus_module::ServiceContext;
use sqlx::Row;

use super::lifecycle::Around;
use crate::{Activities, ModuleId, sql};

/// What a purge did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Purged {
    /// Course modules removed for good.
    pub removed: u64,
    /// Course modules that could not be removed, and wait with their reason.
    pub failed: u64,
}

impl Activities {
    /// Removes the course modules whose time in the recycle bin ended, those that failed before last, so they never keep
    /// the others from going.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails while listing; a course module that fails is recorded, not
    /// returned.
    pub async fn purge(&self, services: &ServiceContext) -> Result<Purged> {
        let due: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select course_module_id from {} where expires_at < now()
             order by error is not null, expires_at limit 200",
            self.table("bin_item")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut purged = Purged::default();
        for id in due {
            match self
                .remove_for_good(ModuleId::from_uuid(id), None, services)
                .await
            {
                Ok(()) => purged.removed += 1,
                Err(error) => {
                    purged.failed += 1;
                    sqlx::query(sql(format!(
                        "update {} set error = $2 where course_module_id = $1",
                        self.table("bin_item")
                    )))
                    .bind(id)
                    .bind(kampus_module::http::told(error.code()))
                    .execute(self.db.pool())
                    .await
                    .map_err(kampus_db::classify)?;
                }
            }
        }
        Ok(purged)
    }

    /// Removes for good a course module waiting in the recycle bin, before its time there ends; needs
    /// `activities.module.manage` where it is.
    ///
    /// # Errors
    ///
    /// `not_found` (`activities.not_in_bin`) for a course module that is not in the bin, `permission_denied`
    /// without the permission.
    pub async fn empty_from_bin(
        &self,
        actor: &kampus_access::Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<()> {
        let scope: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select m.scope_id from {} b join {} m on m.id = b.course_module_id where b.course_module_id = $1",
            self.table("bin_item"),
            self.table("course_module")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let scope = scope.ok_or_else(|| kampus_common::Error::not_found("activities.not_in_bin"))?;
        self.access
            .require(
                actor,
                crate::permissions::MODULE_MANAGE,
                kampus_access::ScopeId::from_uuid(scope),
            )
            .await?;
        self.remove_for_good(id, super::principal(actor), services).await
    }

    /// Removes a course module with its scope, its files and what its type keeps of it, in one transaction.
    async fn remove_for_good(
        &self,
        id: ModuleId,
        actor: Option<uuid::Uuid>,
        services: &ServiceContext,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let module = self.stored_in(&mut tx, id, true).await?;
        let course: uuid::Uuid = sqlx::query_scalar(sql(format!(
            "select course_id from {} where course_module_id = $1",
            self.table("bin_item")
        )))
        .bind(id.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let around = Around {
            course: CourseId::from_uuid(course),
            before: None,
            actor,
            services,
        };
        self.tell_in(&mut tx, &module, around, |h| h.deleted).await?;
        let file: Option<uuid::Uuid> = sqlx::query(sql(format!(
            "select file_id from {} where course_module_id = $1",
            self.table("module_file")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .map(|r| r.get("file_id"));
        if let Some(file) = file {
            self.files.detach_in(&mut tx, FileId::from_uuid(file)).await?;
        }
        for file in self.content_files_of_in(&mut tx, id).await? {
            self.files.detach_in(&mut tx, FileId::from_uuid(file)).await?;
        }
        self.publish_in(&mut tx, crate::events::MODULE_PURGED, &module, None)
            .await?;
        self.access.delete_scope_in(&mut tx, module.scope).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }
}
