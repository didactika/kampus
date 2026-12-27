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

//! Reading a bank: its questions, a page at a time, and one of them whole, with its versions.

use kampus_access::{Actor, ScopeId};
use kampus_common::text::fold;
use kampus_common::{Cursor, Page, PageRequest, Result, Timestamp};
use sqlx::postgres::PgRow;
use sqlx::{Postgres, QueryBuilder, Row};
use uuid::Uuid;

use super::unknown;
use crate::permissions::MANAGE;
use crate::{Listed, Question, QuestionFilter, QuestionId, Questions, Standing, State, VersionInfo, sql};

/// A question in a list, from its row.
fn listed(row: &PgRow) -> Listed {
    let ready: Option<i32> = row.get("ready_version");
    let retired: Option<time::OffsetDateTime> = row.get("retired_at");
    let draft = Standing::of_code(row.get("state")) == Standing::Draft;
    Listed {
        id: QuestionId::from_uuid(row.get("id")),
        kind: row.get("type_code"),
        name: row.get("name"),
        excerpt: row.get("excerpt"),
        state: match (retired, ready) {
            (Some(_), _) => State::Retired,
            (None, Some(_)) => State::Ready,
            (None, None) => State::Draft,
        },
        changing: draft && ready.is_some(),
        version: row.get("version"),
        mark: row.get("mark"),
        folder: row.get("folder_id"),
        tags: row.get("tags"),
        used: row.get("used"),
        updated_at: Timestamp::from_offset_date_time(row.get("updated_at")),
    }
}

impl Questions {
    /// What a list shows of the questions `q`.
    fn columns(&self) -> String {
        format!(
            "q.id, q.type_code, q.name, q.excerpt, q.state, q.version, q.ready_version, q.retired_at, q.mark, q.folder_id,
             q.updated_at, array(select t.tag from {} t where t.question_id = q.id order by t.tag) as tags,
             (select count(*) from {} u where u.question_id = q.id) as used",
            self.table("question_tag"),
            self.table("question_use")
        )
    }

    /// A page of the questions of a bank, those last changed first.
    ///
    /// # Errors
    ///
    /// `not_found` (`questions.bank_not_found`) for a bank the actor may not read, and `validation` for a cursor of
    /// another list.
    pub async fn questions(
        &self,
        actor: &Actor,
        scope: ScopeId,
        filter: &QuestionFilter,
        page: &PageRequest,
    ) -> Result<Page<Listed>> {
        self.require_read(actor, scope).await?;
        let mut query = QueryBuilder::<Postgres>::new(format!(
            "select {} from {} q where q.scope_id = ",
            self.columns(),
            self.table("question")
        ));
        query.push_bind(scope.as_uuid());
        for word in filter.search.iter().flat_map(|s| fold::words(s)) {
            query.push(" and q.search like ").push_bind(fold::pattern(&word));
        }
        if let Some(folder) = filter.folder {
            query.push(" and q.folder_id in (with recursive inside as (select id from ");
            query
                .push(self.table("folder"))
                .push(" where id = ")
                .push_bind(folder);
            query.push(" union select f.id from ").push(self.table("folder"));
            query.push(" f join inside i on f.parent_id = i.id) select id from inside)");
        }
        if filter.loose {
            query.push(" and q.folder_id is null");
        }
        if let Some(kind) = &filter.kind {
            query.push(" and q.type_code = ").push_bind(kind);
        }
        if let Some(tag) = &filter.tag {
            query
                .push(" and exists (select 1 from ")
                .push(self.table("question_tag"));
            query
                .push(" t where t.question_id = q.id and t.tag = ")
                .push_bind(tag)
                .push(")");
        }
        match filter.state {
            Some(State::Draft) => query.push(" and q.retired_at is null and q.state = 'draft'"),
            Some(State::Ready) => query.push(" and q.retired_at is null and q.ready_version is not null"),
            Some(State::Retired) => query.push(" and q.retired_at is not null"),
            None => &mut query,
        };
        if let Some(after) = page.after() {
            let (at, id) = after.instant()?;
            query
                .push(" and (q.updated_at, q.id) < (")
                .push_bind(at.as_offset_date_time());
            query.push(", ").push_bind(id).push(")");
        }
        query.push(" order by q.updated_at desc, q.id desc limit ");
        query.push_bind(i64::from(page.limit()) + 1);
        let rows = query
            .build()
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
        let place = |row: &PgRow| {
            let at = Timestamp::from_offset_date_time(row.get("updated_at"));
            Cursor::at_instant(at, row.get("id"))
        };
        Page::read(&rows, page.limit(), place, |row| Ok(listed(row)))
    }

    /// The bank a question is in and its type, once it was found in one the actor may read.
    pub(super) async fn found(&self, actor: &Actor, id: QuestionId) -> Result<(ScopeId, String)> {
        let row = sqlx::query(sql(format!(
            "select scope_id, type_code from {} where id = $1",
            self.table("question")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(unknown)?;
        let scope = ScopeId::from_uuid(row.get("scope_id"));
        if self.may_read(actor, scope).await? {
            Ok((scope, row.get("type_code")))
        } else {
            Err(unknown())
        }
    }

    /// A question with one of its versions, the last one unless a number is given.
    ///
    /// # Errors
    ///
    /// `not_found` (`questions.question_not_found`) for one the actor may not read, or without that version.
    pub async fn question(&self, actor: &Actor, id: QuestionId, number: Option<i32>) -> Result<Question> {
        let (scope, _) = self.found(actor, id).await?;
        let row = sqlx::query(sql(format!(
            "select {}, q.revision, v.number, v.state as standing, v.text, v.feedback, v.definition, v.name as named,
                 v.mark as marked
             from {} q join {} v on v.question_id = q.id and v.number = coalesce($2, q.version) where q.id = $1",
            self.columns(),
            self.table("question"),
            self.table("question_version")
        )))
        .bind(id.as_uuid())
        .bind(number)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(unknown)?;
        Ok(Question {
            listed: Listed {
                name: row.get("named"),
                mark: row.get("marked"),
                ..listed(&row)
            },
            scope,
            number: row.get("number"),
            standing: Standing::of_code(row.get("standing")),
            text: row.get("text"),
            feedback: row.get("feedback"),
            definition: row.get("definition"),
            revision: row.get("revision"),
            may_manage: self.access.check(actor, MANAGE, scope).await?.allowed,
        })
    }

    /// The versions of a question, the last one first.
    ///
    /// # Errors
    ///
    /// `not_found` (`questions.question_not_found`) for one the actor may not read.
    pub async fn versions(&self, actor: &Actor, id: QuestionId) -> Result<Vec<VersionInfo>> {
        self.found(actor, id).await?;
        let rows = sqlx::query(sql(format!(
            "select number, state, name, created_at from {} where question_id = $1 order by number desc",
            self.table("question_version")
        )))
        .bind(id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let version = |row: &PgRow| VersionInfo {
            number: row.get("number"),
            standing: Standing::of_code(row.get("state")),
            name: row.get("name"),
            created_at: Timestamp::from_offset_date_time(row.get("created_at")),
        };
        Ok(rows.iter().map(version).collect())
    }

    /// Some questions of a bank, those that are there, each once and in the order of their identifiers.
    pub(super) async fn among(&self, scope: ScopeId, ids: &[QuestionId]) -> Result<Vec<Uuid>> {
        sqlx::query_scalar(sql(format!(
            "select id from {} where scope_id = $1 and id = any($2) order by id",
            self.table("question")
        )))
        .bind(scope.as_uuid())
        .bind(ids.iter().map(QuestionId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }
}
