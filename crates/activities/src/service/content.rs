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
// -----------------------------------------------------------------------------//! What teachers write in a course module, with pictures and files inside: sanitised in one format, with its files kept
//! by the course module and read by whoever may open it. The settings of a type of the kind of content are kept here by
//! the core; a type that keeps texts of its own, such as the questions of a form, keeps them with
//! [`Activities::keep_content_in`] and nothing else.

use std::collections::{BTreeSet, HashMap};

use kampus_access::Actor;
use kampus_common::text::content;
use kampus_common::{Error, FieldError, Result};
use kampus_files::FileId;
use kampus_module::{ActivityTypeDeclaration, Identities, ServiceContext, ValueKind};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::lifecycle::Kept;
use crate::settings::files::CONTENT_AREA;
use crate::{Activities, ModuleId, sql};

/// A place of a course module where a teacher writes.
#[derive(Debug, Clone, Copy)]
pub struct ContentPlace<'p> {
    /// The course module.
    pub module: ModuleId,
    /// Which of its texts: the key of a setting, or what its type calls it, such as `question:<id>`. At most 100
    /// characters.
    pub place: &'p str,
}

/// A text of a course module that is copied or brought in, to be left as it is kept in its new place.
#[derive(Debug)]
pub struct PlacedText<'t> {
    /// Which of its texts it is, as in [`ContentPlace`].
    pub place: String,
    /// The text.
    pub html: &'t mut String,
}

/// The error of a text that names a file the person may not put there.
fn unknown_file(place: &str) -> Error {
    Error::validation(
        "activities.content_file_unknown",
        vec![FieldError::new(place.to_owned(), "file")],
    )
}

impl Activities {
    /// Keeps the files of a text written in a place of a course module, and returns the text as it is stored:
    /// sanitised, with each file its own. Files uploaded for it are attached, those it no longer names go, and one of
    /// another activity the writer may read, as when a part of a text is copied and pasted, is copied. The caller has
    /// checked that the writer may change the place.
    ///
    /// # Errors
    ///
    /// `validation` (`activities.content_file_unknown`) for a file that is neither the writer's nor readable to them.
    pub async fn keep_content_in(
        &self,
        conn: &mut PgConnection,
        at: ContentPlace<'_>,
        html: &str,
        writer: &Actor,
        services: &ServiceContext,
    ) -> Result<String> {
        let html = content::sanitise(html);
        let named = content::files(&html);
        let had: BTreeSet<Uuid> = self.content_files_in(&mut *conn, at).await?.into_iter().collect();
        if named.is_empty() && had.is_empty() {
            return Ok(html);
        }
        let mut copies = HashMap::new();
        let mut links = Vec::new();
        for file in named.difference(&had) {
            let kept = self
                .content_file_in(&mut *conn, at, *file, writer, services)
                .await?;
            if kept != *file {
                copies.insert(*file, kept);
            }
            links.push((kept, at.place));
        }
        self.link_contents_in(&mut *conn, at.module, &links).await?;
        for file in had.difference(&named) {
            self.unlink_content_in(&mut *conn, at, *file).await?;
        }
        Ok(content::with_files(&html, &copies))
    }

    /// The file a text will name for one it names now: itself when it was uploaded for it or is of the course module,
    /// or a copy of the one of another activity.
    async fn content_file_in(
        &self,
        conn: &mut PgConnection,
        at: ContentPlace<'_>,
        file: Uuid,
        writer: &Actor,
        services: &ServiceContext,
    ) -> Result<Uuid> {
        let owner: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "select course_module_id from {} where file_id = $1 limit 1",
            self.table("content_file")
        )))
        .bind(file)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        match owner {
            Some(owner) if owner == at.module.as_uuid() => Ok(file),
            Some(_) => {
                if !self.file_readable(Some(*writer), file, services).await? {
                    return Err(unknown_file(at.place));
                }
                let scope = self.scope_of_in(&mut *conn, at.module).await?;
                let copy = self
                    .files
                    .copy_attached_in(&mut *conn, FileId::from_uuid(file), scope)
                    .await?;
                Ok(copy.id.as_uuid())
            }
            None => self
                .files
                .attach_in(
                    &mut *conn,
                    FileId::from_uuid(file),
                    CONTENT_AREA,
                    super::principal(writer),
                )
                .await
                .map(|_| file)
                .map_err(|error| match error.kind() {
                    kampus_common::ErrorKind::Unavailable | kampus_common::ErrorKind::TooLarge => error,
                    _ => unknown_file(at.place),
                }),
        }
    }

    /// The files of a place.
    async fn content_files_in(&self, conn: &mut PgConnection, at: ContentPlace<'_>) -> Result<Vec<Uuid>> {
        sqlx::query_scalar(sql(format!(
            "select file_id from {} where course_module_id = $1 and place = $2",
            self.table("content_file")
        )))
        .bind(at.module.as_uuid())
        .bind(at.place)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Notes which files the places of a course module name.
    async fn link_contents_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
        links: &[(Uuid, &str)],
    ) -> Result<()> {
        if links.is_empty() {
            return Ok(());
        }
        let (files, places): (Vec<Uuid>, Vec<&str>) = links.iter().copied().unzip();
        sqlx::query(sql(format!(
            "insert into {} (file_id, place, course_module_id)
             select n.file, n.place, $3 from unnest($1::uuid[], $2::text[]) as n (file, place) on conflict do nothing",
            self.table("content_file")
        )))
        .bind(&files)
        .bind(&places)
        .bind(module.as_uuid())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Notes that a place no longer names a file, which goes when no other names it.
    async fn unlink_content_in(
        &self,
        conn: &mut PgConnection,
        at: ContentPlace<'_>,
        file: Uuid,
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "delete from {} where file_id = $1 and place = $2 and course_module_id = $3",
            self.table("content_file")
        )))
        .bind(file)
        .bind(at.place)
        .bind(at.module.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let used: bool = sqlx::query_scalar(sql(format!(
            "select exists(select 1 from {} where file_id = $1)",
            self.table("content_file")
        )))
        .bind(file)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if used {
            Ok(())
        } else {
            self.files.detach_in(conn, FileId::from_uuid(file)).await
        }
    }

    /// Keeps the files of every setting of the kind of content of a course module, and leaves in the settings the text
    /// as it is stored.
    pub(crate) async fn keep_content_settings_in(
        &self,
        conn: &mut PgConnection,
        (declared, module): (&'static ActivityTypeDeclaration, ModuleId),
        settings: &mut Kept,
        writer: &Actor,
        services: &ServiceContext,
    ) -> Result<()> {
        for PlacedText { place, html } in contents(declared, settings) {
            let at = ContentPlace {
                module,
                place: &place,
            };
            *html = self
                .keep_content_in(&mut *conn, at, html, writer, services)
                .await?;
        }
        Ok(())
    }

    /// Copies the files some texts name to the places of another course module, and leaves in each text the copies: for
    /// what goes with the copy of a course module. The texts are ones that were kept, so nothing is checked, and the
    /// number of queries does not grow with how many there are.
    ///
    /// # Errors
    ///
    /// `too_large` (`files.quota_exceeded`) when they no longer fit.
    pub async fn copy_contents_in(
        &self,
        conn: &mut PgConnection,
        to: ModuleId,
        texts: &mut [PlacedText<'_>],
    ) -> Result<()> {
        let named: Vec<Uuid> = texts.iter().flat_map(|t| content::files(t.html)).collect();
        if named.is_empty() {
            return Ok(());
        }
        let there = self.files.stored_among_in(&mut *conn, &named).await?;
        let there: Vec<FileId> = there.iter().filter(|f| f.attached).map(|f| f.id).collect();
        let scope = self.scope_of_in(&mut *conn, to).await?;
        let copies: HashMap<Uuid, Uuid> = self
            .files
            .copy_attached_among_in(&mut *conn, &there, scope)
            .await?
            .into_iter()
            .map(|(source, copy)| (source.as_uuid(), copy.id.as_uuid()))
            .collect();
        let mut links = Vec::new();
        for text in texts {
            for file in content::files(text.html) {
                links.extend(copies.get(&file).map(|copy| (*copy, text.place.as_str())));
            }
            *text.html = content::with_files(text.html, &copies);
        }
        self.link_contents_in(conn, to, &links).await
    }

    /// Keeps texts that were brought from an export in places of a course module: sanitised, with the files they named
    /// there changed for those that came with them, which are attached. One that did not come is named by nothing.
    ///
    /// # Errors
    ///
    /// Those of attaching a file.
    pub async fn import_contents_in(
        &self,
        conn: &mut PgConnection,
        to: ModuleId,
        texts: &mut [PlacedText<'_>],
        identities: &Identities,
    ) -> Result<()> {
        let mut here = HashMap::new();
        let mut links = Vec::new();
        for text in texts {
            *text.html = content::sanitise(text.html);
            for exported in content::files(text.html) {
                let brought = identities.get(Identities::FILE, exported);
                links.extend(brought.map(|file| (file, text.place.as_str())));
                here.insert(exported, brought.unwrap_or_else(Uuid::nil));
            }
            *text.html = content::with_files(text.html, &here);
        }
        let files: Vec<FileId> = links.iter().map(|(file, _)| FileId::from_uuid(*file)).collect();
        self.files
            .attach_among_in(&mut *conn, &files, CONTENT_AREA, None)
            .await?;
        self.link_contents_in(conn, to, &links).await
    }

    /// The files every text of a course module names.
    pub(crate) async fn content_files_of_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
    ) -> Result<Vec<Uuid>> {
        sqlx::query_scalar(sql(format!(
            "select distinct file_id from {} where course_module_id = $1 order by file_id",
            self.table("content_file")
        )))
        .bind(module.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)
    }
}

/// The settings of a course module that are content, each in the place its key names.
pub(crate) fn contents<'s>(
    declared: &'static ActivityTypeDeclaration,
    settings: &'s mut Kept,
) -> Vec<PlacedText<'s>> {
    let of_content = settings.iter_mut().filter_map(|(key, value)| {
        let setting = declared
            .settings
            .iter()
            .find(|s| s.key == key && matches!(s.kind, ValueKind::Content { .. }))?;
        match value {
            Value::String(html) => Some(PlacedText {
                place: setting.key.to_owned(),
                html,
            }),
            _ => None,
        }
    });
    of_content.collect()
}
