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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Questions kept with a name to be used again: in a course, for its surveys, or in a category or a campus, for those of
//! every course under it.

use std::collections::BTreeSet;

use kampus_access::{Actor, ScopeId, ScopeKind};
use kampus_activities::{ModuleId, Opened};
use kampus_common::text::content;
use kampus_common::{Error, FieldError, Result};
use kampus_module::ServiceContext;
use sqlx::Row;
use uuid::Uuid;

use super::{Held, sql};
use crate::module::NAME;
use crate::permissions::{QUESTIONS_MANAGE, TEMPLATES_MANAGE};
use crate::{Kind, Place, Question, QuestionSet, Surveys, Template, Templates};

/// The longest name of a template.
const LONGEST: usize = 200;

/// The most templates of a place.
const MOST: i64 = 200;

/// A template that is not there, or not for this survey.
fn unknown() -> Error {
    Error::not_found("activity_survey.template_not_found")
}

impl Surveys {
    /// The questions of a survey as they are taken elsewhere: without the files of its notes, which stay where they are.
    /// Needs `activity_survey.questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of opening it, and `permission_denied`.
    pub async fn questions(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<QuestionSet> {
        self.preparing(actor, id, services).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.kept_in(&mut conn, id, Held::Not).await?;
        let questions = self.questions_in(&mut conn, id).await?;
        Ok(QuestionSet {
            questions: questions.into_iter().filter_map(taken_elsewhere).collect(),
        })
    }

    /// The templates a survey may start from, by name: those of its course and of what is above it, up to its campus.
    /// Needs `activity_survey.questions.manage`.
    ///
    /// # Errors
    ///
    /// Those of opening it, and `permission_denied`.
    pub async fn templates(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<Templates> {
        let opened = self.preparing(actor, id, services).await?;
        let above = self.places(&opened).await?;
        let scopes: Vec<ScopeId> = above.iter().map(|(scope, _)| *scope).collect();
        let kept = self
            .access
            .allowed_among(actor, TEMPLATES_MANAGE, &scopes)
            .await?;
        let rows = sqlx::query(sql(format!(
            "select id, scope_id, name, coalesce(jsonb_array_length(questions), 0)::bigint as questions
             from {} where scope_id = any($1) order by lower(name), id",
            self.table("template")
        )))
        .bind(scopes.iter().map(ScopeId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let items = rows.iter().map(|row| {
            let scope = ScopeId::from_uuid(row.get("scope_id"));
            Template {
                id: row.get("id"),
                name: row.get("name"),
                scope,
                questions: row.get("questions"),
                may_delete: kept.contains(&scope),
            }
        });
        Ok(Templates {
            items: items.collect(),
            places: above
                .into_iter()
                .map(|(scope, kind)| Place {
                    scope,
                    kind,
                    may_keep: kept.contains(&scope),
                })
                .collect(),
        })
    }

    /// Keeps the questions of a survey with a name, in its course or in something above it. Needs
    /// `activity_survey.questions.manage`, and `activity_survey.templates.manage` there.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`; `validation` (`activity_survey.template_invalid`) for a name or a place
    /// that is none; and `conflict` (`activity_survey.template_exists`) when there is one of that name there,
    /// (`activity_survey.templates_full`) with as many as a place holds.
    pub async fn keep_template(
        &self,
        actor: &Actor,
        id: ModuleId,
        (name, scope): (&str, ScopeId),
        services: &ServiceContext,
    ) -> Result<()> {
        let opened = self.preparing(actor, id, services).await?;
        let name = name.replace('\0', "").trim().to_owned();
        let mut problems = Vec::new();
        if name.is_empty() {
            problems.push(FieldError::new("name", "required"));
        }
        if name.chars().count() > LONGEST {
            problems.push(FieldError::new("name", "max_length"));
        }
        if !self
            .places(&opened)
            .await?
            .iter()
            .any(|(above, _)| *above == scope)
        {
            problems.push(FieldError::new("scope", "one_of"));
        }
        if !problems.is_empty() {
            return Err(Error::validation("activity_survey.template_invalid", problems));
        }
        self.access.require(actor, TEMPLATES_MANAGE, scope).await?;
        let questions = self.questions(actor, id, services).await?.questions;
        if questions.is_empty() {
            return Err(Error::conflict("activity_survey.no_questions"));
        }
        let table = self.table("template");
        let full: bool = sqlx::query_scalar(sql(format!(
            "select count(*) >= $2 from {table} where scope_id = $1"
        )))
        .bind(scope.as_uuid())
        .bind(MOST)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        if full {
            return Err(Error::conflict("activity_survey.templates_full"));
        }
        let kept = sqlx::query(sql(format!(
            "insert into {table} (id, scope_id, name, questions, created_at) values ($1, $2, $3, $4, now())
             on conflict (scope_id, name) do nothing"
        )))
        .bind(Uuid::now_v7())
        .bind(scope.as_uuid())
        .bind(name)
        .bind(sqlx::types::Json(questions))
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        if kept.rows_affected() == 0 {
            return Err(Error::conflict("activity_survey.template_exists"));
        }
        Ok(())
    }

    /// The questions of a template, for a survey to start from. Needs `activity_survey.questions.manage` in it.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`, and `not_found` (`activity_survey.template_not_found`).
    pub async fn template(
        &self,
        actor: &Actor,
        (id, template): (ModuleId, Uuid),
        services: &ServiceContext,
    ) -> Result<QuestionSet> {
        let opened = self.preparing(actor, id, services).await?;
        let places = self.places(&opened).await?;
        let row = sqlx::query(sql(format!(
            "select questions from {} where id = $1 and scope_id = any($2)",
            self.table("template")
        )))
        .bind(template)
        .bind(
            places
                .iter()
                .map(|(scope, _)| scope.as_uuid())
                .collect::<Vec<_>>(),
        )
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(unknown)?;
        let questions = serde_json::from_value(row.get("questions"))
            .map_err(|_| Error::internal("activity_survey.template_unreadable"))?;
        Ok(QuestionSet { questions })
    }

    /// Deletes a template; the surveys that started from it keep their questions. Needs
    /// `activity_survey.questions.manage`, and `activity_survey.templates.manage` where it is kept.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`, and `not_found` (`activity_survey.template_not_found`).
    pub async fn delete_template(
        &self,
        actor: &Actor,
        (id, template): (ModuleId, Uuid),
        services: &ServiceContext,
    ) -> Result<()> {
        let opened = self.preparing(actor, id, services).await?;
        let places: BTreeSet<ScopeId> = self.places(&opened).await?.into_iter().map(|(s, _)| s).collect();
        let table = self.table("template");
        let scope: Option<Uuid> =
            sqlx::query_scalar(sql(format!("select scope_id from {table} where id = $1")))
                .bind(template)
                .fetch_optional(self.db.pool())
                .await
                .map_err(kampus_db::classify)?;
        let scope = scope
            .map(ScopeId::from_uuid)
            .filter(|scope| places.contains(scope))
            .ok_or_else(unknown)?;
        self.access.require(actor, TEMPLATES_MANAGE, scope).await?;
        sqlx::query(sql(format!("delete from {table} where id = $1")))
            .bind(template)
            .execute(self.db.pool())
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// A survey for somebody who prepares its questions.
    async fn preparing(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Opened> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access
            .require(actor, QUESTIONS_MANAGE, opened.module.scope)
            .await?;
        Ok(opened)
    }

    /// Where the templates of a survey may be kept: its course and what is above it, up to its campus.
    async fn places(&self, opened: &Opened) -> Result<Vec<(ScopeId, ScopeKind)>> {
        let above = self.access.path_of(opened.module.scope).await?;
        Ok(above
            .into_iter()
            .filter(|scope| {
                matches!(
                    scope.kind,
                    ScopeKind::Course | ScopeKind::Category | ScopeKind::Campus
                )
            })
            .map(|scope| (scope.id, scope.kind))
            .collect())
    }
}

/// A question without the files of its note, or none for a note that was only a file.
fn taken_elsewhere(question: Question) -> Option<Question> {
    let content = content::without_files(&question.content);
    let says = question.kind != Kind::Note || !content::is_empty(&content);
    says.then_some(Question { content, ..question })
}
