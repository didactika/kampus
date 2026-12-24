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

//! The service of the folder: the tree as a person finds it, and the changes of whoever keeps its files. It asks
//! activities for the course module as the person sees it, so what hides or closes an activity holds here too.

mod archive;
mod edit;
pub(crate) mod life;
pub mod path;

use kampus_access::{Access, Actor};
use kampus_activities::{Activities, Module, ModuleId};
use kampus_common::{Result, Timestamp};
use kampus_db::Database;
use kampus_files::{FileId, Files};
use kampus_module::ServiceContext;
use kampus_settings::Settings;
use sqlx::Row;

use crate::module::NAME;
use crate::permissions::FILES_MANAGE;
use crate::settings::activities::{ARCHIVE, EXPANDED};
use crate::settings::campus::ARCHIVE_MAX;
use crate::{Archive, Entry, EntryId, Folder};

pub use archive::Download;
pub use edit::Added;

/// The most files and folders inside one: a list a person can go through, sent whole.
pub const MAX_ENTRIES: i64 = 2_000;

/// The folders of an installation.
#[derive(Debug, Clone)]
pub struct Folders {
    /// The database of the installation.
    db: Database,
    /// Access, for checks.
    access: Access,
    /// Activities, which has the course modules.
    activities: Activities,
    /// Files, which keeps what is inside.
    files: Files,
    /// Settings, which tells how much a campus sends at once.
    settings: Settings,
}

/// Adds the folders to the services of the process.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let folders = Folders {
        db: context.service()?,
        access: context.service()?,
        activities: context.service()?,
        files: context.service()?,
        settings: context.service()?,
    };
    Ok(context.with(folders))
}

/// Wraps SQL built by this plugin as audited: only quoted, prefixed table names are interpolated, and every value is
/// bound.
pub(crate) fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}

/// A setting of a folder that is on or off, on when it was never written.
fn on(module: &Module, key: &str) -> bool {
    module
        .settings
        .get(key)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true)
}

impl Folders {
    /// The quoted name of the table of entries.
    pub(crate) fn table(&self) -> String {
        format!("{}.\"entry\"", self.db.prefix().schema(NAME))
    }

    /// A folder as the actor finds it.
    ///
    /// # Errors
    ///
    /// `not_found` when they do not see it, `permission_denied` when they may not open it yet.
    pub async fn folder(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Folder> {
        let module = self.activities.opened(actor, id, NAME, services).await?.module;
        self.found(actor, &module).await
    }

    /// A folder already opened, as the actor finds it.
    async fn found(&self, actor: &Actor, module: &Module) -> Result<Folder> {
        let entries = self.entries(module.id).await?;
        let size = entries.iter().filter_map(|e| e.size).sum();
        let archive = if !on(module, ARCHIVE) || entries.iter().all(|e| e.file.is_none()) {
            Archive::Off
        } else {
            let limit = self.settings.resolve(ARCHIVE_MAX, module.scope).await?.value;
            match limit.as_i64().unwrap_or_default() {
                0 => Archive::Off,
                most if size > most.saturating_mul(1024 * 1024) => Archive::TooLarge,
                _ => Archive::Offered,
            }
        };
        let manages = self
            .access
            .check(actor, FILES_MANAGE, module.scope)
            .await?
            .allowed;
        Ok(Folder {
            entries,
            expanded: on(module, EXPANDED),
            archive,
            size,
            manages,
        })
    }

    /// What is inside a folder, by path, with what files knows of each.
    async fn entries(&self, id: ModuleId) -> Result<Vec<Entry>> {
        let rows = sqlx::query(sql(format!(
            "select id, path, file_id, created_at from {} where course_module_id = $1 order by path collate \"C\"",
            self.table()
        )))
        .bind(id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let ids: Vec<_> = rows
            .iter()
            .filter_map(|r| r.get::<Option<uuid::Uuid>, _>("file_id"))
            .map(FileId::from_uuid)
            .collect();
        let mut files: std::collections::HashMap<_, _> = self
            .files
            .files_among(&ids)
            .await?
            .into_iter()
            .map(|f| (f.id.as_uuid(), f))
            .collect();
        Ok(rows
            .iter()
            .map(|row| {
                let file = row
                    .get::<Option<uuid::Uuid>, _>("file_id")
                    .and_then(|id| files.remove(&id));
                Entry {
                    id: EntryId::from_uuid(row.get("id")),
                    path: row.get("path"),
                    file: file.as_ref().map(|f| f.id),
                    media_type: file.as_ref().map(|f| f.media_type.clone()),
                    size: file.as_ref().map(|f| f.size),
                    created_at: Timestamp::from_offset_date_time(row.get("created_at")),
                }
            })
            .collect())
    }

    /// Whether a person, or a visitor of the campus when there is none, may read a file: when they may open the folder
    /// that has it.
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
            "select course_module_id from {} where file_id = $1",
            self.table()
        )))
        .bind(file)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        match owner {
            Some(owner) => {
                self.activities
                    .readable_by(reader, ModuleId::from_uuid(owner), services)
                    .await
            }
            None => Ok(false),
        }
    }
}
