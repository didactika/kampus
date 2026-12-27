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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The work of everybody, for whoever looks at it: the list with where each one stands, and the work of one person with
//! its grade and what happened to it.

use std::collections::{BTreeSet, HashMap};

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened, Values};
use kampus_activity::people::{Asked, Sorted};
use kampus_common::{Clock, Error, PageRequest, Result, SystemClock};
use kampus_courses::GroupId;
use kampus_module::ServiceContext;
use kampus_users::NamedLine;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::dates::own_dates;
use super::files::OF_WORK;
use super::rules::{self, Stand, closed, late};
use super::store::{Kept, Placed, instant, known, number, state};
use super::{ROSTER, sql};
use crate::module::NAME;
use crate::permissions::SUBMISSIONS_VIEW;
use crate::{
    Around, Assignments, Counts, HandedInFile, Happened, Mark, Neighbour, Order, Person, Reviewing, Standing,
    State, Worker, Workers,
};

/// Which people are listed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    /// Words of their name.
    pub search: Option<String>,
    /// A group they are in.
    pub group: Option<GroupId>,
    /// Where their work stands.
    pub standing: Option<Standing>,
    /// Their order.
    pub order: Order,
}

/// Those a list is made of, besides what the course knows of them.
struct Chosen {
    /// What is asked for of all.
    asked: Asked,
    /// Those to list, where only the assignment knows who they are.
    among: Option<Vec<Uuid>>,
    /// The places of those who do not go by their name.
    places: Vec<(Uuid, String)>,
}

impl Chosen {
    /// What the roster is asked.
    fn sorted(&self) -> (&Asked, Sorted<'_>) {
        let sorted = Sorted {
            among: self.among.as_deref(),
            places: &self.places,
        };
        (&self.asked, sorted)
    }
}

impl Standing {
    /// Whether a piece of work is among those asked for, or may be when it is about its date. Who has none is only
    /// missing.
    const fn has(self, placed: &Placed) -> bool {
        match self {
            Self::HandedIn | Self::Late => matches!(placed.state, State::Submitted),
            Self::ToGrade => placed.to_grade,
            Self::Graded => placed.graded,
            Self::Returned => matches!(placed.state, State::Returned),
            Self::Missing => false,
        }
    }
}

/// The authors of some pieces of work.
fn authors(placed: &[Placed], among: impl Fn(&Placed) -> bool) -> Vec<Uuid> {
    placed.iter().filter(|p| among(p)).map(|p| p.account).collect()
}

impl Assignments {
    /// How everybody the actor looks at stands.
    pub(super) async fn counts(
        &self,
        actor: &Actor,
        opened: &Opened,
        services: &ServiceContext,
    ) -> Result<Counts> {
        let first = PageRequest::first(1);
        let placed = self.placed(opened.module.id).await?;
        let found = self
            .people(actor, (opened, &placed), &Listing::default(), &first, services)
            .await?;
        Ok(found.1)
    }

    /// Who is asked for among those who have a piece of work: by their name and their group and, where only the assignment
    /// knows who they are, those people, in the order they are asked for.
    async fn chosen(&self, opened: &Opened, placed: &[Placed], listing: &Listing) -> Result<Chosen> {
        let mut among = match listing.standing {
            None | Some(Standing::Missing) => None,
            Some(standing) => Some(authors(placed, |p| standing.has(p))),
        };
        if let Some(among) = among
            .as_mut()
            .filter(|_| listing.standing == Some(Standing::Late))
        {
            let people: Vec<PrincipalId> = among.iter().copied().map(PrincipalId::from_uuid).collect();
            let values = self
                .activities
                .effective_values_of_people(&opened.module, &people)
                .await?;
            *among = authors(placed, |p| {
                p.state == State::Submitted
                    && values
                        .get(&PrincipalId::from_uuid(p.account))
                        .is_some_and(|values| late(values, p.handed_in_at))
            });
        }
        let ordered = match listing.order {
            Order::Name => Vec::new(),
            Order::HandedIn => placed
                .iter()
                .filter_map(|p| Some((p.account, p.handed_in_at?)))
                .map(|(account, at)| {
                    let at = at.as_offset_date_time().unix_timestamp_nanos();
                    (account, format!("{at:030}"))
                })
                .collect(),
        };
        Ok(Chosen {
            asked: Asked {
                search: listing.search.clone(),
                group: listing.group,
                took_part: (listing.standing == Some(Standing::Missing)).then_some(false),
            },
            among,
            places: ordered,
        })
    }

    /// A page of people, and how everybody stands.
    async fn people(
        &self,
        actor: &Actor,
        (opened, placed): (&Opened, &[Placed]),
        listing: &Listing,
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<(kampus_activity::people::Participants, Counts)> {
        let chosen = self.chosen(opened, placed, listing).await?;
        let handed_in = authors(placed, |p| p.state == State::Submitted);
        let found = ROSTER
            .page_among(actor, (opened, &handed_in), chosen.sorted(), page, services)
            .await?;
        let seen: Option<BTreeSet<Uuid>> = self
            .activities
            .reviewed(
                actor,
                SUBMISSIONS_VIEW,
                (opened.course, &opened.module),
                listing.group,
            )
            .await?
            .map(|people| people.into_iter().collect());
        let waiting = placed
            .iter()
            .filter(|p| p.to_grade && seen.as_ref().is_none_or(|seen| seen.contains(&p.account)));
        let counts = Counts {
            expected: found.expected,
            handed_in: found.took_part,
            to_grade: i64::try_from(waiting.count()).unwrap_or(i64::MAX),
        };
        Ok((found, counts))
    }

    /// A page of the people of an assignment with where the work of each stands, by name or by when they handed in: those
    /// of a search, of a group or at one point. Needs `activity_assignment.submissions.view`, and it reaches only the people whose work the actor may
    /// look at.
    ///
    /// # Errors
    ///
    /// Those of opening it and of [`Roster::page`](kampus_activity::people::Roster::page).
    pub async fn workers(
        &self,
        actor: &Actor,
        id: ModuleId,
        listing: &Listing,
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<Workers> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.listed(actor, &opened, (listing, page), services).await
    }

    /// The people of an assignment already opened, as [`Assignments::workers`] tells them.
    pub(super) async fn listed(
        &self,
        actor: &Actor,
        opened: &Opened,
        (listing, page): (&Listing, &PageRequest),
        services: &ServiceContext,
    ) -> Result<Workers> {
        let id = opened.module.id;
        let placed = self.placed(id).await?;
        let (found, counts) = self
            .people(actor, (opened, &placed), listing, page, services)
            .await?;
        let accounts: Vec<PrincipalId> = found.people.iter().map(|p| p.account).collect();
        let ids: Vec<Uuid> = accounts.iter().map(PrincipalId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select s.account_id, s.state, s.handed_in_at, s.returned_at, s.words, s.text is null as no_text, s.version,
                    g.value, g.graded_at, g.version as grade_version,
                    (select count(*) from {} f where f.submission_id = s.id) as files
             from {} s left join {} g on g.submission_id = s.id
             where s.course_module_id = $1 and s.account_id = any($2)",
            self.table("submission_file"),
            self.table("submission"),
            self.table("grade")
        )))
        .bind(id.as_uuid())
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let rows: HashMap<Uuid, &PgRow> = rows.iter().map(|row| (row.get("account_id"), row)).collect();
        let waiting: BTreeSet<Uuid> = authors(&placed, |p| p.to_grade).into_iter().collect();
        let mut values = self
            .activities
            .effective_values_of_people(&opened.module, &accounts)
            .await?;
        let mut own = self.activities.exceptions_of_people(id, &accounts).await?;
        let manages = !own.is_empty() && self.moves_dates(actor, opened.module.scope).await?;
        let drafts = rules::of(&opened.module.settings).drafts;
        let items = found.people.into_iter().map(|person| {
            let key = person.account.as_uuid();
            let row = rows.get(&key);
            let state = row.map(|row| state(row));
            let shown = row.filter(|_| state != Some(State::Draft));
            let blank = row.is_none_or(|row| row.get("no_text") && row.get::<i64, _>("files") == 0);
            let stand = Stand {
                state,
                returned_at: row.and_then(|row| instant(row, "returned_at")),
                graded: false,
            };
            let handed_in_at = row.and_then(|row| instant(row, "handed_in_at"));
            let values = values.remove(&person.account).unwrap_or_default();
            let own = own.remove(&person.account);
            Worker {
                key,
                account: person.account,
                name: person.name,
                active: person.active,
                state,
                handed_in_at,
                late: state == Some(State::Submitted) && late(&values, handed_in_at),
                due_at: values.due_at,
                cutoff_at: values.cutoff_at,
                dates_version: own.as_ref().map_or(0, |own| own.version),
                own_dates: own.and_then(|own| own_dates(own, manages)),
                files: shown.map_or(0, |row| row.get("files")),
                words: shown.map_or(0, |row| i64::from(row.get::<i32, _>("words"))),
                to_grade: waiting.contains(&key),
                grade: row.and_then(|row| number(row, "value")),
                graded_at: row.and_then(|row| instant(row, "graded_at")),
                work_version: row
                    .filter(|_| is_shown(&values, stand, blank, drafts))
                    .map_or(0, |row| row.get("version")),
                grade_version: row
                    .and_then(|row| row.get::<Option<i32>, _>("grade_version"))
                    .unwrap_or_default(),
            }
        });
        Ok(Workers {
            items: items.collect(),
            next: found.next,
            total: found.total,
            counts,
        })
    }

    /// What comes before and after the work of somebody among those [`Assignments::workers`] lists, to go through them one
    /// by one: also when it is no longer among them, such as once it was graded. Needs
    /// `activity_assignment.submissions.view`.
    ///
    /// # Errors
    ///
    /// Those of [`Assignments::workers`] and of [`Assignments::work_of`].
    pub async fn around(
        &self,
        actor: &Actor,
        (id, key): (ModuleId, Uuid),
        listing: &Listing,
        services: &ServiceContext,
    ) -> Result<Around> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let account = PrincipalId::from_uuid(key);
        self.require_looks_at(actor, SUBMISSIONS_VIEW, &opened, account)
            .await?;
        let placed = self.placed(id).await?;
        let chosen = self.chosen(&opened, &placed, listing).await?;
        let handed_in = authors(&placed, |p| p.state == State::Submitted);
        let beside = ROSTER
            .beside(actor, (&opened, &handed_in), chosen.sorted(), account, services)
            .await?;
        let neighbour = |line: NamedLine| Neighbour {
            key: line.key,
            name: line.name,
        };
        Ok(Around {
            previous: beside.previous.map(neighbour),
            next: beside.next.map(neighbour),
            place: beside.place,
            total: beside.total,
        })
    }

    /// Whether the actor looks, with a permission, at the work of somebody in an assignment.
    pub(super) async fn looks_at(
        &self,
        actor: &Actor,
        permission: &str,
        opened: &Opened,
        account: PrincipalId,
    ) -> Result<bool> {
        let reviewed = self
            .activities
            .reviewed_among(actor, permission, opened.course, &[&opened.module])
            .await?
            .pop();
        Ok(reviewed.is_some_and(|reviewed| {
            reviewed
                .people
                .is_none_or(|people| people.contains(&account.as_uuid()))
        }))
    }

    /// Refuses somebody whose work the actor does not look at, and who has nothing to do in the assignment.
    pub(super) async fn require_looks_at(
        &self,
        actor: &Actor,
        permission: &str,
        opened: &Opened,
        account: PrincipalId,
    ) -> Result<()> {
        self.access
            .require_while_frozen(actor, permission, opened.module.scope)
            .await?;
        let unknown = || Error::not_found("activity_assignment.person_unknown");
        if !self.looks_at(actor, permission, opened, account).await? {
            return Err(unknown());
        }
        if self.hands_in(opened, account).await? {
            return Ok(());
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let kept = self.kept_in(&mut conn, opened.module.id, account).await?;
        kept.map(drop).ok_or_else(unknown)
    }

    /// The work of somebody with its grade and what happened to it. A draft its author may still change is said to be
    /// there and not shown. Needs `activity_assignment.submissions.view`.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`, and `not_found` (`activity_assignment.person_unknown`) for somebody whose
    /// work is not theirs to look at.
    pub async fn work_of(
        &self,
        actor: &Actor,
        (id, key): (ModuleId, Uuid),
        services: &ServiceContext,
    ) -> Result<Reviewing> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.reviewed(actor, (&opened, PrincipalId::from_uuid(key))).await
    }

    /// What of a piece of work whoever looks at the work of others finds: a draft is told and not shown while its author may
    /// still change it.
    pub(super) async fn seen_in(
        &self,
        conn: &mut PgConnection,
        (opened, values): (&Opened, &Values),
        kept: &Kept,
    ) -> Result<Seen> {
        let files = self.files_in(conn, OF_WORK, kept.id).await?;
        let blank = kept.state == State::Draft && kept.text.is_none() && files.is_empty();
        let drafts = rules::of(&opened.module.settings).drafts;
        let shown = is_shown(values, kept.stand(), blank, drafts);
        Ok(Seen {
            state: (!blank).then_some(kept.state),
            files: shown.then_some(files),
        })
    }

    /// The work of somebody in an assignment already opened.
    pub(super) async fn reviewed(
        &self,
        actor: &Actor,
        (opened, account): (&Opened, PrincipalId),
    ) -> Result<Reviewing> {
        self.require_looks_at(actor, SUBMISSIONS_VIEW, opened, account)
            .await?;
        let id = opened.module.id;
        let values = self.activities.effective_values(id, account).await?;
        let own = self
            .activities
            .exceptions_of_people(id, &[account])
            .await?
            .remove(&account);
        let manages = own.is_some() && self.moves_dates(actor, opened.module.scope).await?;
        let mut told = Reviewing {
            key: account.as_uuid(),
            person: Person {
                account,
                name: String::new(),
            },
            active: self.courses.takes_part(opened.course, account).await?,
            state: None,
            work: None,
            due_at: values.due_at,
            cutoff_at: values.cutoff_at,
            dates_version: own.as_ref().map_or(0, |own| own.version),
            own_dates: own.and_then(|own| own_dates(own, manages)),
            version: 0,
            mark: None,
            to_grade: false,
            history: Vec::new(),
        };
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let (mut mark, mut history) = (None, Vec::new());
        if let Some(kept) = self.kept_in(&mut conn, id, account).await? {
            mark = self.mark_in(&mut conn, (kept.id, id, account)).await?;
            history = self.history_in(&mut conn, kept.id).await?;
            told.to_grade = kept.to_grade();
            let seen = self.seen_in(&mut conn, (opened, &values), &kept).await?;
            told.state = seen.state;
            told.version = seen.version(&kept);
            if let Some(files) = seen.files {
                let note = self.last_note_in(&mut conn, kept.id).await?;
                told.work = Some(kept.told(files, note, &values));
            }
        }
        drop(conn);
        let mut people: Vec<PrincipalId> = history.iter().filter_map(|(_, by)| *by).collect();
        people.push(account);
        people.extend(mark.as_ref().and_then(|(_, by)| *by));
        let names = self.users.names(&people).await?;
        told.person.name = names.get(&account).cloned().unwrap_or_default();
        told.mark = mark.map(|(mark, by)| Mark {
            by: known(&names, by),
            ..mark
        });
        told.history = history
            .into_iter()
            .map(|(happened, by)| Happened {
                by: known(&names, by),
                ..happened
            })
            .collect();
        Ok(told)
    }
}

/// What whoever looks at the work of others finds of a piece of work.
pub(super) struct Seen {
    /// Where it stands; none before its author keeps anything.
    state: Option<State>,
    /// Its files, when it is shown to them.
    files: Option<Vec<HandedInFile>>,
}

impl Seen {
    /// The version of what they find: 0 when nothing is shown, so a draft that goes on is not another one for them.
    pub(super) const fn version(&self, kept: &Kept) -> i32 {
        if self.files.is_some() { kept.version } else { 0 }
    }
}

/// Whether whoever looks at the work of others reads a piece of work: a draft, once its author can no longer change it.
fn is_shown(values: &Values, stand: Stand, blank: bool, drafts: bool) -> bool {
    !blank
        && (stand.state != Some(State::Draft) || closed(values, SystemClock.now(), stand, drafts).is_some())
}

/// Whether the author of a piece of work can no longer change it, so whoever looks at the work of others reads it also
/// when it is a draft.
pub(super) fn is_over(opened: &Opened, values: &Values, kept: &Kept) -> bool {
    let drafts = rules::of(&opened.module.settings).drafts;
    closed(values, SystemClock.now(), kept.stand(), drafts).is_some()
}
