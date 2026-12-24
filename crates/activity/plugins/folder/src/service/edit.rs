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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The changes of what is inside a folder. Those of one folder go one after another, so two people who keep it at the
//! same time never leave a file without its folder nor two with one name.

use kampus_access::Actor;
use kampus_activities::{Module, ModuleId};
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_files::FileId;
use kampus_module::ServiceContext;
use serde::Deserialize;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::path::{MAX_PATH, checked, name_of, numbered, parents, within};
use super::{Folders, MAX_ENTRIES, sql};
use crate::module::NAME;
use crate::permissions::FILES_MANAGE;
use crate::settings::files::AREA;
use crate::{Entry, EntryId};

/// How many names are tried for a file whose own is taken.
const TRIES: usize = 200;

/// What is added to a folder.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Added {
    /// The path of the folder it goes in, which is made when it is not there; the first level when it is empty.
    #[serde(default)]
    pub folder: String,
    /// The name of a new folder; for a file, the name it has here, or else its own.
    #[serde(default)]
    pub name: Option<String>,
    /// The file, sent to the area of folders; none for a folder.
    #[serde(default)]
    pub file: Option<FileId>,
}

/// An entry that is not there.
fn unknown() -> Error {
    Error::not_found("activity_folder.entry_not_found")
}

/// A name that something else has.
fn taken(path: &str) -> Error {
    Error::conflict("activity_folder.name_taken").with_param("path", path.to_owned())
}

/// A path that is longer than any may be.
fn too_long() -> Error {
    Error::validation(
        "activity_folder.path_invalid",
        vec![FieldError::new("path", "max_length")],
    )
}

/// The person behind an actor.
const fn person(actor: &Actor) -> Option<Uuid> {
    match actor {
        Actor::Principal(principal) => Some(principal.as_uuid()),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}

impl Folders {
    /// The course module of a folder, for an actor who keeps its files.
    async fn kept(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Module> {
        let module = self.activities.opened(actor, id, NAME, services).await?.module;
        self.access.require(actor, FILES_MANAGE, module.scope).await?;
        Ok(module)
    }

    /// Waits for the other changes of a folder to end.
    async fn lock_in(conn: &mut PgConnection, id: ModuleId) -> Result<()> {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("{NAME}.{id}"))
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// Adds a file or a folder; a file whose name is taken is numbered. Needs `activity_folder.files.manage`.
    ///
    /// # Errors
    ///
    /// Those of opening the folder; `validation` (`activity_folder.path_invalid`) for a name no system keeps, and
    /// (`activity_folder.too_many`) for more than [`MAX_ENTRIES`]; `conflict` (`activity_folder.name_taken`) for a
    /// folder that is there, and (`activity_folder.not_a_folder`) inside a file; and those of attaching a file.
    pub async fn add(
        &self,
        actor: &Actor,
        id: ModuleId,
        added: Added,
        services: &ServiceContext,
    ) -> Result<Entry> {
        self.kept(actor, id, services).await?;
        if !added.folder.is_empty() {
            checked(&added.folder)?;
        }
        let mut tx = self.db.begin().await?;
        Self::lock_in(&mut tx, id).await?;
        let file = match added.file {
            Some(file) => Some(self.files.attach_in(&mut tx, file, AREA, person(actor)).await?),
            None => None,
        };
        let name = match (added.name, &file) {
            (Some(name), _) => name,
            (None, Some(file)) => name_of(&file.name),
            (None, None) => String::new(),
        };
        if name.contains('/') {
            return Err(Error::validation(
                "activity_folder.path_invalid",
                vec![FieldError::new("path", "format")],
            ));
        }
        let path = within(&added.folder, &name);
        checked(&path).map_err(|e| if name.is_empty() { required() } else { e })?;
        self.folders_of_in(&mut tx, id, &path).await?;
        let entry = EntryId::generate();
        let of_file = file.as_ref().map(|f| f.id.as_uuid());
        let mut found = self.insert_in(&mut tx, id, (entry, &path), of_file).await?;
        if found.is_none() && file.is_some() {
            for n in 2..TRIES {
                let next = numbered(&path, n);
                checked(&next)?;
                found = self.insert_in(&mut tx, id, (entry, &next), of_file).await?;
                if found.is_some() {
                    break;
                }
            }
        }
        let (path, created_at) = found.ok_or_else(|| taken(&path))?;
        self.not_too_many_in(&mut tx, id).await?;
        if let Some(file) = &file {
            self.name_file_in(&mut tx, file.id, &path).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(Entry {
            id: entry,
            path,
            file: file.as_ref().map(|f| f.id),
            size: file.as_ref().map(|f| f.size),
            media_type: file.map(|f| f.media_type),
            created_at,
        })
    }

    /// Gives a file or a folder another path, with everything inside: another name, another place or both. Needs
    /// `activity_folder.files.manage`.
    ///
    /// # Errors
    ///
    /// As [`Folders::add`]; `not_found` for one that is not there, and `validation`
    /// (`activity_folder.inside_itself`) for a folder that would go inside itself.
    pub async fn move_entry(
        &self,
        actor: &Actor,
        id: ModuleId,
        entry: EntryId,
        to: &str,
        services: &ServiceContext,
    ) -> Result<()> {
        self.kept(actor, id, services).await?;
        checked(to)?;
        let mut tx = self.db.begin().await?;
        Self::lock_in(&mut tx, id).await?;
        let (from, file) = self.entry_in(&mut tx, id, entry).await?;
        if from == to {
            return Ok(());
        }
        if to.strip_prefix(&from).is_some_and(|rest| rest.starts_with('/')) {
            return Err(Error::validation(
                "activity_folder.inside_itself",
                vec![FieldError::new("path", "other")],
            ));
        }
        let (there, longest): (bool, i32) = sqlx::query(sql(format!(
            "select coalesce(bool_or(path = $3), false) as there,
                    coalesce(max(char_length(path)) filter (where path = $2 or starts_with(path, $2 || '/')), 0) as longest
             from {} where course_module_id = $1",
            self.table()
        )))
        .bind(id.as_uuid())
        .bind(&from)
        .bind(to)
        .fetch_one(&mut *tx)
        .await
        .map(|row| (row.get("there"), row.get("longest")))
        .map_err(kampus_db::classify)?;
        if there {
            return Err(taken(to));
        }
        let inside = usize::try_from(longest)
            .unwrap_or(0)
            .saturating_sub(from.chars().count());
        if to.chars().count() + inside > MAX_PATH {
            return Err(too_long());
        }
        self.folders_of_in(&mut tx, id, to).await?;
        sqlx::query(sql(format!(
            "update {} set path = $3 || substr(path, char_length($2) + 1)
             where course_module_id = $1 and (path = $2 or starts_with(path, $2 || '/'))",
            self.table()
        )))
        .bind(id.as_uuid())
        .bind(&from)
        .bind(to)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.not_too_many_in(&mut tx, id).await?;
        if let Some(file) = file {
            self.name_file_in(&mut tx, file, to).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Deletes a file, or a folder with everything inside. Needs `activity_folder.files.manage`.
    ///
    /// # Errors
    ///
    /// Those of opening the folder, and `not_found` for one that is not there.
    pub async fn delete(
        &self,
        actor: &Actor,
        id: ModuleId,
        entry: EntryId,
        services: &ServiceContext,
    ) -> Result<()> {
        self.kept(actor, id, services).await?;
        let mut tx = self.db.begin().await?;
        Self::lock_in(&mut tx, id).await?;
        let (path, _) = self.entry_in(&mut tx, id, entry).await?;
        let files: Vec<Option<Uuid>> = sqlx::query_scalar(sql(format!(
            "delete from {} where course_module_id = $1 and (path = $2 or starts_with(path, $2 || '/'))
             returning file_id",
            self.table()
        )))
        .bind(id.as_uuid())
        .bind(&path)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        for file in files.into_iter().flatten() {
            self.files.detach_in(&mut tx, FileId::from_uuid(file)).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Where an entry is, and its file.
    async fn entry_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        entry: EntryId,
    ) -> Result<(String, Option<FileId>)> {
        let row = sqlx::query(sql(format!(
            "select path, file_id from {} where course_module_id = $1 and id = $2",
            self.table()
        )))
        .bind(id.as_uuid())
        .bind(entry.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(unknown)?;
        let file: Option<Uuid> = row.get("file_id");
        Ok((row.get("path"), file.map(FileId::from_uuid)))
    }

    /// Makes the folders a path is in, those that are not there.
    async fn folders_of_in(&self, conn: &mut PgConnection, id: ModuleId, path: &str) -> Result<()> {
        let folders: Vec<&str> = parents(path).collect();
        if folders.is_empty() {
            return Ok(());
        }
        let ids: Vec<Uuid> = folders.iter().map(|_| EntryId::generate().as_uuid()).collect();
        sqlx::query(sql(format!(
            "insert into {} (id, course_module_id, path) select n.id, $1, n.path from unnest($2::uuid[], $3::text[]) n(id, path)
             on conflict (course_module_id, path) do nothing",
            self.table()
        )))
        .bind(id.as_uuid())
        .bind(&ids)
        .bind(&folders)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let file: Option<String> = sqlx::query_scalar(sql(format!(
            "select path from {} where course_module_id = $1 and path = any($2) and file_id is not null limit 1",
            self.table()
        )))
        .bind(id.as_uuid())
        .bind(&folders)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        file.map_or(Ok(()), |path| {
            Err(Error::conflict("activity_folder.not_a_folder").with_param("path", path))
        })
    }

    /// Writes an entry down; none when something has its path.
    async fn insert_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        (entry, path): (EntryId, &str),
        file: Option<Uuid>,
    ) -> Result<Option<(String, Timestamp)>> {
        let created: Option<time::OffsetDateTime> = sqlx::query_scalar(sql(format!(
            "insert into {} (id, course_module_id, path, file_id) values ($1, $2, $3, $4)
             on conflict (course_module_id, path) do nothing returning created_at",
            self.table()
        )))
        .bind(entry.as_uuid())
        .bind(id.as_uuid())
        .bind(path)
        .bind(file)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(created.map(|at| (path.to_owned(), Timestamp::from_offset_date_time(at))))
    }

    /// Refuses a folder with more than it may have, counting what the change added.
    async fn not_too_many_in(&self, conn: &mut PgConnection, id: ModuleId) -> Result<()> {
        let count: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where course_module_id = $1",
            self.table()
        )))
        .bind(id.as_uuid())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        if count > MAX_ENTRIES {
            return Err(
                Error::conflict("activity_folder.too_many").with_param("max", MAX_ENTRIES.to_string())
            );
        }
        Ok(())
    }

    /// Gives a file the name of its path, so it is saved with it.
    async fn name_file_in(&self, conn: &mut PgConnection, file: FileId, path: &str) -> Result<()> {
        let name = path.rsplit('/').next().unwrap_or(path);
        self.files.rename_in(conn, file, name).await
    }
}

/// A name nobody wrote.
fn required() -> Error {
    Error::validation(
        "activity_folder.path_invalid",
        vec![FieldError::new("path", "required")],
    )
}
