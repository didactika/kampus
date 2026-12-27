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

//! The folders of a bank. A folder that is deleted leaves what it had in the one it was in.

use kampus_access::{Actor, ScopeId, ScopeKind};
use kampus_common::{Error, FieldError, Result};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::unknown_folder;
use crate::{Bank, Folder, FolderFields, Questions, TypeOffered, sql};

/// The most folders of a bank.
const MOST: i64 = 500;

/// The most characters of the name of a folder.
const LONGEST: usize = 200;

/// The most tags a bank tells.
const TAGS: i64 = 500;

/// The name of a folder as it is kept.
fn named(name: &str) -> Result<String> {
    let name = name.replace('\0', "").trim().to_owned();
    let rule = match name.chars().count() {
        0 => "required",
        long if long > LONGEST => "max_length",
        _ => return Ok(name),
    };
    let wrong = vec![FieldError::new("name", rule)];
    Err(Error::validation("questions.folder_invalid", wrong))
}

impl Questions {
    /// The bank of a course or a category, with its folders and the banks above it.
    ///
    /// # Errors
    ///
    /// `not_found` (`questions.bank_not_found`) for one the actor may not read.
    pub async fn bank(&self, actor: &Actor, scope: ScopeId) -> Result<Bank> {
        let path = self.require_read(actor, scope).await?;
        let banks: Vec<_> = path
            .into_iter()
            .filter(|s| s.id == scope || s.kind == ScopeKind::Category)
            .collect();
        let mut places = self.places(actor, &banks).await?.into_iter();
        let place = places
            .next()
            .ok_or_else(|| Error::not_found("questions.bank_not_found"))?;
        let rows = sqlx::query(sql(format!(
            "select f.id, f.parent_id, f.name, count(q.id) as questions from {} f left join {} q on q.folder_id = f.id
             where f.scope_id = $1 group by f.id order by lower(f.name), f.id",
            self.table("folder"),
            self.table("question")
        )))
        .bind(scope.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let folders: Vec<Folder> = rows
            .iter()
            .map(|row| Folder {
                id: row.get("id"),
                parent: row.get("parent_id"),
                name: row.get("name"),
                questions: row.get("questions"),
            })
            .collect();
        let tags = sqlx::query_scalar(sql(format!(
            "select distinct t.tag from {} t join {} q on q.id = t.question_id where q.scope_id = $1 order by t.tag limit $2",
            self.table("question_tag"),
            self.table("question")
        )))
        .bind(scope.as_uuid())
        .bind(TAGS)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(Bank {
            loose: place.questions - folders.iter().map(|f| f.questions).sum::<i64>(),
            place,
            folders,
            tags,
            types: self
                .types()
                .map(|q| TypeOffered {
                    code: q.code,
                    icon: q.icon,
                    asks: q.asks,
                })
                .collect(),
            above: places.collect(),
        })
    }

    /// Adds a folder to a bank. Needs `questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of reading the bank, `permission_denied`, `validation` (`questions.folder_invalid`), `not_found`
    /// (`questions.folder_not_found`) for the one it goes in, and `conflict` (`questions.folders_full`).
    pub async fn add_folder(&self, actor: &Actor, scope: ScopeId, fields: FolderFields) -> Result<Folder> {
        self.require_manage(actor, scope).await?;
        let name = named(&fields.name)?;
        let table = self.table("folder");
        let mut tx = self.db.begin().await?;
        if let Some(parent) = fields.parent {
            self.folder_in(&mut tx, scope, parent).await?;
        }
        let id = Uuid::now_v7();
        let made = sqlx::query(sql(format!(
            "insert into {table} (id, scope_id, parent_id, name, created_at) select $1, $2, $3, $4, now()
             where (select count(*) from {table} where scope_id = $2) < $5"
        )))
        .bind(id)
        .bind(scope.as_uuid())
        .bind(fields.parent)
        .bind(&name)
        .bind(MOST)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if made.rows_affected() == 0 {
            return Err(Error::conflict("questions.folders_full"));
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(Folder {
            id,
            parent: fields.parent,
            name,
            questions: 0,
        })
    }

    /// Changes the name of a folder and where it goes. Needs `questions.manage`.
    ///
    /// # Errors
    ///
    /// As [`Questions::add_folder`], and `conflict` (`questions.folder_inside_itself`).
    pub async fn change_folder(
        &self,
        actor: &Actor,
        (scope, folder): (ScopeId, Uuid),
        fields: FolderFields,
    ) -> Result<()> {
        self.require_manage(actor, scope).await?;
        let name = named(&fields.name)?;
        let table = self.table("folder");
        let mut tx = self.db.begin().await?;
        // Two folders moved at once, each into the other, would leave both out of the tree.
        sqlx::query(sql(format!(
            "select id from {table} where scope_id = $1 order by id for update"
        )))
        .bind(scope.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.folder_in(&mut tx, scope, folder).await?;
        if let Some(parent) = fields.parent {
            self.folder_in(&mut tx, scope, parent).await?;
            if self.folders_within_in(&mut tx, folder).await?.contains(&parent) {
                return Err(Error::conflict("questions.folder_inside_itself"));
            }
        }
        sqlx::query(sql(format!(
            "update {table} set name = $2, parent_id = $3 where id = $1"
        )))
        .bind(folder)
        .bind(name)
        .bind(fields.parent)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Deletes a folder; its questions and its folders go to the one it was in. Needs `questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of reading the bank, `permission_denied`, and `not_found` (`questions.folder_not_found`).
    pub async fn delete_folder(&self, actor: &Actor, scope: ScopeId, folder: Uuid) -> Result<()> {
        self.require_manage(actor, scope).await?;
        let folders = self.table("folder");
        let mut tx = self.db.begin().await?;
        let parent = self.folder_in(&mut tx, scope, folder).await?;
        for (table, column) in [(&self.table("question"), "folder_id"), (&folders, "parent_id")] {
            sqlx::query(sql(format!(
                "update {table} set {column} = $2 where {column} = $1"
            )))
            .bind(folder)
            .bind(parent)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        sqlx::query(sql(format!("delete from {folders} where id = $1")))
            .bind(folder)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// The folder a folder of a bank is in, once it was found there; it stays until the transaction ends.
    pub(super) async fn folder_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        folder: Uuid,
    ) -> Result<Option<Uuid>> {
        sqlx::query_scalar(sql(format!(
            "select parent_id from {} where id = $1 and scope_id = $2 for update",
            self.table("folder")
        )))
        .bind(folder)
        .bind(scope.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(unknown_folder)
    }

    /// A folder and every folder in it, however deep.
    async fn folders_within_in(&self, conn: &mut PgConnection, folder: Uuid) -> Result<Vec<Uuid>> {
        let table = self.table("folder");
        sqlx::query_scalar(sql(format!(
            "with recursive inside as (
                 select id from {table} where id = $1
                 union select f.id from {table} f join inside i on f.parent_id = i.id
             ) select id from inside"
        )))
        .bind(folder)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)
    }
}
