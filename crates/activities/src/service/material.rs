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

//! Materials: the file of a course module of the `activities.file` type, owned through this module's own
//! link table and read by whoever sees the course module; and copying a course module with what it keeps.

use kampus_access::Actor;
use kampus_common::{Error, FieldError, Result};
use kampus_courses::{Place, SectionId};
use kampus_files::FileId;
use kampus_module::{ServiceContext, feature};
use sqlx::PgConnection;

use super::content::{ContentPlace, contents};
use super::lifecycle::Around;
use super::principal;
use crate::permissions::MODULE_MANAGE;
use crate::settings::files::MATERIAL_AREA;
use crate::settings::types::FILE;
use crate::{Activities, Module, ModuleFields, ModuleId, ModuleState, Restricted, sql};

impl Activities {
    /// The file of a course module the actor sees, if it has one.
    ///
    /// # Errors
    ///
    /// `not_found` for a course module the actor does not see.
    pub async fn module_file(&self, actor: &Actor, id: ModuleId) -> Result<Option<FileId>> {
        self.module(actor, id).await?;
        self.file_of(id).await
    }

    /// The file of a course module, whoever asks.
    pub(super) async fn file_of(&self, id: ModuleId) -> Result<Option<FileId>> {
        let file: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select file_id from {} where course_module_id = $1",
            self.table("module_file")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(file.map(FileId::from_uuid))
    }

    /// Makes a file the person uploaded into `activities.material` the file of a course module of the file
    /// type, replacing the one it had; needs `activities.module.manage` in it.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation` (`activities.not_a_file_material`) for a course
    /// module of another type, and those of attaching a file.
    pub async fn set_module_file(&self, actor: &Actor, id: ModuleId, file: FileId) -> Result<FileId> {
        let mut tx = self.db.begin().await?;
        let stored = self.stored_in(&mut tx, id, true).await?;
        self.access
            .require_in(&mut tx, actor, MODULE_MANAGE, stored.scope)
            .await?;
        if stored.type_code != FILE {
            return Err(Error::validation(
                "activities.not_a_file_material",
                vec![FieldError::new("type", "file")],
            ));
        }
        if stored.state != ModuleState::Active {
            return Err(Error::conflict("activities.module_in_bin"));
        }
        let old: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select file_id from {} where course_module_id = $1 for update",
            self.table("module_file")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.files
            .attach_in(&mut tx, file, MATERIAL_AREA, principal(actor))
            .await?;
        if let Some(old) = old {
            self.files.detach_in(&mut tx, FileId::from_uuid(old)).await?;
        }
        self.own_file_in(&mut tx, id, file).await?;
        sqlx::query(sql(format!(
            "update {} set version = version + 1 where id = $1",
            self.table("course_module")
        )))
        .bind(id.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let updated = self.stored_in(&mut tx, id, false).await?;
        self.publish_in(&mut tx, crate::events::MODULE_UPDATED, &updated, principal(actor))
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(file)
    }

    /// Whether a person, or a visitor of the campus when there is none, may read a file of a material or one
    /// inside a text: when they see the course module that owns it and meet its access conditions.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn file_readable(
        &self,
        reader: Option<Actor>,
        file: uuid::Uuid,
        services: &ServiceContext,
    ) -> Result<bool> {
        let owner: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select course_module_id from {} where file_id = $1
             union select course_module_id from {} where file_id = $1 limit 1",
            self.table("module_file"),
            self.table("content_file")
        )))
        .bind(file)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        match owner {
            Some(owner) => {
                self.readable_by(reader, ModuleId::from_uuid(owner), services)
                    .await
            }
            None => Ok(false),
        }
    }

    /// Whether a person, or a visitor of the campus when there is none, may read what is inside a course module: when
    /// they see it and meet its access conditions. For the modules that keep files of their own for it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course module, `unavailable` when the database fails.
    pub async fn readable_by(
        &self,
        reader: Option<Actor>,
        module: ModuleId,
        services: &ServiceContext,
    ) -> Result<bool> {
        let module = self.stored(module).await?;
        let reader = if let Some(reader) = reader {
            reader
        } else {
            let course = self.course_of_module(module.id).await?;
            Actor::Visitor(self.courses.course(course).await?.campus)
        };
        if !self.visible_to(&reader, &module).await? {
            return Ok(false);
        }
        Ok(self.availability(&reader, &module, services).await?.available)
    }

    /// Copies a course module to a place in a section with what teachers prepared in it: its settings and its texts, its
    /// files as files of its own, what its type and the other modules keep of it, its group mode and the like, in the
    /// same campus the changes of permissions made on it, and in the same course its access conditions. What people did
    /// stays with the original. Needs `activities.module.manage` in both places, as a copy shows all a teacher wrote;
    /// it is one transaction.
    ///
    /// # Errors
    ///
    /// Those of adding a course module, `not_found` for one the actor does not see, and `conflict`
    /// (`activities.copy_unsupported`) for a type whose course modules are not copied.
    pub async fn copy_module(
        &self,
        actor: &Actor,
        id: ModuleId,
        section: SectionId,
        place: Place<ModuleId>,
        services: &ServiceContext,
    ) -> Result<Module> {
        let source = self.module(actor, id).await?;
        self.access
            .require_while_frozen(actor, MODULE_MANAGE, source.scope)
            .await?;
        let target = self.courses.section(section).await?;
        self.access.require(actor, MODULE_MANAGE, target.scope).await?;
        let declared = self.enabled_type(&source.type_code).await?;
        if !declared.has(feature::COPY) {
            return Err(Error::conflict("activities.copy_unsupported"));
        }
        let from = self.courses.section(source.section).await?.course;
        let same_campus = from == target.course
            || self.courses.course(from).await?.campus == self.courses.course(target.course).await?.campus;
        let conditions = if from == target.course {
            self.stored_conditions(Restricted::Module(id), services).await?
        } else {
            None
        };
        let fields = ModuleFields {
            title: source.title.clone(),
            on_course_page: source.on_course_page,
            visibility: source.visibility,
            settings: source.settings.clone(),
        };
        let file = self.file_of(id).await?;
        let mut tx = self.db.begin().await?;
        let (new, mut settings) = self
            .insert_module_in(&mut tx, (&target, declared), fields, place)
            .await?;
        for (place, html) in contents(declared, &mut settings) {
            let to = ContentPlace { module: new, place };
            *html = self.copy_content_in(&mut tx, to, html).await?;
        }
        self.write_settings_in(&mut tx, new, &settings).await?;
        let created = self.stored_in(&mut tx, new, false).await?;
        if let Some(file) = file {
            let copy = self.files.copy_attached_in(&mut tx, file, created.scope).await?;
            self.own_file_in(&mut tx, new, copy.id).await?;
        }
        let own = self.courses.own_settings_in(&mut tx, source.scope).await?;
        self.courses
            .carry_settings_in(&mut tx, created.scope, &own)
            .await?;
        if same_campus {
            self.access
                .copy_overrides_in(&mut tx, actor, source.scope, created.scope)
                .await?;
        }
        if let Some(conditions) = conditions {
            self.write_tree_in(
                &mut tx,
                Restricted::Module(new),
                &conditions,
                target.course,
                services,
            )
            .await?;
        }
        let around = Around {
            course: target.course,
            actor: principal(actor),
            services,
        };
        self.tell_copied_in(&mut tx, (&source, from), &created, around)
            .await?;
        self.publish_in(&mut tx, crate::events::MODULE_CREATED, &created, principal(actor))
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(created)
    }

    /// Notes the file of a course module, in place of the one it had.
    pub(super) async fn own_file_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        file: FileId,
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {} (course_module_id, file_id) values ($1, $2)
             on conflict (course_module_id) do update set file_id = excluded.file_id",
            self.table("module_file")
        )))
        .bind(id.as_uuid())
        .bind(file.as_uuid())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
