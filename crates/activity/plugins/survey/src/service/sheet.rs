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

//! The responses as a file for a spreadsheet: a line for each, written as it is read so that however many there are,
//! only a few are held at once.

use std::collections::BTreeMap;

use bytes::Bytes;
use futures_util::stream::{BoxStream, StreamExt, try_unfold};
use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::text::csv;
use kampus_common::{Cursor, Error, Result};
use kampus_courses::GroupId;
use kampus_module::ServiceContext;
use uuid::Uuid;

use super::responses::{Picked, Reading};
use crate::{Answer, Question, Response, Surveys};

/// How many responses are read at once.
const AT_ONCE: i64 = 500;

/// The responses of a survey, as a file.
pub struct Sheet {
    /// Its name.
    pub name: String,
    /// Its lines, some at a time.
    pub content: BoxStream<'static, Result<Bytes>>,
}

/// Where the writing of a sheet is.
struct Written {
    /// The surveys.
    surveys: Surveys,
    /// Whose responses are read.
    reading: Reading,
    /// The questions, a column each.
    questions: Vec<Question>,
    /// Where the next lines start; none before the first ones.
    after: Option<Cursor>,
    /// Whether the first line, with the names of the columns, is written.
    begun: bool,
}

impl Surveys {
    /// The responses in a CSV file: a line for each with its number and, in a survey with names, whose it is and when,
    /// and a column for each question. Needs `activity_survey.responses.view`.
    ///
    /// # Errors
    ///
    /// Those of [`Surveys::responses`].
    pub async fn sheet(
        &self,
        actor: &Actor,
        id: ModuleId,
        group: Option<GroupId>,
        services: &ServiceContext,
    ) -> Result<Sheet> {
        let picked = Picked { group, account: None };
        let reading = self.reading(actor, id, &picked, services).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let mut questions = self.questions_in(&mut conn, id).await?;
        questions.retain(|question| question.kind.asks());
        let name = format!("{}.csv", reading.opened.module.title);
        let start = Written {
            surveys: self.clone(),
            reading,
            questions,
            after: None,
            begun: false,
        };
        Ok(Sheet {
            name,
            content: try_unfold(Some(start), more).boxed(),
        })
    }
}

/// The next lines of a sheet, and where the ones after them start.
async fn more(written: Option<Written>) -> Result<Option<(Bytes, Option<Written>)>, Error> {
    let Some(mut at) = written else { return Ok(None) };
    let (responses, next, _) = at
        .surveys
        .page_of(&at.reading, (at.after.as_ref(), AT_ONCE))
        .await?;
    let named = !at.reading.anonymous;
    let mut lines = if at.begun {
        String::new()
    } else {
        header(&at.questions, named)
    };
    for response in &responses {
        lines.push_str(&line(response, &at.questions, named));
    }
    at.begun = true;
    let left = next.map(|next| Written {
        after: Some(next),
        ..at
    });
    Ok(Some((Bytes::from(lines), left)))
}

/// The names of the columns.
fn header(questions: &[Question], named: bool) -> String {
    let whose: &[&str] = if named {
        &["number", "name", "answered_at"]
    } else {
        &["number"]
    };
    csv::line(
        whose
            .iter()
            .copied()
            .chain(questions.iter().map(|q| q.text.as_str())),
    )
}

/// The line of a response.
fn line(response: &Response, questions: &[Question], named: bool) -> String {
    let mut fields = vec![response.number.to_string()];
    if named {
        fields.push(response.name.clone().unwrap_or_default());
        fields.push(
            response
                .submitted_at
                .map_or_else(String::new, |at| at.to_string()),
        );
    }
    let answers: BTreeMap<Uuid, &Answer> = response.answers.iter().map(|a| (a.question, a)).collect();
    fields.extend(questions.iter().map(|question| {
        answers
            .get(&question.id)
            .map_or_else(String::new, |a| told(question, a))
    }));
    csv::line(fields.iter().map(String::as_str))
}

/// What was answered to a question, in one field: the options by their text, in their order.
fn told(question: &Question, answer: &Answer) -> String {
    if question.kind.has_options() {
        let chosen = question.options.iter().filter(|o| answer.options.contains(&o.id));
        return chosen.map(|o| o.text.as_str()).collect::<Vec<_>>().join("; ");
    }
    let number = answer.number.map(|number| number.to_string());
    number.or_else(|| answer.text.clone()).unwrap_or_default()
}
