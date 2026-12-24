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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A choice as a person finds it: its options with the places left, what they chose, and the results when they may see
//! them.

use std::collections::HashMap;

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened, Window};
use kampus_common::{Clock, Error, PageRequest, Result, SystemClock, Timestamp};
use kampus_module::ServiceContext;
use sqlx::Row;
use uuid::Uuid;

use super::rules::Rules;
use super::{person, sql};
use crate::module::NAME;
use crate::permissions::{ANSWER, ANSWERS_MANAGE, ANSWERS_VIEW};
use crate::{Choice, ChoiceOption, Choices, Chooser, Choosers, Results, Shown};

/// How many people chose each option: those the caller counts, and all of them.
type Counted = HashMap<Uuid, (i64, i64)>;

/// Whose answers somebody counts.
struct Counting {
    /// Whether they look at who chose what.
    reviews: bool,
    /// Whether they count any.
    counts: bool,
    /// The people, when only those of their groups; everyone without it.
    people: Option<Vec<Uuid>>,
}

impl Choices {
    /// A choice as the actor finds it.
    ///
    /// # Errors
    ///
    /// `not_found` when they do not see it, `permission_denied` when they may not open it yet.
    pub async fn choice(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Choice> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.found(actor, &opened).await
    }

    /// A choice already opened, as the actor finds it.
    pub(super) async fn found(&self, actor: &Actor, opened: &Opened) -> Result<Choice> {
        let rules = Rules::of(&opened.module);
        let scope = opened.module.scope;
        let window = opened.values.window(SystemClock.now());
        let me = person(actor);
        let (mine, answered_at, by_other) = match me {
            Some(me) => self.of_person(opened.module.id, me).await?,
            None => (Vec::new(), None, false),
        };
        let whose = self.counting(actor, opened).await?;
        let (counted, people) = self
            .counted(opened.module.id, whose.people.as_deref(), rules.several)
            .await?;
        let shown = if whose.reviews {
            Shown::Shown
        } else if whose.counts {
            rules.shown(!mine.is_empty(), window, people)
        } else {
            Shown::Never
        };
        let open = matches!(window, Window::Open | Window::Late);
        let answers = open && me.is_some() && self.access.check(actor, ANSWER, scope).await?.allowed;
        let manages = whose.reviews
            && me.is_some()
            && self.access.check(actor, ANSWERS_MANAGE, scope).await?.allowed;
        let options = rules
            .options
            .iter()
            .map(|option| {
                let (seen, taken) = counted.get(&option.id).copied().unwrap_or_default();
                let left = option.places.map(|places| (places - taken).max(0));
                ChoiceOption {
                    id: option.id,
                    text: option.text.clone(),
                    places: option.places,
                    left: left.filter(|_| rules.show_left || whose.reviews),
                    full: left == Some(0),
                    answers: (shown == Shown::Shown).then_some(seen),
                }
            })
            .collect();
        Ok(Choice {
            window,
            options,
            several: rules.several,
            may_answer: answers && (mine.is_empty() || rules.change),
            may_withdraw: answers && !mine.is_empty() && rules.change,
            mine,
            answered_at,
            by_other,
            results: Results {
                shown,
                named: whose.reviews || (rules.named && shown == Shown::Shown),
                people: (shown == Shown::Shown).then_some(people),
                tell_names: rules.tells_names(),
            },
            reviews: whose.reviews,
            manages,
        })
    }

    /// Those who chose an option, by name, for whoever may read who they are.
    ///
    /// # Errors
    ///
    /// Those of opening it; `not_found` (`activity_choice.option_unknown`) for another option, and `permission_denied`
    /// (`activity_choice.names_hidden`) when names are not shown to them.
    pub async fn choosers(
        &self,
        actor: &Actor,
        (id, option): (ModuleId, Uuid),
        (search, page): (Option<&str>, &PageRequest),
        services: &ServiceContext,
    ) -> Result<Choosers> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let found = self.found(actor, &opened).await?;
        if !found.options.iter().any(|o| o.id == option) {
            return Err(Error::not_found("activity_choice.option_unknown"));
        }
        if !found.results.named {
            return Err(Error::permission_denied("activity_choice.names_hidden"));
        }
        let whose = self.counting(actor, &opened).await?;
        let accounts: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where course_module_id = $1 and option_id = $2
                and ($3::uuid[] is null or account_id = any($3))",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(option)
        .bind(whose.people)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let lines: Vec<_> = accounts
            .into_iter()
            .map(|account| (account, PrincipalId::from_uuid(account)))
            .collect();
        let named = self.users.page_by_name(&lines, search, page).await?;
        let items = named.lines.into_iter().map(|line| Chooser {
            account: PrincipalId::from_uuid(line.key),
            name: line.name,
        });
        Ok(Choosers {
            items: items.collect(),
            next: named.next,
            total: named.total,
        })
    }

    /// What a person chose, since when, and whether somebody did it for them.
    async fn of_person(
        &self,
        id: ModuleId,
        account: PrincipalId,
    ) -> Result<(Vec<Uuid>, Option<Timestamp>, bool)> {
        let rows = sqlx::query(sql(format!(
            "select option_id, answered_at, by_id is not null as by_other from {}
             where course_module_id = $1 and account_id = $2 order by option_id",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let last = rows
            .iter()
            .map(|row| row.get::<time::OffsetDateTime, _>("answered_at"))
            .max();
        Ok((
            rows.iter().map(|row| row.get("option_id")).collect(),
            last.map(Timestamp::from_offset_date_time),
            rows.iter().any(|row| row.get("by_other")),
        ))
    }

    /// Whose answers the actor counts: whoever looks at them, those they look at; and a learner, those of everyone or,
    /// in separate groups, of their own.
    async fn counting(&self, actor: &Actor, opened: &Opened) -> Result<Counting> {
        for (permission, reviews) in [(ANSWERS_VIEW, true), (ANSWER, false)] {
            let found = self
                .activities
                .reviewed_among(actor, permission, opened.course, &[&opened.module])
                .await?
                .pop();
            if let Some(mut found) = found {
                if let (Some(people), Some(me)) = (&mut found.people, person(actor)) {
                    people.push(me.as_uuid());
                }
                return Ok(Counting {
                    reviews,
                    counts: true,
                    people: found.people,
                });
            }
        }
        Ok(Counting {
            reviews: false,
            counts: false,
            people: Some(Vec::new()),
        })
    }

    /// How many people chose each option, and how many people there are among those that count.
    async fn counted(
        &self,
        id: ModuleId,
        people: Option<&[Uuid]>,
        several: bool,
    ) -> Result<(Counted, i64)> {
        let rows = sqlx::query(sql(format!(
            "select option_id, count(*) as taken, count(*) filter (where $2::uuid[] is null or account_id = any($2)) as seen
             from {} where course_module_id = $1 group by option_id",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(people)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let counted: Counted = rows
            .iter()
            .map(|row| (row.get("option_id"), (row.get("seen"), row.get("taken"))))
            .collect();
        if !several {
            let all = counted.values().map(|(seen, _)| seen).sum();
            return Ok((counted, all));
        }
        let all: i64 = sqlx::query_scalar(sql(format!(
            "select count(distinct account_id) from {}
             where course_module_id = $1 and ($2::uuid[] is null or account_id = any($2))",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(people)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok((counted, all))
    }
}
