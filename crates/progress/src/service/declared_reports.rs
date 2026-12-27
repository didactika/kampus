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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The reports progress declares: who took part in an activity, as its type tells it or by who opened it, and where
//! everybody stands in a course.

use std::collections::{BTreeSet, HashMap, HashSet};

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_activities::permissions::VISITS_VIEW;
use kampus_activities::{ModuleId, Opened};
use kampus_activity::people::{Asked, Expected, Roster, Sorted};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::{CourseId, GroupId};
use kampus_module::{
    ReportAsk, ReportCell, ReportFuture, ReportPage, ServiceContext, TakingPartAsk, TakingPartDeclaration,
    WhoTookPart,
};
use uuid::Uuid;

use crate::permissions::TRACKED;
use crate::settings::reports::{COMPLETED, IN_PROGRESS, MISSING, OPENED, TOOK_PART};
use crate::{Progress, sql};

/// Reads the report of who took part in an activity.
pub(crate) fn participation(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move { ask.services.service::<Progress>()?.participation(ask).await })
}

/// Reads the report of who completed a course.
pub(crate) fn completion(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move { ask.services.service::<Progress>()?.completion(ask).await })
}

/// Who reads a report, and the course they read it in.
fn reading(ask: &ReportAsk<'_>) -> Result<(Actor, CourseId)> {
    let actor = Actor::reading(Some(ask.reader), ask.viewing)
        .ok_or_else(|| Error::permission_denied("access.denied"))?;
    let course = ask
        .course
        .ok_or_else(|| Error::internal("reports.course_missing"))?;
    Ok((actor, CourseId::from_uuid(course)))
}

impl Progress {
    /// Who took part in an activity and who did not, by name. A type says who took part in its own; of one that does
    /// not, whoever opened it did.
    async fn participation(&self, ask: ReportAsk<'_>) -> Result<ReportPage> {
        let (actor, course) = reading(&ask)?;
        let unknown = || Error::not_found("activities.module_not_found");
        let id = ModuleId::from_uuid(ask.choices.activity.ok_or_else(unknown)?);
        let module = self.activities.available_module(&actor, id, ask.services).await?;
        let opened: Opened = self
            .activities
            .opened(&actor, id, &module.type_code, ask.services)
            .await?;
        if opened.course != course {
            return Err(unknown());
        }
        let (told, did) = self.who_did(&module.type_code, id, ask.services).await?.unzip();
        let roster = told.map_or(
            Roster {
                review: VISITS_VIEW,
                take_part: TRACKED,
            },
            |told| Roster {
                review: told.review,
                take_part: told.take_part,
            },
        );
        let expected = roster.expected(&opened, ask.services).await?;
        let took_part = match did {
            Some(did) => did.into_iter().map(|(person, at)| (person, Some(at))).collect(),
            None => self.who_opened(id, &expected, &ask).await?,
        };
        let did: Vec<Uuid> = took_part.keys().copied().collect();
        let asked = Asked {
            search: ask.choices.search.clone(),
            group: ask.choices.group.map(GroupId::from_uuid),
            took_part: ask.choices.show.as_deref().map(|show| show == TOOK_PART),
        };
        let found = roster
            .page_of(
                &expected,
                &actor,
                (&opened, &did),
                (&asked, Sorted::default()),
                ask.page,
                ask.services,
            )
            .await?;
        // Who opened it is only for whoever may see the visits of others.
        let visits = self
            .access
            .check(&actor, VISITS_VIEW, opened.module.scope)
            .await?
            .allowed;
        let listed: Vec<Uuid> = found.people.iter().map(|p| p.account.as_uuid()).collect();
        let openers = if visits {
            self.activities.openers(id, &listed).await?
        } else {
            HashMap::new()
        };
        let since = self
            .activities
            .visits_kept_since(ScopeId::from_uuid(ask.campus))
            .await?;
        let rows = found
            .people
            .into_iter()
            .map(|person| {
                let account = person.account.as_uuid();
                let seen = openers.get(&account).copied();
                let state = match (person.took_part, seen) {
                    (true, _) if told.is_some() => TOOK_PART,
                    (true, _) | (false, Some(_)) => OPENED,
                    (false, None) => MISSING,
                };
                vec![
                    ReportCell::person(account, Some(&person.name)),
                    ReportCell::value(state),
                    ReportCell::instant(took_part.get(&account).copied().flatten()),
                    match seen {
                        _ if !visits => ReportCell::Empty,
                        Some(at) => ReportCell::Instant { at },
                        None => ReportCell::NoneSince { since },
                    },
                ]
            })
            .collect();
        Ok(ReportPage {
            rows,
            next: found.next,
            total: Some(found.total),
        })
    }

    /// Who did what an activity is for, with when, as its type declares it; nothing when the type does not say, or not
    /// in this one.
    async fn who_did(
        &self,
        type_code: &str,
        module: ModuleId,
        services: &ServiceContext,
    ) -> Result<Option<(TakingPartDeclaration, WhoTookPart)>> {
        let declared = self.activities.type_declaration(type_code);
        let Some(told) = declared.and_then(|declared| declared.taking_part) else {
            return Ok(None);
        };
        let module = module.as_uuid();
        let did = (told.read)(TakingPartAsk { module, services }).await?;
        Ok(did.map(|did| (told, did)))
    }

    /// Whoever opened an activity, looked for in the whole course only to tell them from the others.
    async fn who_opened(
        &self,
        module: ModuleId,
        expected: &Expected,
        ask: &ReportAsk<'_>,
    ) -> Result<HashMap<Uuid, Option<Timestamp>>> {
        if ask.choices.show.is_none() {
            return Ok(HashMap::new());
        }
        let people: Vec<Uuid> = expected.people.iter().map(PrincipalId::as_uuid).collect();
        let opened = self.activities.opened_by(module, &people).await?;
        Ok(opened.into_iter().map(|person| (person, None)).collect())
    }

    /// Where everybody a course follows stands in it, by name.
    async fn completion(&self, ask: ReportAsk<'_>) -> Result<ReportPage> {
        let (actor, course) = reading(&ask)?;
        let found = self.seen_course(&actor, course).await?;
        let seen: Option<HashSet<Uuid>> = ask.people.map(|people| people.iter().copied().collect());
        let mut people = self.tracked(&found).await?;
        people.retain(|person| seen.as_ref().is_none_or(|seen| seen.contains(&person.as_uuid())));
        if let Some(show) = ask.choices.show.as_deref() {
            let completed = self.completed(course).await?;
            people.retain(|person| completed.contains(&person.as_uuid()) == (show == COMPLETED));
        }
        let lines: Vec<_> = people.iter().map(|person| (person.as_uuid(), *person)).collect();
        let named = self
            .users
            .page_by_name(&lines, ask.choices.search.as_deref(), ask.page)
            .await?;
        let listed: Vec<PrincipalId> = named
            .lines
            .iter()
            .map(|line| PrincipalId::from_uuid(line.key))
            .collect();
        let tracked: BTreeSet<PrincipalId> = listed.iter().copied().collect();
        let standings = self.standings(&actor, &found, &listed, &tracked).await?;
        let rows = named
            .lines
            .iter()
            .zip(standings)
            .map(|(line, (standing, _))| {
                let count = |n: usize| i64::try_from(n).unwrap_or(i64::MAX);
                let done = standing.criteria.iter().filter(|c| c.met).count();
                vec![
                    ReportCell::person(line.key, Some(&line.name)),
                    ReportCell::value(if standing.state == COMPLETED {
                        COMPLETED
                    } else {
                        IN_PROGRESS
                    }),
                    if standing.criteria.is_empty() {
                        ReportCell::Empty
                    } else {
                        ReportCell::Share {
                            done: count(done),
                            of: count(standing.criteria.len()),
                        }
                    },
                    ReportCell::instant(standing.completed_at),
                ]
            })
            .collect();
        Ok(ReportPage {
            rows,
            next: named.next,
            total: Some(named.total),
        })
    }

    /// Everybody who completed a course.
    async fn completed(&self, course: CourseId) -> Result<HashSet<Uuid>> {
        let found: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where course_id = $1 and state = 'completed'",
            self.table("course_state")
        )))
        .bind(course.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found.into_iter().collect())
    }
}
