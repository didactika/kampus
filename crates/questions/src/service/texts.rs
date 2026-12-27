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

//! The texts of a question and the files they name. The versions of a question share their files, so writing another one
//! copies nothing; a file of another question comes as a copy, and one that no version names any more goes.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use kampus_access::{Actor, ScopeId};
use kampus_common::text::content;
use kampus_common::{Error, ErrorKind, FieldError, Result};
use kampus_files::FileId;
use kampus_question::{QuestionText, Shown};
use serde_json::json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::settings::files::CONTENT_AREA;
use crate::{QuestionId, Questions, sql};

/// The place of the text of a question.
pub(super) const TEXT: &str = "text";

/// The place of what is told to everybody once they answered.
pub(super) const FEEDBACK: &str = "feedback";

/// The texts every question has, before those of its type.
pub(super) fn common(text: &str, feedback: &str) -> Vec<QuestionText> {
    let placed = |place: &str, shown, html: &str| QuestionText {
        place: place.to_owned(),
        shown,
        html: html.to_owned(),
    };
    vec![
        placed(TEXT, Shown::Question, text),
        placed(FEEDBACK, Shown::Feedback, feedback),
    ]
}

/// The error of texts that name a file the writer may not put there.
fn unknown_file(texts: &[QuestionText], file: Uuid) -> Error {
    let named = texts.iter().filter(|t| content::files(&t.html).contains(&file));
    let fields = named.map(|t| FieldError::new(t.place.clone(), "file")).collect();
    Error::validation("questions.file_unknown", fields)
}

/// The person of an actor.
pub(super) const fn person(actor: &Actor) -> Option<Uuid> {
    match actor {
        Actor::Principal(principal) => Some(principal.as_uuid()),
        Actor::ViewAs(..) | Actor::Visitor(_) => None,
    }
}

impl Questions {
    /// The questions whose versions name some files.
    async fn owners_in(
        &self,
        conn: &mut PgConnection,
        files: &BTreeSet<Uuid>,
    ) -> Result<BTreeMap<Uuid, BTreeSet<Uuid>>> {
        let rows = sqlx::query(sql(format!(
            "select distinct f.file_id, v.question_id from {} f join {} v on v.id = f.version_id where f.file_id = any($1)",
            self.table("version_file"),
            self.table("question_version")
        )))
        .bind(files.iter().copied().collect::<Vec<_>>())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut owners: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
        for row in &rows {
            owners
                .entry(row.get("file_id"))
                .or_default()
                .insert(row.get("question_id"));
        }
        Ok(owners)
    }

    /// Requires that a writer may read the files some texts name that are of other questions, before they are copied.
    ///
    /// # Errors
    ///
    /// `validation` (`questions.file_unknown`) for one they may not read.
    pub(super) async fn require_files(
        &self,
        writer: &Actor,
        question: QuestionId,
        texts: &[QuestionText],
    ) -> Result<()> {
        let named: BTreeSet<Uuid> = texts.iter().flat_map(|t| content::files(&t.html)).collect();
        if named.is_empty() {
            return Ok(());
        }
        let owners = {
            let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
            self.owners_in(&mut conn, &named).await?
        };
        for (file, questions) in owners {
            if !questions.contains(&question.as_uuid()) && !self.file_readable(writer, file).await? {
                return Err(unknown_file(texts, file));
            }
        }
        Ok(())
    }

    /// Leaves the texts of a question as they are kept: sanitised, with each file its own. Files uploaded for it are
    /// attached, and those of other questions, which [`Questions::require_files`] let through, are copied.
    ///
    /// # Errors
    ///
    /// `validation` (`questions.file_unknown`) for a file somebody else uploaded, and `too_large`
    /// (`files.quota_exceeded`).
    pub(super) async fn keep_texts_in(
        &self,
        conn: &mut PgConnection,
        writer: &Actor,
        (scope, question): (ScopeId, QuestionId),
        texts: &mut [QuestionText],
    ) -> Result<()> {
        for text in texts.iter_mut() {
            text.html = content::sanitise(&text.html);
        }
        let named: BTreeSet<Uuid> = texts.iter().flat_map(|t| content::files(&t.html)).collect();
        if named.is_empty() {
            return Ok(());
        }
        let owners = self.owners_in(&mut *conn, &named).await?;
        let (mut uploaded, mut others) = (Vec::new(), Vec::new());
        for file in &named {
            match owners.get(file) {
                None => uploaded.push(FileId::from_uuid(*file)),
                Some(questions) if questions.contains(&question.as_uuid()) => {}
                Some(_) => others.push(*file),
            }
        }
        for file in &uploaded {
            let attached = self
                .files
                .attach_in(&mut *conn, *file, CONTENT_AREA, person(writer))
                .await;
            attached.map_err(|error| match error.kind() {
                ErrorKind::Unavailable | ErrorKind::TooLarge => error,
                _ => unknown_file(texts, file.as_uuid()),
            })?;
        }
        let copies = self.copies_in(conn, scope, &others).await?;
        for text in texts {
            text.html = content::with_files(&text.html, &copies);
        }
        Ok(())
    }

    /// Copies some files of the bank to a scope: the copy of each, by the file it was made from.
    pub(super) async fn copies_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        files: &[Uuid],
    ) -> Result<HashMap<Uuid, Uuid>> {
        if files.is_empty() {
            return Ok(HashMap::new());
        }
        let ids: Vec<FileId> = files.iter().copied().map(FileId::from_uuid).collect();
        let copies = self.files.copy_attached_among_in(conn, &ids, scope).await?;
        Ok(copies
            .into_iter()
            .map(|(source, copy)| (source.as_uuid(), copy.id.as_uuid()))
            .collect())
    }

    /// Notes which files the texts of some versions name, and nothing else of them.
    pub(super) async fn link_texts_in(
        &self,
        conn: &mut PgConnection,
        versions: &[(Uuid, Vec<QuestionText>)],
    ) -> Result<()> {
        let mut links = Vec::new();
        for (version, texts) in versions {
            for text in texts {
                for file in content::files(&text.html) {
                    links.push(
                        json!({ "file": file, "version": version, "place": text.place, "shown": text.shown }),
                    );
                }
            }
        }
        let table = self.table("version_file");
        let ids: Vec<Uuid> = versions.iter().map(|(id, _)| *id).collect();
        sqlx::query(sql(format!("delete from {table} where version_id = any($1)")))
            .bind(&ids)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        if links.is_empty() {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "insert into {table} (file_id, version_id, place, shown) select w.file, w.version, w.place, w.shown
             from jsonb_to_recordset($1) as w (file uuid, version uuid, place text, shown text)"
        )))
        .bind(serde_json::Value::Array(links))
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// The files the versions of some questions name.
    pub(super) async fn files_of_in(&self, conn: &mut PgConnection, questions: &[Uuid]) -> Result<Vec<Uuid>> {
        sqlx::query_scalar(sql(format!(
            "select distinct f.file_id from {} f join {} v on v.id = f.version_id where v.question_id = any($1)
             order by f.file_id",
            self.table("version_file"),
            self.table("question_version")
        )))
        .bind(questions)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Lets go the files, among some, that no version names any more.
    pub(super) async fn let_go_in(&self, conn: &mut PgConnection, files: &[Uuid]) -> Result<()> {
        if files.is_empty() {
            return Ok(());
        }
        let unused: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select w.id from unnest($1::uuid[]) as w (id) where not exists (select 1 from {} f where f.file_id = w.id)
             order by w.id",
            self.table("version_file")
        )))
        .bind(files)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.files
            .detach_among_in(conn, unused.into_iter().map(FileId::from_uuid))
            .await
    }
}
