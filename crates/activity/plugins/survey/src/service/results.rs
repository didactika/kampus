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

//! What the answers add up to: how many times each option was chosen, what the numbers are like, and what was written.
//!
//! Whoever runs the course reads all of it. Learners, when they may, only how many answered what and the mean of the
//! numbers: the least, the most and what was written would tell what somebody did.

use std::collections::{BTreeMap, HashMap};

use kampus_access::Actor;
use kampus_activities::{ModuleId, Opened};
use kampus_common::{Cursor, Error, PageRequest, Result, Timestamp};
use kampus_courses::GroupId;
use kampus_module::ServiceContext;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::read::Rules;
use super::responses::Picked;
use super::{denied, person, sql};
use crate::module::NAME;
use crate::permissions::{ANSWER, RESPONSES_VIEW};
use crate::{
    Kind, OptionTaken, Question, QuestionResults, Range, Results, Shown, Surveys, Writings, Written,
};

/// The most ranges the numbers of a question are spread in.
const RANGES: i64 = 10;

/// The most different numbers that are counted one by one, not by ranges.
const APART: i64 = 12;

/// The decimals of a mean.
const DECIMALS: u32 = 2;

/// Whose responses somebody counts.
pub(super) struct Counting {
    /// Whether they read what others answered.
    pub(super) reviews: bool,
    /// Whether they may count any.
    counts: bool,
    /// The people, when only those of their groups; everyone without it.
    people: Option<Vec<Uuid>>,
}

/// What the numbers of a question are like.
#[derive(Debug, Clone, Copy)]
struct Numbers {
    /// The mean.
    mean: Decimal,
    /// The one in the middle.
    median: Decimal,
    /// The least.
    least: Decimal,
    /// The most.
    most: Decimal,
    /// How many different ones.
    different: i64,
}

impl Surveys {
    /// What a survey adds up to: all of it, or in one with names, what a group answered. For whoever reads the responses,
    /// and for learners once they answered, where they may see it.
    ///
    /// # Errors
    ///
    /// Those of opening it; `permission_denied` for a group that is not theirs to look at; and `conflict`
    /// (`activity_survey.anonymous`) for a group in an anonymous survey.
    pub async fn results(
        &self,
        actor: &Actor,
        id: ModuleId,
        group: Option<GroupId>,
        services: &ServiceContext,
    ) -> Result<Results> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let anonymous = self.settled(&opened).await?;
        let counting = self.counting(actor, &opened, (anonymous, group)).await?;
        let shown = self.shown(actor, &opened, (&counting, anonymous)).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let people = counting.people.as_deref();
        let responses: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where course_module_id = $1 and not waiting
                and ($2::uuid[] is null or account_id = any($2))",
            self.table("response")
        )))
        .bind(id.as_uuid())
        .bind(people)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let waiting = if counting.reviews || shown == Shown::Shown {
            self.waiting_in(&mut conn, id).await?
        } else {
            0
        };
        if shown != Shown::Shown {
            return Ok(Results {
                shown,
                responses: if counting.reviews { responses } else { 0 },
                waiting,
                questions: Vec::new(),
            });
        }
        let questions = self.questions_in(&mut conn, id).await?;
        let taken = self.taken_in(&mut conn, id, people).await?;
        let numbers = self.numbers_in(&mut conn, id, people).await?;
        let ranges = if counting.reviews {
            self.ranges_in(&mut conn, id, (people, &numbers)).await?
        } else {
            HashMap::new()
        };
        let questions = questions
            .iter()
            .filter(|question| question.kind.asks())
            .map(|question| {
                let found = added_up(question, (&taken, &numbers, &ranges));
                if counting.reviews {
                    found
                } else {
                    without_extremes(found)
                }
            })
            .collect();
        Ok(Results {
            shown,
            responses,
            waiting,
            questions,
        })
    }

    /// A page of what was written to a question, in no order. Needs `activity_survey.responses.view`.
    ///
    /// # Errors
    ///
    /// Those of [`Surveys::responses`], and `not_found` (`activity_survey.question_not_found`) for a question that is not
    /// answered with a text.
    pub async fn texts(
        &self,
        actor: &Actor,
        (id, question): (ModuleId, Uuid),
        (group, page): (Option<GroupId>, &PageRequest),
        services: &ServiceContext,
    ) -> Result<Writings> {
        let picked = Picked { group, account: None };
        let reading = self.reading(actor, id, &picked, services).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let asked = self.questions_in(&mut conn, id).await?;
        if !asked.iter().any(|q| q.id == question && q.kind == Kind::Text) {
            return Err(Error::not_found("activity_survey.question_not_found"));
        }
        let from = page.after().map(Cursor::instant).transpose()?;
        let rows = sqlx::query(sql(format!(
            "with written as (
                select a.id, a.text, count(*) over () as total from {} a join {} r on r.id = a.response_id
                where a.question_id = $1 and a.text is not null and not r.waiting
                    and ($2::uuid[] is null or r.account_id = any($2))
             )
             select id, text, total from written where $3::uuid is null or id > $3 order by id limit $4",
            self.table("answer"),
            self.table("response")
        )))
        .bind(question)
        .bind(&reading.people)
        .bind(from.map(|(_, id)| id))
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let here = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let total = rows.first().map_or(0, |row| row.get("total"));
        let items: Vec<Written> = rows
            .iter()
            .take(here)
            .map(|row| Written {
                id: row.get("id"),
                text: row.get("text"),
            })
            .collect();
        let next = items.last().filter(|_| rows.len() > here).map(|last| {
            Cursor::at_instant(
                Timestamp::from_offset_date_time(time::OffsetDateTime::UNIX_EPOCH),
                last.id,
            )
        });
        Ok(Writings { items, next, total })
    }

    /// Whose responses an actor counts: whoever reads them, those they read; a learner, those of everyone or, in
    /// separate groups, of their own.
    pub(super) async fn counting(
        &self,
        actor: &Actor,
        opened: &Opened,
        (anonymous, group): (bool, Option<GroupId>),
    ) -> Result<Counting> {
        let scope = opened.module.scope;
        if self.access.check(actor, RESPONSES_VIEW, scope).await?.allowed {
            if anonymous && group.is_some() {
                return Err(Error::conflict("activity_survey.anonymous"));
            }
            let people = self
                .reviewed(actor, RESPONSES_VIEW, opened, (anonymous, group))
                .await?;
            return Ok(Counting {
                reviews: true,
                counts: true,
                people,
            });
        }
        if group.is_some() {
            return Err(denied());
        }
        let found = self
            .activities
            .reviewed_among(actor, ANSWER, opened.course, &[&opened.module])
            .await?
            .pop();
        let counts = found.is_some();
        let mut people = found.and_then(|found| found.people).filter(|_| !anonymous);
        if let (Some(people), Some(me)) = (&mut people, person(actor)) {
            people.push(me.as_uuid());
        }
        Ok(Counting {
            reviews: false,
            counts,
            people,
        })
    }

    /// Whether the results are for an actor now, or why not.
    pub(super) async fn shown(
        &self,
        actor: &Actor,
        opened: &Opened,
        (counting, anonymous): (&Counting, bool),
    ) -> Result<Shown> {
        let id = opened.module.id;
        if !counting.reviews {
            if !counting.counts || !Rules::of(&opened.module).results {
                return Ok(Shown::Never);
            }
            let answered = match person(actor) {
                Some(me) => {
                    let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
                    self.done_in(&mut conn, id, me).await?.times > 0
                }
                None => false,
            };
            if !answered {
                return Ok(Shown::AfterAnswering);
            }
        }
        let people = counting.people.as_deref();
        let few = (anonymous || !counting.reviews) && !self.enough(id, anonymous, people).await?;
        Ok(if few { Shown::TooFew } else { Shown::Shown })
    }

    /// How many responses answered each question, and how many chose each option.
    async fn taken_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        people: Option<&[Uuid]>,
    ) -> Result<HashMap<(Uuid, Option<Uuid>), i64>> {
        let rows = sqlx::query(sql(format!(
            "select a.question_id, a.option_key, grouping(a.option_key) as whole, count(distinct a.response_id) as taken
             from {} a join {} r on r.id = a.response_id
             where r.course_module_id = $1 and not r.waiting and ($2::uuid[] is null or r.account_id = any($2))
             group by grouping sets ((a.question_id), (a.question_id, a.option_key))",
            self.table("answer"),
            self.table("response")
        )))
        .bind(id.as_uuid())
        .bind(people)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut taken = HashMap::new();
        for row in &rows {
            let option: Option<Uuid> = row.get("option_key");
            let whole: i32 = row.get("whole");
            if option.is_some() || whole == 1 {
                taken.insert((row.get("question_id"), option), row.get("taken"));
            }
        }
        Ok(taken)
    }

    /// What the numbers of each question are like.
    async fn numbers_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        people: Option<&[Uuid]>,
    ) -> Result<HashMap<Uuid, Numbers>> {
        let rows = sqlx::query(sql(format!(
            "select a.question_id, round(avg(a.number), 6) as mean, min(a.number) as least, max(a.number) as most,
                    count(distinct a.number) as different,
                    round((percentile_disc(0.5) within group (order by a.number)
                         + percentile_disc(0.5) within group (order by a.number desc)) / 2, 6) as median
             from {} a join {} r on r.id = a.response_id
             where r.course_module_id = $1 and not r.waiting and a.number is not null
                and ($2::uuid[] is null or r.account_id = any($2)) group by a.question_id",
            self.table("answer"),
            self.table("response")
        )))
        .bind(id.as_uuid())
        .bind(people)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let of = |row: &sqlx::postgres::PgRow| Numbers {
            mean: row.get::<Decimal, _>("mean").round_dp(DECIMALS).normalize(),
            median: row.get::<Decimal, _>("median").normalize(),
            least: row.get::<Decimal, _>("least").normalize(),
            most: row.get::<Decimal, _>("most").normalize(),
            different: row.get("different"),
        };
        Ok(rows.iter().map(|row| (row.get("question_id"), of(row))).collect())
    }

    /// How the numbers of each question spread: each of them when they are few, otherwise in ranges of a round size, the
    /// last of which takes the most.
    async fn ranges_in(
        &self,
        conn: &mut PgConnection,
        id: ModuleId,
        (people, numbers): (Option<&[Uuid]>, &HashMap<Uuid, Numbers>),
    ) -> Result<HashMap<Uuid, Vec<Range>>> {
        let steps: HashMap<Uuid, Decimal> = numbers
            .iter()
            .filter(|(_, n)| n.different > APART)
            .map(|(question, n)| (*question, step(n.least, n.most)))
            .collect();
        let asked: Vec<Value> = numbers
            .iter()
            .map(|(question, n)| json!({ "question": question, "step": steps.get(question), "most": n.most }))
            .collect();
        let rows = sqlx::query(sql(format!(
            "select a.question_id, count(*) as answers,
                    coalesce(least(floor(a.number / s.step), ceil(s.most / s.step) - 1) * s.step, a.number) as start
             from jsonb_to_recordset($3) as s (question uuid, step numeric, most numeric)
             join {} a on a.question_id = s.question and a.number is not null
             join {} r on r.id = a.response_id
             where r.course_module_id = $1 and not r.waiting and ($2::uuid[] is null or r.account_id = any($2))
             group by a.question_id, start order by a.question_id, start",
            self.table("answer"),
            self.table("response")
        )))
        .bind(id.as_uuid())
        .bind(people)
        .bind(Value::Array(asked))
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut starts: HashMap<Uuid, BTreeMap<Decimal, i64>> = HashMap::new();
        for row in &rows {
            let of = starts.entry(row.get("question_id")).or_default();
            of.insert(row.get::<Decimal, _>("start").normalize(), row.get("answers"));
        }
        Ok(starts
            .into_iter()
            .map(|(question, starts)| (question, spread(&starts, steps.get(&question).copied())))
            .collect())
    }
}

/// The size of the ranges from one number to another: one, two or five times a power of ten, so that they are at most
/// [`RANGES`] and one more. The numbers are not all the same.
fn step(least: Decimal, most: Decimal) -> Decimal {
    let wide = (most - least) / Decimal::from(RANGES);
    let mut step = Decimal::new(1, 6);
    for factor in [2_i64, 5, 10].into_iter().cycle() {
        if step >= wide {
            break;
        }
        step = if factor == 5 {
            step / Decimal::from(2) * Decimal::from(5)
        } else {
            step * Decimal::from(2)
        };
    }
    step.normalize()
}

/// The numbers one by one, or the ranges of a size between the first and the last that have any, with the empty ones
/// among them.
fn spread(starts: &BTreeMap<Decimal, i64>, step: Option<Decimal>) -> Vec<Range> {
    let Some(step) = step else {
        let alone = |(number, answers): (&Decimal, &i64)| Range {
            from: *number,
            to: *number,
            answers: *answers,
        };
        return starts.iter().map(alone).collect();
    };
    let (Some(first), Some(last)) = (starts.keys().next(), starts.keys().next_back()) else {
        return Vec::new();
    };
    std::iter::successors(Some(*first), |start| {
        Some((start + step).normalize()).filter(|next| next <= last)
    })
    .map(|from| Range {
        from,
        to: (from + step).normalize(),
        answers: starts.get(&from).copied().unwrap_or_default(),
    })
    .collect()
}

/// What was counted: how many responses for each question and option, the numbers, and how they spread.
type Counted<'c> = (
    &'c HashMap<(Uuid, Option<Uuid>), i64>,
    &'c HashMap<Uuid, Numbers>,
    &'c HashMap<Uuid, Vec<Range>>,
);

/// What one question adds up to.
fn added_up(question: &Question, (taken, numbers, ranges): Counted<'_>) -> QuestionResults {
    let of = |option| taken.get(&(question.id, option)).copied().unwrap_or_default();
    let options: Vec<OptionTaken> = question
        .options
        .iter()
        .map(|option| OptionTaken {
            option: option.id,
            answers: of(Some(option.id)),
        })
        .collect();
    let numbers = if question.kind == Kind::Rating {
        let values = question.options.iter().zip(&options);
        rated(
            values
                .filter_map(|(option, taken)| Some((option.value?, taken.answers)))
                .collect(),
        )
    } else {
        numbers.get(&question.id).copied()
    };
    QuestionResults {
        question: question.id,
        answers: of(None),
        options,
        mean: numbers.map(|n| n.mean),
        median: numbers.map(|n| n.median),
        least: numbers.map(|n| n.least),
        most: numbers.map(|n| n.most),
        ranges: ranges.get(&question.id).cloned().unwrap_or_default(),
    }
}

/// What the values of a rating are like, from how many times each was chosen.
fn rated(mut values: Vec<(Decimal, i64)>) -> Option<Numbers> {
    values.retain(|(_, answers)| *answers > 0);
    values.sort_unstable_by_key(|(value, _)| *value);
    let all: i64 = values.iter().map(|(_, answers)| answers).sum();
    let at = |place: i64| {
        let mut before = 0;
        values.iter().find_map(|(value, answers)| {
            before += answers;
            (before >= place).then_some(*value)
        })
    };
    let sum: Decimal = values
        .iter()
        .map(|(value, answers)| *value * Decimal::from(*answers))
        .sum();
    let middle = at((all + 1) / 2)? + at(all / 2 + 1)?;
    Some(Numbers {
        mean: (sum / Decimal::from(all)).round_dp(DECIMALS).normalize(),
        median: (middle / Decimal::from(2)).normalize(),
        least: values.first()?.0,
        most: values.last()?.0,
        different: i64::try_from(values.len()).unwrap_or(i64::MAX),
    })
}

/// What a learner sees of a question.
fn without_extremes(found: QuestionResults) -> QuestionResults {
    QuestionResults {
        median: None,
        least: None,
        most: None,
        ..found
    }
}
