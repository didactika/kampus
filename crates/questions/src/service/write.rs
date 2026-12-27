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

//! Writing a question. One that is a draft is written over; one that is ready stays as it is, and what is written makes
//! another version, which is the one asked from then on once it is ready.

use kampus_access::{Actor, ScopeId};
use kampus_common::text::{content, fold, plain_of_rich, preview};
use kampus_common::{Error, ErrorKind, FieldError, Result};
use kampus_module::question::QuestionTypeDeclaration;
use kampus_question::QuestionText;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::{texts, unknown};
use crate::{NewQuestion, Question, QuestionFields, QuestionId, Questions, Standing, sql};

/// The most characters of a name.
const LONGEST_NAME: usize = 200;

/// The characters of the start of a text a list shows.
const EXCERPT: usize = 200;

/// The most tags of a question, and the most characters of each.
const TAGS: (usize, usize) = (20, 60);

/// The most characters of what a type keeps.
const LARGEST: usize = 1_000_000;

/// The highest mark.
const HIGHEST: Decimal = Decimal::from_parts(1000, 0, 0, false, 0);

/// A question as it is kept, once it was checked and its texts are in their place.
pub(super) struct Settled {
    /// Its name.
    pub name: String,
    /// The start of its text.
    pub excerpt: String,
    /// What it is searched by.
    pub search: String,
    /// Its text.
    pub text: String,
    /// What is told to everybody.
    pub feedback: String,
    /// What its type keeps.
    pub definition: Value,
    /// The texts of all of it, with their places.
    pub texts: Vec<QuestionText>,
}

/// A text in one line, without its format.
fn line(html: &str) -> String {
    plain_of_rich(html)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The tags as they are kept: without spaces around, each once whatever its capital letters, in order.
fn tagged(tags: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for tag in tags {
        let tag = tag
            .replace('\0', "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if !tag.is_empty() && !kept.contains(&tag) {
            kept.push(tag);
        }
    }
    kept.sort();
    kept
}

/// What is wrong with what every question has.
fn problems(fields: &QuestionFields, tags: &[String], declared: &QuestionTypeDeclaration) -> Vec<FieldError> {
    let mut wrong = Vec::new();
    if content::is_empty(&fields.text) {
        wrong.push(FieldError::new("text", "required"));
    }
    if fields.name.trim().is_empty() && plain_of_rich(&fields.text).is_empty() {
        wrong.push(FieldError::new("name", "required"));
    }
    if fields.name.chars().count() > LONGEST_NAME {
        wrong.push(FieldError::new("name", "max_length"));
    }
    if fields.mark < Decimal::ZERO || fields.mark > HIGHEST || fields.mark.normalize().scale() > 5 {
        wrong.push(FieldError::new("mark", "range"));
    }
    if declared.asks && fields.mark.is_zero() {
        wrong.push(FieldError::new("mark", "required"));
    }
    if tags.len() > TAGS.0 || tags.iter().any(|t| t.chars().count() > TAGS.1) {
        wrong.push(FieldError::new("tags", "max_length"));
    }
    if fields.definition.to_string().len() > LARGEST {
        wrong.push(FieldError::new("definition", "max_length"));
    }
    wrong
}

impl Questions {
    /// The type of question of a code, or the error of one the campus does not have.
    pub(super) fn type_of(&self, code: &str) -> Result<&'static QuestionTypeDeclaration> {
        self.declared(code).ok_or_else(|| {
            Error::validation("questions.type_unknown", vec![FieldError::new("type", "one_of")])
        })
    }

    /// Checks what is written of a question: what its type keeps, and the texts of all of it.
    async fn checked(
        &self,
        writer: &Actor,
        id: QuestionId,
        declared: &QuestionTypeDeclaration,
        fields: &QuestionFields,
    ) -> Result<(Value, Vec<QuestionText>)> {
        let definition = (declared.check)(fields.definition.clone()).map_err(|error| {
            let within = error.fields().iter();
            let within = within.map(|f| FieldError::new(format!("definition.{}", f.field), f.rule.clone()));
            match error.kind() {
                ErrorKind::Validation => Error::validation(error.code().to_owned(), within.collect()),
                _ => error,
            }
        })?;
        let mut texts = texts::common(&fields.text, &fields.feedback);
        texts.extend((declared.texts)(&definition)?);
        self.require_files(writer, id, &texts).await?;
        Ok((definition, texts))
    }

    /// Leaves the texts of a question that was checked in their place.
    async fn settle_in(
        &self,
        conn: &mut PgConnection,
        writer: &Actor,
        (scope, id): (ScopeId, QuestionId),
        (declared, fields): (&QuestionTypeDeclaration, &QuestionFields),
        (definition, mut texts): (Value, Vec<QuestionText>),
    ) -> Result<Settled> {
        self.keep_texts_in(conn, writer, (scope, id), &mut texts).await?;
        let name = fields
            .name
            .replace('\0', "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        settled(declared, name, definition, texts)
    }

    /// Adds a question to a bank. Needs `questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of reading the bank, `permission_denied`; `validation` (`questions.question_invalid`),
    /// (`questions.definition_invalid`), (`questions.type_unknown`) or (`questions.file_unknown`); and `not_found`
    /// (`questions.folder_not_found`).
    pub async fn add_question(&self, actor: &Actor, scope: ScopeId, new: NewQuestion) -> Result<Question> {
        self.require_manage(actor, scope).await?;
        let declared = self.type_of(&new.kind)?;
        let fields = new.question;
        let tags = tagged(&fields.tags);
        refuse(problems(&fields, &tags, declared))?;
        let id = QuestionId::generate();
        let checked = self.checked(actor, id, declared, &fields).await?;
        let mut tx = self.db.begin().await?;
        if let Some(folder) = new.folder {
            self.folder_in(&mut tx, scope, folder).await?;
        }
        let settled = self
            .settle_in(&mut tx, actor, (scope, id), (declared, &fields), checked)
            .await?;
        let standing = if fields.ready {
            Standing::Ready
        } else {
            Standing::Draft
        };
        sqlx::query(sql(format!(
            "insert into {} (id, scope_id, folder_id, type_code, name, excerpt, search, mark, state, version,
                             ready_version, updated_at)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, 1, $10, now())",
            self.table("question")
        )))
        .bind(id.as_uuid())
        .bind(scope.as_uuid())
        .bind(new.folder)
        .bind(declared.code)
        .bind(&settled.name)
        .bind(&settled.excerpt)
        .bind(&settled.search)
        .bind(fields.mark)
        .bind(standing.as_str())
        .bind(fields.ready.then_some(1_i32))
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.write_version_in(&mut tx, actor, (id, 1), &settled, (fields.mark, standing))
            .await?;
        self.write_tags_in(&mut tx, id, &tags).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.question(actor, id, None).await
    }

    /// Changes a question; `revision` is the one it was read with. A draft is written over, and one that is ready gets
    /// another version. Needs `questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of [`Questions::add_question`], `not_found` (`questions.question_not_found`), and `precondition_failed`
    /// (`questions.question_changed`) when somebody else changed it.
    pub async fn change_question(
        &self,
        actor: &Actor,
        (id, revision): (QuestionId, i32),
        fields: QuestionFields,
    ) -> Result<Question> {
        let (scope, kind) = self.found(actor, id).await?;
        self.require_manage(actor, scope).await?;
        let declared = self.type_of(&kind)?;
        let tags = tagged(&fields.tags);
        refuse(problems(&fields, &tags, declared))?;
        let checked = self.checked(actor, id, declared, &fields).await?;
        let table = self.table("question");
        let mut tx = self.db.begin().await?;
        let row = sqlx::query(sql(format!(
            "select state, version, revision from {table} where id = $1 for update"
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(unknown)?;
        let now: i32 = row.get("revision");
        if now != revision {
            let changed = Error::new(ErrorKind::PreconditionFailed, "questions.question_changed");
            return Err(changed.with_param("version", now.to_string()));
        }
        let had = self.files_of_in(&mut tx, &[id.as_uuid()]).await?;
        let settled = self
            .settle_in(&mut tx, actor, (scope, id), (declared, &fields), checked)
            .await?;
        let last: i32 = row.get("version");
        let number = match Standing::of_code(row.get("state")) {
            Standing::Draft => last,
            Standing::Ready => last + 1,
        };
        let standing = if fields.ready {
            Standing::Ready
        } else {
            Standing::Draft
        };
        sqlx::query(sql(format!(
            "update {table} set name = $2, excerpt = $3, search = $4, mark = $5, state = $6, version = $7,
                 ready_version = case when $8 then $7 else ready_version end, revision = revision + 1, updated_at = now()
             where id = $1"
        )))
        .bind(id.as_uuid())
        .bind(&settled.name)
        .bind(&settled.excerpt)
        .bind(&settled.search)
        .bind(fields.mark)
        .bind(standing.as_str())
        .bind(number)
        .bind(fields.ready)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.write_version_in(&mut tx, actor, (id, number), &settled, (fields.mark, standing))
            .await?;
        self.write_tags_in(&mut tx, id, &tags).await?;
        self.let_go_in(&mut tx, &had).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.question(actor, id, None).await
    }

    /// Writes a version of a question, over the draft of its number if there is one.
    async fn write_version_in(
        &self,
        conn: &mut PgConnection,
        writer: &Actor,
        (question, number): (QuestionId, i32),
        settled: &Settled,
        (mark, standing): (Decimal, Standing),
    ) -> Result<()> {
        let version: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "insert into {} as v (id, question_id, number, state, name, text, mark, feedback, definition, account_id,
                                  created_at)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now())
             on conflict (question_id, number) do update set state = excluded.state, name = excluded.name,
                 text = excluded.text, mark = excluded.mark, feedback = excluded.feedback,
                 definition = excluded.definition, account_id = excluded.account_id, created_at = excluded.created_at
                 where v.state = 'draft'
             returning id",
            self.table("question_version")
        )))
        .bind(Uuid::now_v7())
        .bind(question.as_uuid())
        .bind(number)
        .bind(standing.as_str())
        .bind(&settled.name)
        .bind(&settled.text)
        .bind(mark)
        .bind(&settled.feedback)
        .bind(&settled.definition)
        .bind(texts::person(writer))
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let version = version.ok_or_else(|| Error::internal("questions.version_ready"))?;
        self.link_texts_in(conn, &[(version, settled.texts.clone())])
            .await
    }

    /// Leaves a question with some tags and no other.
    async fn write_tags_in(&self, conn: &mut PgConnection, id: QuestionId, tags: &[String]) -> Result<()> {
        let table = self.table("question_tag");
        sqlx::query(sql(format!(
            "delete from {table} where question_id = $1 and tag <> all($2)"
        )))
        .bind(id.as_uuid())
        .bind(tags)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {table} (question_id, tag) select $1, unnest($2::text[]) on conflict do nothing"
        )))
        .bind(id.as_uuid())
        .bind(tags)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}

/// The error of what every question has; nothing without any.
fn refuse(wrong: Vec<FieldError>) -> Result<()> {
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(Error::validation("questions.question_invalid", wrong))
    }
}

/// A question as it is kept, from its texts once they are in their place: those every question has and those of its type.
pub(super) fn settled(
    declared: &QuestionTypeDeclaration,
    name: String,
    definition: Value,
    texts: Vec<QuestionText>,
) -> Result<Settled> {
    let html = |place: &str| texts.iter().find(|t| t.place == place).map(|t| t.html.clone());
    let text = html(texts::TEXT).unwrap_or_default();
    let feedback = html(texts::FEEDBACK).unwrap_or_default();
    let of_type = texts.iter().skip(2).map(|t| t.html.clone()).collect();
    let definition = (declared.with_texts)(definition, of_type)?;
    let said = line(&text);
    let name = if name.is_empty() { preview(&said, 80) } else { name };
    Ok(Settled {
        excerpt: preview(&said, EXCERPT),
        search: fold::folded([Some(name.as_str()), Some(said.as_str())]),
        name,
        text,
        feedback,
        definition,
        texts,
    })
}
