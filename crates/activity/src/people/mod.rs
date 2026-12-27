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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The people of an activity, for whoever looks at the work of others in it: those who are to take part and those who
//! did, by name and a page at a time, found by their name, their group and whether they took part. A type says who took
//! part, which only it knows; who may be looked at, who is expected and what they are called are answered here.

use std::collections::BTreeSet;

use kampus_access::{Access, Actor, PrincipalId};
use kampus_activities::{Activities, Opened};
use kampus_common::{Cursor, PageRequest, Result};
use kampus_courses::{Courses, GroupId};
use kampus_module::ServiceContext;
use kampus_users::{Beside, Line, Placed, Users};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// What the people of an activity may do in it, by the permissions of its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roster {
    /// The permission to look at the work of others.
    pub review: &'static str,
    /// The permission to take part, whose holders in the course are expected to.
    pub take_part: &'static str,
}

/// Which people are asked for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
pub struct Asked {
    /// Words of their name.
    pub search: Option<String>,
    /// A group they are in.
    pub group: Option<GroupId>,
    /// Those who took part, or those who are expected to and did not; both without it.
    pub took_part: Option<bool>,
}

/// The people of a list that a type sorts in its own way, which only it knows how.
#[derive(Debug, Clone, Copy, Default)]
pub struct Sorted<'l> {
    /// Those to list, instead of the ones who took part or did not.
    pub among: Option<&'l [Uuid]>,
    /// The places of those who do not go by their name, such as the moment each handed something in: who has none comes after
    /// all of them.
    pub places: &'l [Placed],
}

/// A person of an activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Participant {
    /// The person.
    pub account: PrincipalId,
    /// The name they show.
    pub name: String,
    /// Whether they take part in the course now; what somebody who left did stays.
    pub active: bool,
    /// Whether they took part in the activity.
    pub took_part: bool,
}

/// A page of the people of an activity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participants {
    /// The people of the page, in the order of their names.
    pub people: Vec<Participant>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many people the search finds in all.
    pub total: i64,
    /// Of all those who may be looked at, how many are expected to take part.
    pub expected: i64,
    /// Of those expected, how many did.
    pub took_part: i64,
}

/// Who is expected to take part in an activity, whoever asks, found once for a list that needs it more than once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expected {
    /// Those expected to take part.
    pub people: BTreeSet<PrincipalId>,
    /// Everybody who takes part in the course now, expected or not.
    there: BTreeSet<PrincipalId>,
}

/// Those asked for of an activity.
struct Found {
    /// The people asked for.
    lines: Vec<Line>,
    /// Who is expected to take part in the activity.
    expected: BTreeSet<Uuid>,
    /// Who did.
    did: BTreeSet<Uuid>,
}

/// A number of people as it is told.
fn count(people: usize) -> i64 {
    i64::try_from(people).unwrap_or(i64::MAX)
}

impl Roster {
    /// A page of the people of an activity, among those the actor may look at: in separate groups, those of their own.
    /// It asks the same number of queries however many people there are.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission to look at the work of others or for a group that is not theirs, and
    /// `validation` (`common.page_invalid`) for a cursor of another list.
    pub async fn page(
        &self,
        actor: &Actor,
        (opened, took_part): (&Opened, &[Uuid]),
        asked: &Asked,
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<Participants> {
        self.page_among(
            actor,
            (opened, took_part),
            (asked, Sorted::default()),
            page,
            services,
        )
        .await
    }

    /// As [`Roster::page`], of the people and in the places a type gives: one that sorts people in its own way, such as those
    /// whose work waits for a grade, knows who they are. How many are expected and did is still told of all.
    ///
    /// # Errors
    ///
    /// Those of [`Roster::page`].
    pub async fn page_among(
        &self,
        actor: &Actor,
        (opened, took_part): (&Opened, &[Uuid]),
        (asked, sorted): (&Asked, Sorted<'_>),
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<Participants> {
        let expected = self.expected(opened, services).await?;
        self.page_of(
            &expected,
            actor,
            (opened, took_part),
            (asked, sorted),
            page,
            services,
        )
        .await
    }

    /// As [`Roster::page_among`], for whoever found who is expected before.
    ///
    /// # Errors
    ///
    /// Those of [`Roster::page`].
    pub async fn page_of(
        &self,
        all: &Expected,
        actor: &Actor,
        (opened, took_part): (&Opened, &[Uuid]),
        (asked, sorted): (&Asked, Sorted<'_>),
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<Participants> {
        let Found { lines, expected, did } = self
            .found(all, actor, (opened, took_part), (asked, sorted.among), services)
            .await?;
        let named = services
            .service::<Users>()?
            .page_by_place(&lines, sorted.places, asked.search.as_deref(), page)
            .await?;
        Ok(Participants {
            people: named
                .lines
                .into_iter()
                .map(|line| {
                    let account = PrincipalId::from_uuid(line.key);
                    Participant {
                        account,
                        name: line.name,
                        active: all.there.contains(&account),
                        took_part: did.contains(&line.key),
                    }
                })
                .collect(),
            next: named.next,
            total: named.total,
            expected: count(expected.len()),
            took_part: count(expected.intersection(&did).count()),
        })
    }

    /// Who comes before and after somebody among those [`Roster::page_among`] lists, for whoever goes through them one by
    /// one: also when they are no longer among them, such as once their work was graded.
    ///
    /// # Errors
    ///
    /// Those of [`Roster::page`].
    pub async fn beside(
        &self,
        actor: &Actor,
        (opened, took_part): (&Opened, &[Uuid]),
        (asked, sorted): (&Asked, Sorted<'_>),
        who: PrincipalId,
        services: &ServiceContext,
    ) -> Result<Beside> {
        let all = self.expected(opened, services).await?;
        let found = self
            .found(&all, actor, (opened, took_part), (asked, sorted.among), services)
            .await?;
        let who = (who.as_uuid(), who);
        services
            .service::<Users>()?
            .beside_by_place(&found.lines, sorted.places, asked.search.as_deref(), who)
            .await
    }

    /// Those asked for, before their names are read, and who is expected and did among those the actor may look at.
    async fn found(
        &self,
        all: &Expected,
        actor: &Actor,
        (opened, took_part): (&Opened, &[Uuid]),
        (asked, among): (&Asked, Option<&[Uuid]>),
        services: &ServiceContext,
    ) -> Result<Found> {
        let seen = services
            .service::<Activities>()?
            .reviewed(actor, self.review, (opened.course, &opened.module), asked.group)
            .await?
            .map(|people| people.into_iter().collect::<BTreeSet<Uuid>>());
        let is_seen = |person: &Uuid| seen.as_ref().is_none_or(|seen| seen.contains(person));
        let expected: BTreeSet<Uuid> = all
            .people
            .iter()
            .map(PrincipalId::as_uuid)
            .filter(is_seen)
            .collect();
        let did: BTreeSet<Uuid> = took_part.iter().copied().filter(is_seen).collect();
        let found: BTreeSet<Uuid> = match (among, asked.took_part) {
            (Some(among), _) => among.iter().copied().filter(is_seen).collect(),
            (None, Some(true)) => did.clone(),
            (None, Some(false)) => expected.difference(&did).copied().collect(),
            (None, None) => expected.union(&did).copied().collect(),
        };
        let lines = found
            .into_iter()
            .map(|person| (person, PrincipalId::from_uuid(person)))
            .collect();
        Ok(Found { lines, expected, did })
    }

    /// Everybody who is expected to take part in an activity and did not, whoever asks: for a job that reminds them.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn missing(
        &self,
        opened: &Opened,
        took_part: &[Uuid],
        services: &ServiceContext,
    ) -> Result<Vec<PrincipalId>> {
        let did: BTreeSet<&Uuid> = took_part.iter().collect();
        let expected = self.expected(opened, services).await?;
        Ok(expected
            .people
            .into_iter()
            .filter(|person| !did.contains(&person.as_uuid()))
            .collect())
    }

    /// Who is expected to take part in an activity, whoever asks.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn expected(&self, opened: &Opened, services: &ServiceContext) -> Result<Expected> {
        let there = services
            .service::<Courses>()?
            .participants_of(opened.course)
            .await?;
        let people = services
            .service::<Access>()?
            .holding_among(&there, self.take_part, opened.module.scope)
            .await?;
        Ok(Expected {
            people,
            there: there.into_iter().collect(),
        })
    }
}
