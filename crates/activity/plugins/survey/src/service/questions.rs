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

//! The questions of a survey: read in their order, and changed all together by whoever prepares it.

use std::collections::{BTreeMap, BTreeSet};

use kampus_access::Actor;
use kampus_activities::{ContentPlace, ModuleId, Opened};
use kampus_common::{Error, ErrorKind, Result};
use kampus_events::Publish;
use kampus_module::ServiceContext;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::life::NOTE;
use super::{Held, rules, sql};
use crate::events::QUESTIONS_CHANGED;
use crate::module::NAME;
use crate::permissions::QUESTIONS_MANAGE;
use crate::{Depends, Kind, Question, Survey, Surveys, WrittenOption};

/// What a question keeps besides its text, by its kind.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Settings {
    /// Whether several options may be chosen.
    #[serde(default)]
    several: bool,
    /// The options.
    #[serde(default)]
    options: Vec<WrittenOption>,
    /// The least a number may be.
    #[serde(default)]
    min: Option<Decimal>,
    /// The most a number may be.
    #[serde(default)]
    max: Option<Decimal>,
    /// Whether a text has room for several lines.
    #[serde(default)]
    long: bool,
}

/// A question from its row.
fn question(row: &PgRow) -> Question {
    let settings: Settings = serde_json::from_value(row.get("settings")).unwrap_or_default();
    let on: Option<Uuid> = row.get("depends_on_id");
    let option: Option<Uuid> = row.get("depends_option_key");
    Question {
        id: row.get("id"),
        kind: Kind::of_code(row.get("kind")),
        text: row.get("text"),
        content: row.get("content"),
        required: row.get("required"),
        several: settings.several,
        options: settings.options,
        min: settings.min,
        max: settings.max,
        long: settings.long,
        depends: on
            .zip(option)
            .map(|(question, option)| Depends { question, option }),
    }
}

impl Surveys {
    /// Changes the questions of a survey: those given, in their order, are the ones it has from now on. `version` is the
    /// one they were read with. Needs `activity_survey.questions.manage`.
    ///
    /// Once somebody answered, a question may be reworded, moved, added or left out if nobody answered it; one that was
    /// answered keeps its kind and the options somebody chose.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`; `validation` (`activity_survey.questions_invalid`); `precondition_failed`
    /// when somebody else changed them; and `conflict` (`activity_survey.question_answered`), or
    /// (`activity_survey.responses_waiting`) to take anything away while responses wait to come in.
    pub async fn set_questions(
        &self,
        actor: &Actor,
        id: ModuleId,
        (questions, version): (Vec<Question>, i32),
        services: &ServiceContext,
    ) -> Result<Survey> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access
            .require(actor, QUESTIONS_MANAGE, opened.module.scope)
            .await?;
        let mut questions = rules::prepared(questions)?;
        self.settled(&opened).await?;
        let mut tx = self.db.begin().await?;
        let kept = self.kept_in(&mut tx, id, Held::Alone).await?;
        if kept.version != version {
            let changed = Error::new(ErrorKind::PreconditionFailed, "activity_survey.questions_changed");
            return Err(changed.with_param("version", kept.version.to_string()));
        }
        let had = self.questions_in(&mut tx, id).await?;
        self.refuse_answered(&mut tx, id, (&had, &questions)).await?;
        self.keep_notes(&mut tx, (actor, id), &had, &mut questions, services)
            .await?;
        self.write_questions(&mut tx, id, &questions).await?;
        sqlx::query(sql(format!(
            "update {} set version = version + 1 where course_module_id = $1",
            self.table("survey")
        )))
        .bind(id.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.tell_changed(&mut tx, actor, &opened, version + 1).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.found(actor, &opened).await
    }

    /// The questions of a survey, in their order.
    pub(super) async fn questions_in(&self, conn: &mut PgConnection, id: ModuleId) -> Result<Vec<Question>> {
        let rows = sqlx::query(sql(format!(
            "select id, kind, text, content, required, settings, depends_on_id, depends_option_key from {}
             where course_module_id = $1 order by position, id",
            self.table("question")
        )))
        .bind(id.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(question).collect())
    }

    /// Refuses to take away what somebody answered to: a question, its kind or an option of it. While responses wait,
    /// nothing goes, answered or not: to refuse only what is in them would tell what they say.
    async fn refuse_answered(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        (had, now): (&[Question], &[Question]),
    ) -> Result<()> {
        let now: BTreeMap<Uuid, &Question> = now.iter().map(|q| (q.id, q)).collect();
        let (mut whole, mut options) = (Vec::new(), Vec::new());
        for question in had.iter().filter(|q| q.kind.asks()) {
            match now.get(&question.id) {
                Some(kept) if kept.kind == question.kind => {
                    let stay: BTreeSet<Uuid> = kept.options.iter().map(|o| o.id).collect();
                    options.extend(
                        question
                            .options
                            .iter()
                            .map(|o| o.id)
                            .filter(|o| !stay.contains(o)),
                    );
                }
                _ => whole.push(question.id),
            }
        }
        if whole.is_empty() && options.is_empty() {
            return Ok(());
        }
        if self.waiting_in(&mut *conn, id).await? > 0 {
            return Err(Error::conflict("activity_survey.responses_waiting"));
        }
        let ids: Vec<Uuid> = had.iter().map(|q| q.id).collect();
        let answered: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct question_id from {} where question_id = any($1)
                and (question_id = any($2) or option_key = any($3))",
            self.table("answer")
        )))
        .bind(&ids)
        .bind(&whole)
        .bind(&options)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        match had.iter().find(|q| answered.contains(&q.id)) {
            Some(question) => Err(Error::conflict("activity_survey.question_answered")
                .with_param("question", question.text.clone())),
            None => Ok(()),
        }
    }

    /// Keeps the files of the notes, and lets go those of the ones that are left out.
    async fn keep_notes(
        &self,
        conn: &mut PgConnection,
        (actor, id): (&Actor, ModuleId),
        had: &[Question],
        now: &mut [Question],
        services: &ServiceContext,
    ) -> Result<()> {
        let stay: BTreeSet<Uuid> = now
            .iter()
            .filter(|q| q.kind == Kind::Note)
            .map(|q| q.id)
            .collect();
        let same: BTreeMap<Uuid, &str> = had.iter().map(|q| (q.id, q.content.as_str())).collect();
        for note in now.iter_mut().filter(|q| q.kind == Kind::Note) {
            if same.get(&note.id) == Some(&note.content.as_str()) {
                continue;
            }
            let place = format!("{NOTE}:{}", note.id);
            let at = ContentPlace {
                module: id,
                place: &place,
            };
            note.content = self
                .activities
                .keep_content_in(&mut *conn, at, &note.content, actor, services)
                .await?;
        }
        for gone in had
            .iter()
            .filter(|q| q.kind == Kind::Note && !stay.contains(&q.id))
        {
            let place = format!("{NOTE}:{}", gone.id);
            let at = ContentPlace {
                module: id,
                place: &place,
            };
            self.activities
                .keep_content_in(&mut *conn, at, "", actor, services)
                .await?;
        }
        Ok(())
    }

    /// Leaves the questions as they are given, and no other.
    async fn write_questions(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        questions: &[Question],
    ) -> Result<()> {
        let ids: Vec<Uuid> = questions.iter().map(|q| q.id).collect();
        sqlx::query(sql(format!(
            "delete from {} where course_module_id = $1 and id <> all($2)",
            self.table("question")
        )))
        .bind(id.as_uuid())
        .bind(&ids)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let rows: Vec<Value> = questions
            .iter()
            .enumerate()
            .map(|(position, q)| {
                json!({
                    "id": q.id,
                    "position": position,
                    "kind": q.kind,
                    "text": q.text,
                    "content": q.content,
                    "required": q.required,
                    "settings": Settings {
                        several: q.several,
                        options: q.options.clone(),
                        min: q.min,
                        max: q.max,
                        long: q.long,
                    },
                    "on": q.depends.map(|d| d.question),
                    "option": q.depends.map(|d| d.option),
                })
            })
            .collect();
        let written = sqlx::query(sql(format!(
            "insert into {} as q (id, course_module_id, position, kind, text, content, required, settings,
                                  depends_on_id, depends_option_key)
             select w.id, $1, w.position, w.kind, w.text, w.content, w.required, w.settings, w.on, w.option
             from jsonb_to_recordset($2) as w (id uuid, position integer, kind text, text text, content text,
                                               required boolean, settings jsonb, \"on\" uuid, option uuid)
             on conflict (id) do update set position = excluded.position, kind = excluded.kind, text = excluded.text,
                content = excluded.content, required = excluded.required, settings = excluded.settings,
                depends_on_id = excluded.depends_on_id, depends_option_key = excluded.depends_option_key
                where q.course_module_id = $1",
            self.table("question")
        )))
        .bind(id.as_uuid())
        .bind(Value::Array(rows))
        .execute(conn)
        .await
        .map_err(kampus_db::classify)?;
        if usize::try_from(written.rows_affected()).ok() == Some(questions.len()) {
            Ok(())
        } else {
            Err(Error::conflict("activity_survey.question_elsewhere"))
        }
    }

    /// Publishes that the questions changed.
    async fn tell_changed(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        opened: &Opened,
        version: i32,
    ) -> Result<()> {
        let id = opened.module.id;
        let payload = json!({ "module": id, "course": opened.course, "version": version });
        let mut event = Publish::new(QUESTIONS_CHANGED, Some(id.as_uuid()), payload);
        event.scope = Some(opened.module.scope.as_uuid());
        event.actor = super::person(actor).map(|by| by.as_uuid());
        self.events.publish_in(conn, event).await.map(drop)
    }
}
