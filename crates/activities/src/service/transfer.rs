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
// -----------------------------------------------------------------------------//! Taking a course module out and bringing it in: in a form of its own, that names nothing of the database, so the copy
//! of a course is read by another campus and by later versions. The core takes out what every course module has, and
//! the type and each module that keeps something about it add their part, each in a format with its version. The bytes
//! of the files are not here: whoever keeps the copy takes them with the list of files, and stores them again before
//! bringing the course module in.

use std::collections::BTreeMap;

use kampus_access::Actor;
use kampus_common::{Error, Result};
use kampus_courses::{Place, SectionId, Visibility};
use kampus_files::FileId;
use kampus_module::{ACTIVITY_CONTRACT, Identities, ModuleExport, ModuleImport, ServiceContext};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::content::contents;
use super::lifecycle::{Around, Kept};
use super::principal;
use crate::permissions::MODULE_MANAGE;
use crate::settings::files::MATERIAL_AREA;
use crate::{Activities, Exception, Module, ModuleFields, ModuleId, Target, Values, sql};

/// A course module taken out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exported {
    /// The version of the contract of activities it was written with.
    pub contract: u32,
    /// Which course module it was.
    pub module: Uuid,
    /// Its type.
    #[serde(rename = "type")]
    pub type_code: String,
    /// Its title.
    pub title: String,
    /// When people see it.
    pub visibility: Visibility,
    /// Whether it is listed in the content of the course.
    pub on_course_page: bool,
    /// What its type keeps for it.
    pub settings: Kept,
    /// What its scope sets of its own, such as how its groups work.
    pub own_settings: Kept,
    /// The file of a material.
    pub file: Option<Uuid>,
    /// Its exceptions for groups; those of people go with what people did.
    pub exceptions: Vec<ExportedException>,
    /// What its type and the other modules keep of it, by the name of each.
    pub parts: BTreeMap<String, Part>,
    /// Every file it names.
    pub files: Vec<ExportedFile>,
}

/// What a module keeps of a course module, in its own format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Part {
    /// The version of the format.
    pub format: u32,
    /// The data.
    pub data: Value,
}

/// An exception taken out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportedException {
    /// Whom it is for.
    pub target: Target,
    /// What it changes.
    #[serde(flatten)]
    pub values: Values,
    /// Why it was granted.
    pub reason: Option<String>,
}

impl From<Exception> for ExportedException {
    fn from(exception: Exception) -> Self {
        Self {
            target: exception.target,
            values: exception.values,
            reason: exception.reason,
        }
    }
}

/// A file a course module names, without its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedFile {
    /// The file.
    pub id: Uuid,
    /// The area it belongs to, where it is stored again.
    pub area: String,
    /// Its name.
    pub name: String,
    /// Its media type.
    pub media_type: String,
    /// Its size in bytes.
    pub size: i64,
}

/// The error of an export a newer build wrote.
pub(super) fn too_new(part: &str) -> Error {
    Error::conflict("activities.export_too_new").with_param("part", part.to_owned())
}

impl Activities {
    /// Takes a course module out as its teachers prepared it; needs `activities.module.manage` in it. It is read in one
    /// transaction, so it is whole as of one moment. What people did goes apart, with [`Activities::export_people`].
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, and those of the modules that keep something about it.
    pub async fn export_module(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<Exported> {
        let mut tx = self.reading().await?;
        let module = self.stored_in(&mut tx, id, false).await?;
        self.access
            .require_while_frozen_in(&mut tx, actor, MODULE_MANAGE, module.scope)
            .await?;
        let mut files = self.content_files_of_in(&mut tx, id).await?;
        let file: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "select file_id from {} where course_module_id = $1",
            self.table("module_file")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        files.extend(file);
        let mut parts = BTreeMap::new();
        for (name, hooks) in self.hooks_of(&module.type_code) {
            if let Some(export) = hooks.export {
                let data = export(ModuleExport {
                    module: id.as_uuid(),
                    type_code: &module.type_code,
                    files: &mut files,
                    conn: &mut tx,
                    services,
                })
                .await?;
                parts.insert(
                    name.to_owned(),
                    Part {
                        format: hooks.format,
                        data,
                    },
                );
            }
        }
        let exceptions = self
            .group_exceptions_in(&mut tx, id)
            .await?
            .into_iter()
            .map(ExportedException::from)
            .collect();
        let own_settings = self.courses.own_settings_in(&mut tx, module.scope).await?;
        let files = self.exported_files_in(&mut tx, &files).await?;
        Ok(Exported {
            contract: ACTIVITY_CONTRACT,
            module: id.as_uuid(),
            type_code: module.type_code,
            title: module.title,
            visibility: module.visibility,
            on_course_page: module.on_course_page,
            settings: module.settings,
            own_settings,
            file,
            exceptions,
            parts,
            files,
        })
    }

    /// A transaction that only reads, as of one moment.
    pub(super) async fn reading(&self) -> Result<kampus_db::Transaction> {
        let mut tx = self.db.begin().await?;
        sqlx::query("set transaction isolation level repeatable read, read only")
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        Ok(tx)
    }

    /// Files as an export lists them.
    pub(super) async fn exported_files_in(
        &self,
        conn: &mut PgConnection,
        files: &[Uuid],
    ) -> Result<Vec<ExportedFile>> {
        let files = self.files.stored_among_in(conn, files).await?;
        Ok(files
            .into_iter()
            .map(|f| ExportedFile {
                id: f.id.as_uuid(),
                area: f.area,
                name: f.name,
                media_type: f.media_type,
                size: f.size,
            })
            .collect())
    }

    /// Brings a course module into a section, at a place among its course modules; needs `activities.module.manage` in
    /// the section. The files it names were stored again, each in its area and attached to nothing, and `identities`
    /// tells what each person, group and file is here; the course module is noted in it, for those that name it. What
    /// belongs to a person, a group or a file that did not come is left out, as is a setting the type no longer has.
    ///
    /// # Errors
    ///
    /// Those of adding a course module, and `conflict` (`activities.export_too_new`) for one that a newer version
    /// wrote.
    pub async fn import_module(
        &self,
        actor: &Actor,
        (section, place): (SectionId, Place<ModuleId>),
        exported: &Exported,
        identities: &mut Identities,
        services: &ServiceContext,
    ) -> Result<Module> {
        let section = self.courses.section(section).await?;
        self.access.require(actor, MODULE_MANAGE, section.scope).await?;
        let declared = self.enabled_type(&exported.type_code).await?;
        if exported.contract > ACTIVITY_CONTRACT {
            return Err(too_new("contract"));
        }
        let hooks = self.hooks_of(&exported.type_code);
        for (name, hooks) in &hooks {
            if exported.parts.get(*name).is_some_and(|p| p.format > hooks.format) {
                return Err(too_new(name));
            }
        }
        let settings = exported
            .settings
            .iter()
            .filter(|(key, value)| {
                declared
                    .settings
                    .iter()
                    .any(|s| s.key == key.as_str() && s.kind.accepts(value))
            })
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let fields = ModuleFields {
            title: exported.title.clone(),
            on_course_page: exported.on_course_page,
            visibility: exported.visibility,
            settings,
        };
        let mut tx = self.db.begin().await?;
        let (new, mut settings) = self
            .insert_module_in(&mut tx, (&section, declared), fields, place)
            .await?;
        identities.insert(Identities::MODULE, exported.module, new.as_uuid());
        let mut texts = contents(declared, &mut settings);
        self.import_contents_in(&mut tx, new, &mut texts, identities)
            .await?;
        self.write_settings_in(&mut tx, new, &settings).await?;
        let created = self.stored_in(&mut tx, new, false).await?;
        if let Some(file) = exported.file.and_then(|f| identities.get(Identities::FILE, f)) {
            let file = FileId::from_uuid(file);
            self.files.attach_in(&mut tx, file, MATERIAL_AREA, None).await?;
            self.own_file_in(&mut tx, new, file).await?;
        }
        self.courses
            .carry_settings_in(&mut tx, created.scope, &exported.own_settings)
            .await?;
        self.import_exceptions_in(&mut tx, new, &exported.exceptions, identities)
            .await?;
        let around = Around {
            course: section.course,
            before: None,
            actor: principal(actor),
            services,
        };
        self.tell_in(&mut tx, &created, around, |h| h.created).await?;
        for (name, hooks) in &hooks {
            if let (Some(import), Some(part)) = (hooks.import, exported.parts.get(*name)) {
                import(ModuleImport {
                    into: around.change(&mut tx, &created),
                    data: &part.data,
                    format: part.format,
                    identities: &mut *identities,
                })
                .await?;
            }
        }
        self.publish_in(&mut tx, crate::events::MODULE_CREATED, &created, principal(actor))
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(created)
    }

    /// Writes exceptions that came with a course module, for the people and the groups that are here.
    pub(super) async fn import_exceptions_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
        exceptions: &[ExportedException],
        identities: &Identities,
    ) -> Result<()> {
        let rows: Vec<Value> = exceptions
            .iter()
            .filter_map(|exception| {
                let (person, group) = match exception.target {
                    Target::Person(p) => (Some(identities.get(Identities::ACCOUNT, p.as_uuid())?), None),
                    Target::Group(g) => (None, Some(identities.get(Identities::GROUP, g.as_uuid())?)),
                };
                let values = &exception.values;
                Some(json!({
                    "id": Uuid::now_v7(), "account_id": person, "group_id": group, "opens_at": values.opens_at,
                    "closes_at": values.closes_at, "due_at": values.due_at, "cutoff_at": values.cutoff_at,
                    "time_limit_seconds": values.time_limit_seconds, "attempts": values.attempts,
                    "reason": exception.reason,
                }))
            })
            .collect();
        if rows.is_empty() {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "insert into {t} (id, course_module_id, account_id, group_id, opens_at, closes_at, due_at, cutoff_at,
             time_limit_seconds, attempts, reason)
             select r.id, $1, r.account_id, r.group_id, r.opens_at, r.closes_at, r.due_at, r.cutoff_at,
                 r.time_limit_seconds, r.attempts, r.reason from jsonb_populate_recordset(null::{t}, $2) r
             on conflict do nothing",
            t = self.table("exception")
        )))
        .bind(module.as_uuid())
        .bind(json!(rows))
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
