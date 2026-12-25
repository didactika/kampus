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

//! Who chose what, for whoever looks at it: by pages, and all of it in a file.

use std::collections::{BTreeMap, HashMap};

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened};
use kampus_activity::people::Asked;
use kampus_common::text::csv;
use kampus_common::{PageRequest, Result, Timestamp};
use kampus_module::ServiceContext;
use sqlx::Row;
use uuid::Uuid;

use super::rules::Rules;
use super::{ROSTER, sql};
use crate::module::NAME;
use crate::permissions::ANSWERS_VIEW;
use crate::{Answerer, Answerers, Choices};

/// What one person has.
#[derive(Debug, Clone, Default)]
struct Given {
    /// The options.
    options: Vec<Uuid>,
    /// Since when.
    at: Option<time::OffsetDateTime>,
    /// Whether somebody chose for them.
    by_other: bool,
}

impl Choices {
    /// A page of the people of a choice with what each chose, by name: those of a search, of a group, those who chose or
    /// did not, or those of one option. Needs `activity_choice.answers.view`.
    ///
    /// # Errors
    ///
    /// Those of opening it and of [`Roster::page`](kampus_activity::people::Roster::page).
    pub async fn answerers(
        &self,
        actor: &Actor,
        id: ModuleId,
        (asked, option): (Asked, Option<Uuid>),
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<Answerers> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let answered = self.answered(id, None).await?;
        let found = ROSTER
            .page(actor, (&opened, &answered), &asked, page, services)
            .await?;
        let (found, expected, took_part) = match option {
            None => {
                let numbers = (found.expected, found.took_part);
                (found, numbers.0, numbers.1)
            }
            Some(option) => {
                let numbers = (found.expected, found.took_part);
                let of_option = self.answered(id, Some(option)).await?;
                let asked = Asked {
                    took_part: Some(true),
                    ..asked
                };
                let found = ROSTER
                    .page(actor, (&opened, &of_option), &asked, page, services)
                    .await?;
                (found, numbers.0, numbers.1)
            }
        };
        let accounts: Vec<Uuid> = found.people.iter().map(|p| p.account.as_uuid()).collect();
        let mut given = self.given(id, Some(&accounts)).await?;
        let items = found.people.into_iter().map(|p| {
            let given = given.remove(&p.account.as_uuid()).unwrap_or_default();
            Answerer {
                account: p.account,
                name: p.name,
                active: p.active,
                options: given.options,
                answered_at: given.at.map(Timestamp::from_offset_date_time),
                by_other: given.by_other,
            }
        });
        Ok(Answerers {
            items: items.collect(),
            next: found.next,
            total: found.total,
            expected,
            answered: took_part,
        })
    }

    /// Who chose what in a CSV file: a line for each person who did, by name, with a column for each option when several
    /// may be chosen. Needs `activity_choice.answers.view`; it has only the people whose answers the actor looks at.
    ///
    /// # Errors
    ///
    /// Those of opening it, and `permission_denied`.
    pub async fn sheet(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Sheet> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let seen = self
            .activities
            .reviewed(actor, ANSWERS_VIEW, (opened.course, &opened.module), None)
            .await?;
        let given = self.given(id, seen.as_deref()).await?;
        let accounts: Vec<PrincipalId> = given
            .keys()
            .map(|account| PrincipalId::from_uuid(*account))
            .collect();
        let names = self.users.names(&accounts).await?;
        let mut lines: Vec<(&str, &Given)> = given
            .iter()
            .map(|(account, given)| {
                let name = names.get(&PrincipalId::from_uuid(*account));
                (name.map_or("", String::as_str), given)
            })
            .collect();
        lines.sort_by_key(|(name, _)| kampus_common::text::fold::fold(name));
        Ok(Sheet {
            name: format!("{}.csv", opened.module.title),
            content: written(&opened, &lines),
        })
    }

    /// Who chose, or who chose one option.
    pub(super) async fn answered(&self, id: ModuleId, option: Option<Uuid>) -> Result<Vec<Uuid>> {
        sqlx::query_scalar(sql(format!(
            "select distinct account_id from {} where course_module_id = $1 and ($2::uuid is null or option_id = $2)",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(option)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// What some people chose, or all of them.
    async fn given(&self, id: ModuleId, people: Option<&[Uuid]>) -> Result<HashMap<Uuid, Given>> {
        let rows = sqlx::query(sql(format!(
            "select account_id, array_agg(option_id order by option_id) as options, max(answered_at) as at,
                    bool_or(by_id is not null) as by_other
             from {} where course_module_id = $1 and ($2::uuid[] is null or account_id = any($2)) group by account_id",
            self.table("answer")
        )))
        .bind(id.as_uuid())
        .bind(people)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|row| {
                let given = Given {
                    options: row.get("options"),
                    at: row.get("at"),
                    by_other: row.get("by_other"),
                };
                (row.get("account_id"), given)
            })
            .collect())
    }
}

/// Who chose what, as a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    /// Its name.
    pub name: String,
    /// The lines.
    pub content: String,
}

/// The lines of a sheet: a person in each, with what they chose under one column or one for each option.
fn written(opened: &Opened, lines: &[(&str, &Given)]) -> String {
    let rules = Rules::of(&opened.module);
    let texts: BTreeMap<Uuid, &str> = rules.options.iter().map(|o| (o.id, o.text.as_str())).collect();
    let mut sheet = if rules.several {
        let options = rules.options.iter().map(|o| o.text.as_str());
        csv::line(["name", "answered_at"].into_iter().chain(options))
    } else {
        csv::line(["name", "answered_at", "option"])
    };
    for (name, given) in lines {
        let at = given
            .at
            .map(|at| Timestamp::from_offset_date_time(at).to_string());
        let start = [*name, at.as_deref().unwrap_or_default()].into_iter();
        if rules.several {
            let marks = rules
                .options
                .iter()
                .map(|o| if given.options.contains(&o.id) { "1" } else { "0" });
            sheet.push_str(&csv::line(start.chain(marks)));
        } else {
            let chosen = given.options.iter().filter_map(|id| texts.get(id).copied());
            sheet.push_str(&csv::line(start.chain(chosen)));
        }
    }
    sheet
}
