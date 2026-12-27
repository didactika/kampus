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

//! What is done with several questions of a bank at once: put in another folder, copied, retired and deleted.

use std::collections::HashMap;

use kampus_access::{Actor, ScopeId};
use kampus_common::text::content;
use kampus_common::{Error, FieldError, Result};
use serde_json::{Value, json};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::write::settled;
use super::{texts, unknown};
use crate::{Copied, Deleted, QuestionId, Questions, sql};

/// The most questions of one request.
const MOST: usize = 200;

/// Where some copies go.
struct Destination {
    /// The bank.
    scope: ScopeId,
    /// The folder of each, in their order.
    folders: Vec<Option<Uuid>>,
    /// Whoever copies.
    by: Option<Uuid>,
}

/// Refuses a request about no question, or about too many.
fn some(ids: &[QuestionId]) -> Result<()> {
    if ids.is_empty() || ids.len() > MOST {
        let wrong = vec![FieldError::new("questions", "count")];
        return Err(Error::validation("questions.selection_invalid", wrong));
    }
    Ok(())
}

impl Questions {
    /// Puts some questions of a bank in a folder of it, or in none. Needs `questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of reading the bank, `permission_denied`, `validation` (`questions.selection_invalid`), and `not_found`
    /// (`questions.folder_not_found`).
    pub async fn move_questions(
        &self,
        actor: &Actor,
        scope: ScopeId,
        ids: &[QuestionId],
        folder: Option<Uuid>,
    ) -> Result<()> {
        some(ids)?;
        self.require_manage(actor, scope).await?;
        let mut tx = self.db.begin().await?;
        if let Some(folder) = folder {
            self.folder_in(&mut tx, scope, folder).await?;
        }
        sqlx::query(sql(format!(
            "update {} set folder_id = $3 where scope_id = $1 and id = any($2)",
            self.table("question")
        )))
        .bind(scope.as_uuid())
        .bind(ids.iter().map(QuestionId::as_uuid).collect::<Vec<_>>())
        .bind(folder)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Retires some questions, which are not given to anybody new, or brings them back. Needs `questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of reading the bank, `permission_denied`, and `validation` (`questions.selection_invalid`).
    pub async fn retire_questions(
        &self,
        actor: &Actor,
        scope: ScopeId,
        ids: &[QuestionId],
        retired: bool,
    ) -> Result<()> {
        some(ids)?;
        self.require_manage(actor, scope).await?;
        sqlx::query(sql(format!(
            "update {} set retired_at = case when $3 then coalesce(retired_at, now()) end
             where scope_id = $1 and id = any($2)",
            self.table("question")
        )))
        .bind(scope.as_uuid())
        .bind(ids.iter().map(QuestionId::as_uuid).collect::<Vec<_>>())
        .bind(retired)
        .execute(self.db.pool())
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Copies the last version of some questions to a bank, the same one or another, in a folder of it or in none, each
    /// with its files and its tags. Needs to read the bank they are in and `questions.manage` where they go.
    ///
    /// # Errors
    ///
    /// Those of reading the banks, `permission_denied`; `validation` (`questions.selection_invalid`); `not_found`
    /// (`questions.folder_not_found`), or (`questions.question_not_found`) when none is there; and `too_large`
    /// (`files.quota_exceeded`).
    pub async fn copy_questions(
        &self,
        actor: &Actor,
        (from, to): (ScopeId, ScopeId),
        ids: &[QuestionId],
        folder: Option<Uuid>,
    ) -> Result<Copied> {
        some(ids)?;
        self.require_read(actor, from).await?;
        self.require_manage(actor, to).await?;
        let mut tx = self.db.begin().await?;
        if let Some(folder) = folder {
            self.folder_in(&mut tx, to, folder).await?;
        }
        let rows = sqlx::query(sql(format!(
            "select q.id, q.type_code, v.name, v.text, v.feedback, v.definition, v.mark, v.state,
                 array(select t.tag from {} t where t.question_id = q.id order by t.tag) as tags
             from {} q join {} v on v.question_id = q.id and v.number = q.version
             where q.scope_id = $1 and q.id = any($2) order by q.updated_at, q.id",
            self.table("question_tag"),
            self.table("question"),
            self.table("question_version")
        )))
        .bind(from.as_uuid())
        .bind(ids.iter().map(QuestionId::as_uuid).collect::<Vec<_>>())
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if rows.is_empty() {
            return Err(unknown());
        }
        let into = Destination {
            scope: to,
            folders: rows.iter().map(|_| folder).collect(),
            by: texts::person(actor),
        };
        let made = self.write_copies_in(&mut tx, &rows, &into).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(Copied { copies: made })
    }

    /// Deletes some questions with all their versions and their files; one an activity asks stays, and is told. Needs
    /// `questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of reading the bank, `permission_denied`, and `validation` (`questions.selection_invalid`).
    pub async fn delete_questions(
        &self,
        actor: &Actor,
        scope: ScopeId,
        ids: &[QuestionId],
    ) -> Result<Deleted> {
        some(ids)?;
        self.require_manage(actor, scope).await?;
        let ids = self.among(scope, ids).await?;
        let mut tx = self.db.begin().await?;
        // Whoever takes a question to an activity waits for it here, and finds it gone or leaves it used.
        let there: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where id = any($1) order by id for update",
            self.table("question")
        )))
        .bind(&ids)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let used: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct question_id from {} where question_id = any($1) order by question_id",
            self.table("question_use")
        )))
        .bind(&there)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let free: Vec<Uuid> = there.into_iter().filter(|id| !used.contains(id)).collect();
        let files = self.files_of_in(&mut tx, &free).await?;
        sqlx::query(sql(format!(
            "delete from {} where id = any($1)",
            self.table("question")
        )))
        .bind(&free)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.let_go_in(&mut tx, &files).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(Deleted {
            deleted: free.len(),
            used: used.into_iter().map(QuestionId::from_uuid).collect(),
        })
    }

    /// Writes copies of some questions, each row with a question and one of its versions, in their order.
    async fn write_copies_in(
        &self,
        conn: &mut PgConnection,
        rows: &[PgRow],
        into: &Destination,
    ) -> Result<Vec<QuestionId>> {
        let mut written = Vec::with_capacity(rows.len());
        for row in rows {
            let definition: Value = row.get("definition");
            let mut placed = texts::common(row.get("text"), row.get("feedback"));
            placed.extend((self.type_of(row.get("type_code"))?.texts)(&definition)?);
            written.push((definition, placed));
        }
        let named = written.iter().flat_map(|(_, texts)| texts);
        let mut files: Vec<Uuid> = named.flat_map(|t| content::files(&t.html)).collect();
        files.sort_unstable();
        files.dedup();
        let copies: HashMap<Uuid, Uuid> = self.copies_in(&mut *conn, into.scope, &files).await?;
        let (mut questions, mut versions, mut linked, mut tags) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut made = Vec::with_capacity(rows.len());
        for ((row, folder), (definition, mut placed)) in rows.iter().zip(&into.folders).zip(written) {
            for text in &mut placed {
                text.html = content::with_files(&text.html, &copies);
            }
            let declared = self.type_of(row.get("type_code"))?;
            let copy = settled(declared, row.get("name"), definition, placed)?;
            let (id, version) = (QuestionId::generate(), Uuid::now_v7());
            let mark: rust_decimal::Decimal = row.get("mark");
            let state: String = row.get("state");
            questions.push(json!({
                "id": id, "type_code": declared.code, "name": copy.name, "excerpt": copy.excerpt,
                "search": copy.search, "mark": mark, "state": state, "folder_id": folder,
            }));
            versions.push(json!({
                "id": version, "question_id": id, "state": state, "name": copy.name, "text": copy.text,
                "mark": mark, "feedback": copy.feedback, "definition": copy.definition,
            }));
            for tag in row.get::<Vec<String>, _>("tags") {
                tags.push(json!({ "question_id": id, "tag": tag }));
            }
            linked.push((version, copy.texts));
            made.push(id);
        }
        sqlx::query(sql(format!(
            "insert into {} (id, scope_id, folder_id, type_code, name, excerpt, search, mark, state, version,
                             ready_version, updated_at)
             select w.id, $2, w.folder_id, w.type_code, w.name, w.excerpt, w.search, w.mark, w.state, 1,
                 case when w.state = 'ready' then 1 end, now()
             from jsonb_to_recordset($1) as w (id uuid, type_code text, name text, excerpt text, search text,
                                               mark numeric, state text, folder_id uuid)",
            self.table("question")
        )))
        .bind(Value::Array(questions))
        .bind(into.scope.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (id, question_id, number, state, name, text, mark, feedback, definition, account_id,
                             created_at)
             select w.id, w.question_id, 1, w.state, w.name, w.text, w.mark, w.feedback, w.definition, $2, now()
             from jsonb_to_recordset($1) as w (id uuid, question_id uuid, state text, name text, text text,
                                               mark numeric, feedback text, definition jsonb)",
            self.table("question_version")
        )))
        .bind(Value::Array(versions))
        .bind(into.by)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (question_id, tag) select w.question_id, w.tag
             from jsonb_to_recordset($1) as w (question_id uuid, tag text)",
            self.table("question_tag")
        )))
        .bind(Value::Array(tags))
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.link_texts_in(conn, &linked).await?;
        Ok(made)
    }
}
