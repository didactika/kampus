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

//! A survey as a person finds it: its questions, what they wrote or answered, and what they may do with it.

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{Module, ModuleId, Opened, Window};
use kampus_common::{Clock, Result, SystemClock, Timestamp};
use kampus_module::ServiceContext;
use serde_json::Value;
use sqlx::{PgConnection, Row};

use super::{Held, person, sql};
use crate::module::NAME;
use crate::permissions::{ANSWER, QUESTIONS_MANAGE, RESPONSES_MANAGE};
use crate::settings::activities::{CHANGE, RESULTS, SEVERAL};
use crate::{Answer, Survey, Surveys};

/// What the settings of a survey allow, but whether it is anonymous, which is in its row.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rules {
    /// Whether a person may answer several times.
    pub(super) several: bool,
    /// Whether they may change what they answered.
    pub(super) change: bool,
    /// Whether whoever answered sees the results.
    pub(super) results: bool,
}

impl Rules {
    /// Those of a course module.
    pub(super) fn of(module: &Module) -> Self {
        let on = |key: &str, default| {
            let value = module.settings.get(key).and_then(Value::as_bool);
            value.unwrap_or(default)
        };
        Self {
            several: on(SEVERAL, false),
            change: on(CHANGE, true),
            results: on(RESULTS, false),
        }
    }
}

/// What a person has done in a survey.
#[derive(Debug, Clone, Default)]
pub(super) struct Done {
    /// How many times they answered.
    pub(super) times: i32,
    /// When they last did.
    pub(super) last_at: Option<time::OffsetDateTime>,
}

impl Surveys {
    /// A survey as the actor finds it.
    ///
    /// # Errors
    ///
    /// `not_found` when they do not see it, `permission_denied` when they may not open it yet.
    pub async fn survey(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Survey> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.found(actor, &opened).await
    }

    /// A survey already opened, as the actor finds it.
    pub(super) async fn found(&self, actor: &Actor, opened: &Opened) -> Result<Survey> {
        let (id, scope) = (opened.module.id, opened.module.scope);
        let rules = Rules::of(&opened.module);
        let window = opened.values.window(SystemClock.now());
        let me = person(actor);
        let may = async |permission: &str| {
            self.access
                .check(actor, permission, scope)
                .await
                .map(|d| d.allowed)
        };
        let anonymous = self.settled(opened).await?;
        let counting = self.counting(actor, opened, (anonymous, None)).await?;
        let results = self.shown(actor, opened, (&counting, anonymous)).await?;
        let reviews = counting.reviews;
        let edits = may(QUESTIONS_MANAGE).await?;
        let manages = reviews && me.is_some() && may(RESPONSES_MANAGE).await?;
        let open = matches!(window, Window::Open | Window::Late);
        let answers = me.is_some() && open && may(ANSWER).await?;

        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let kept = self.kept_in(&mut conn, id, Held::Not).await?;
        let questions = if window == Window::Early && !reviews && !edits {
            Vec::new()
        } else {
            self.questions_in(&mut conn, id).await?
        };
        let done = match me {
            Some(me) => self.done_in(&mut conn, id, me).await?,
            None => Done::default(),
        };
        let changes = rules.change && !kept.anonymous && !rules.several;
        let may_answer = answers && !questions.is_empty() && (done.times == 0 || rules.several || changes);
        let draft = match me {
            Some(me) if may_answer => self.draft_in(&mut conn, id, me).await?,
            _ => None,
        };
        let (mine, draft_at) = match (draft, me) {
            (Some((written, at)), _) => (written, Some(Timestamp::from_offset_date_time(at))),
            (None, Some(me)) if done.times > 0 && !rules.several && !kept.anonymous => {
                (self.last_answers_in(&mut conn, id, me).await?, None)
            }
            _ => (Vec::new(), None),
        };
        let answered = self.answered_in(&mut conn, id).await?;
        Ok(Survey {
            window,
            anonymous: kept.anonymous,
            several: rules.several,
            change: changes,
            version: kept.version,
            questions,
            mine,
            draft_at,
            times: done.times,
            answered_at: done.last_at.map(Timestamp::from_offset_date_time),
            may_answer,
            results,
            reviews,
            manages,
            edits,
            answered,
        })
    }

    /// How many times a person answered, and when they last did.
    pub(super) async fn done_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        account: PrincipalId,
    ) -> Result<Done> {
        let row = sqlx::query(sql(format!(
            "select times, last_at from {} where course_module_id = $1 and account_id = $2",
            self.table("participation")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map_or_else(Done::default, |row| Done {
            times: row.get("times"),
            last_at: row.get("last_at"),
        }))
    }

    /// What a person wrote and did not send, and since when.
    async fn draft_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        account: PrincipalId,
    ) -> Result<Option<(Vec<Answer>, time::OffsetDateTime)>> {
        let row = sqlx::query(sql(format!(
            "select answers, saved_at from {} where course_module_id = $1 and account_id = $2",
            self.table("draft")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map(|row| {
            let answers = serde_json::from_value(row.get("answers")).unwrap_or_default();
            (answers, row.get("saved_at"))
        }))
    }
}
