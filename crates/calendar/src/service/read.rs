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
// @package   kampus-calendar
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a calendar shows in a window of time: the entries the actor sees, the events of the calendars a scope
//! subscribes to and, for courses, the dates of their activities as they apply to the person who asks. Someone in
//! dozens of courses is answered with the same number of queries as someone in one.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use kampus_access::{Actor, PrincipalId, ScopeId, ScopeKind, person_only};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::{CourseId, Entrance, GroupId, Named};
use kampus_module::ServiceContext;

use sqlx::Row;

use super::entry::{COLUMNS, entry};
use super::occurrence::{Change, Series, occurrences};
use super::person;
use crate::permissions::{MANAGE, VIEW};
use crate::{Agenda, Calendar, Entry, Followed, Item, ItemKind, sql};

/// The longest window a calendar answers for.
const LONGEST_WINDOW: time::Duration = time::Duration::days(366);

/// Fails unless the window is a real one that is not too long.
fn require_window(from: Timestamp, to: Timestamp) -> Result<()> {
    if to <= from || to.as_offset_date_time() - from.as_offset_date_time() > LONGEST_WINDOW {
        return Err(Error::validation(
            "calendar.window_invalid",
            vec![kampus_common::FieldError::new("to", "window")],
        ));
    }
    Ok(())
}

/// The calendars one reading looks at.
struct Reading<'a> {
    /// Whose personal entries, when they are read.
    owner: Option<PrincipalId>,
    /// The scopes, which the actor may read already.
    scopes: &'a [ScopeId],
    /// Those of them whose entries the actor manages, or would if they were not archived: they see the entries of every
    /// group.
    managed: &'a BTreeSet<ScopeId>,
    /// The start of the window.
    from: Timestamp,
    /// The end of the window.
    to: Timestamp,
}

impl Calendar {
    /// The entries of some scopes and the personal ones of someone that touch a window, with the events of the
    /// calendars the scopes subscribe to.
    async fn entries_among(&self, actor: &Actor, reading: &Reading<'_>) -> Result<Vec<Item>> {
        let scopes: Vec<uuid::Uuid> = reading.scopes.iter().map(ScopeId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where (scope_id = any($1) or owner_id = $2)
             and starts_at < $4 and (ends_at > $3 or recurrence is not null) order by starts_at, id",
            self.table("entry")
        )))
        .bind(&scopes)
        .bind(reading.owner.map(|o| o.as_uuid()))
        .bind(reading.from.as_offset_date_time())
        .bind(reading.to.as_offset_date_time())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut found: Vec<Entry> = rows.iter().map(entry).collect();
        let of_groups =
            |e: &Entry| e.group.is_some() && !e.scope.is_some_and(|s| reading.managed.contains(&s));
        if found.iter().any(of_groups) {
            let mine: HashSet<GroupId> = match person(actor) {
                Some(account) => self
                    .courses
                    .memberships_of(account)
                    .await?
                    .into_iter()
                    .map(|(group, _)| group)
                    .collect(),
                None => HashSet::new(),
            };
            found.retain(|e| !of_groups(e) || e.group.is_some_and(|g| mine.contains(&g)));
        }
        let changes = self.changes_of(&found).await?;
        let mut items = Vec::with_capacity(found.len());
        for entry in &found {
            let changes = changes.get(&entry.id.as_uuid()).map_or(&[][..], Vec::as_slice);
            items.extend(occurrences(&Series::of(entry), changes, reading.from, reading.to));
        }
        items.extend(self.imported_among(&scopes, reading.from, reading.to).await?);
        items.sort_by_key(|i| i.starts_at);
        Ok(items)
    }

    /// The changes of single occurrences of the entries that repeat, by entry.
    async fn changes_of(&self, entries: &[Entry]) -> Result<HashMap<uuid::Uuid, Vec<Change>>> {
        let repeating: Vec<uuid::Uuid> = entries
            .iter()
            .filter(|e| e.recurrence.is_some())
            .map(|e| e.id.as_uuid())
            .collect();
        if repeating.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = sqlx::query(sql(format!(
            "select entry_id, occurrence_at, cancelled, title, starts_at, ends_at from {} where entry_id = any($1)",
            self.table("entry_exception")
        )))
        .bind(&repeating)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut changes: HashMap<uuid::Uuid, Vec<Change>> = HashMap::new();
        for row in &rows {
            let moment = |c: &str| {
                row.get::<Option<time::OffsetDateTime>, _>(c)
                    .map(Timestamp::from_offset_date_time)
            };
            changes.entry(row.get("entry_id")).or_default().push(Change {
                occurrence: Timestamp::from_offset_date_time(row.get("occurrence_at")),
                cancelled: row.get("cancelled"),
                title: row.get("title"),
                starts_at: moment("starts_at"),
                ends_at: moment("ends_at"),
            });
        }
        Ok(changes)
    }

    /// The events of the calendars some scopes subscribe to, in a window; recurring ones are expanded in UTC.
    async fn imported_among(
        &self,
        scopes: &[uuid::Uuid],
        from: Timestamp,
        to: Timestamp,
    ) -> Result<Vec<Item>> {
        if scopes.is_empty() {
            return Ok(Vec::new());
        }
        let rows = sqlx::query(sql(format!(
            "select s.scope_id, e.title, e.starts_at, e.ends_at, e.all_day, e.recurrence from {} e
             join {} s on s.id = e.subscription_id
             where s.scope_id = any($1) and e.starts_at < $3 and (e.ends_at > $2 or e.recurrence is not null)
             order by e.starts_at",
            self.table("imported_entry"),
            self.table("subscription")
        )))
        .bind(scopes)
        .bind(from.as_offset_date_time())
        .bind(to.as_offset_date_time())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut items = Vec::new();
        for row in &rows {
            let series = Series {
                kind: ItemKind::Imported,
                entry: None,
                scope: Some(ScopeId::from_uuid(row.get("scope_id"))),
                title: row.get("title"),
                starts_at: Timestamp::from_offset_date_time(row.get("starts_at")),
                ends_at: Timestamp::from_offset_date_time(row.get("ends_at")),
                all_day: row.get("all_day"),
                time_zone: "UTC",
                recurrence: row.get("recurrence"),
            };
            items.extend(occurrences(&series, &[], from, to));
        }
        Ok(items)
    }

    /// When each course module the actor may open in some courses opens, is due, closes and stops accepting late work
    /// in a window, with the exceptions of the actor applied; none for a visitor.
    async fn dates_among(
        &self,
        actor: &Actor,
        courses: &BTreeMap<CourseId, ScopeId>,
        from: Timestamp,
        to: Timestamp,
        services: &ServiceContext,
    ) -> Result<Vec<Item>> {
        let Some(person) = person(actor) else {
            return Ok(Vec::new());
        };
        let ids: Vec<CourseId> = courses.keys().copied().collect();
        let mut items = Vec::new();
        for dated in self
            .activities
            .dates_among(person, actor, &ids, (from, to), services)
            .await?
        {
            for (kind, at) in [
                (ItemKind::Opens, dated.values.opens_at),
                (ItemKind::Due, dated.values.due_at),
                (ItemKind::Closes, dated.values.closes_at),
                (ItemKind::Cutoff, dated.values.cutoff_at),
            ] {
                if let Some(at) = at.filter(|at| *at >= from && *at < to) {
                    items.push(Item {
                        kind,
                        title: dated.module.title.clone(),
                        starts_at: at,
                        ends_at: None,
                        all_day: false,
                        time_zone: None,
                        occurrence: None,
                        entry: None,
                        course_module: Some(dated.module.id),
                        scope: courses.get(&dated.course).copied(),
                    });
                }
            }
        }
        Ok(items)
    }

    /// The entries of a scope the actor sees that touch a window, or their personal entries when no scope is
    /// given.
    ///
    /// # Errors
    ///
    /// `validation` (`calendar.window_invalid`) for a window that is empty or longer than a year,
    /// `permission_denied` without `calendar.view` in the scope, `not_found` for a course or a category the actor
    /// does not see.
    pub async fn entries_for(
        &self,
        actor: &Actor,
        scope: Option<ScopeId>,
        from: Timestamp,
        to: Timestamp,
    ) -> Result<Vec<Item>> {
        require_window(from, to)?;
        let Some(scope) = scope else {
            person_only()?;
            let owner = person(actor).ok_or_else(|| Error::permission_denied("access.denied"))?;
            let reading = Reading {
                owner: Some(owner),
                scopes: &[],
                managed: &BTreeSet::new(),
                from,
                to,
            };
            return self.entries_among(actor, &reading).await;
        };
        self.require_reading(actor, scope, "calendar.scope_not_found")
            .await?;
        self.entries_of(actor, scope, from, to).await
    }

    /// Fails unless the actor reads the calendar of a scope: with the permission, or as a guest of its course.
    async fn require_reading(&self, actor: &Actor, scope: ScopeId, unknown: &'static str) -> Result<()> {
        match self.courses.entrance(actor, scope).await? {
            None => Err(Error::not_found(unknown)),
            Some(Entrance::Guest) => Ok(()),
            Some(Entrance::Member) => self.access.require(actor, VIEW, scope).await,
        }
    }

    /// The entries of a scope the actor may read already.
    async fn entries_of(
        &self,
        actor: &Actor,
        scope: ScopeId,
        from: Timestamp,
        to: Timestamp,
    ) -> Result<Vec<Item>> {
        let managed = self
            .access
            .allowed_among_while_frozen(actor, MANAGE, &[scope])
            .await?;
        let reading = Reading {
            owner: None,
            scopes: &[scope],
            managed: &managed,
            from,
            to,
        };
        self.entries_among(actor, &reading).await
    }

    /// The calendar of a course in a window: its entries, and when each course module the actor may open opens,
    /// is due, closes and stops accepting late work, with the exceptions of the actor applied.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not see, `validation` for the window, `permission_denied`
    /// without `calendar.view` in the course.
    pub async fn course_calendar(
        &self,
        actor: &Actor,
        course: CourseId,
        from: Timestamp,
        to: Timestamp,
        services: &ServiceContext,
    ) -> Result<Vec<Item>> {
        require_window(from, to)?;
        let found = self.courses.course(course).await?;
        self.require_reading(actor, found.scope, "courses.course_not_found")
            .await?;
        let mut items = self.entries_of(actor, found.scope, from, to).await?;
        let courses = BTreeMap::from([(course, found.scope)]);
        items.extend(self.dates_among(actor, &courses, from, to, services).await?);
        items.sort_by_key(|i| i.starts_at);
        Ok(items)
    }

    /// What a person sees in a window across the calendars they follow: their own entries, and the entries,
    /// the events read from other calendars and the dates of activities of the campus, the categories and the
    /// courses they take part in, each calendar told with its name and whether they may add entries to it.
    ///
    /// # Errors
    ///
    /// `validation` (`calendar.window_invalid`) for the window, `permission_denied` for a visitor.
    pub async fn agenda(
        &self,
        actor: &Actor,
        from: Timestamp,
        to: Timestamp,
        services: &ServiceContext,
    ) -> Result<Agenda> {
        require_window(from, to)?;
        let owner = person(actor).ok_or_else(|| Error::permission_denied("access.denied"))?;
        let mut places = self.access.taking_part(actor).await?;
        places
            .retain(|(_, kind)| matches!(kind, ScopeKind::Campus | ScopeKind::Category | ScopeKind::Course));
        let scopes: Vec<ScopeId> = places.iter().map(|(scope, _)| *scope).collect();
        let named: BTreeMap<ScopeId, Named> = self
            .courses
            .named(&scopes)
            .await?
            .into_iter()
            .map(|n| (n.scope, n))
            .collect();
        let entered = self.courses.entered_among(actor, &scopes).await?;
        let viewed = self.access.allowed_among(actor, VIEW, &scopes).await?;
        places.retain(|(scope, kind)| {
            viewed.contains(scope)
                && entered.contains(scope)
                && (*kind == ScopeKind::Campus || named.contains_key(scope))
        });
        let scopes: Vec<ScopeId> = places.iter().map(|(scope, _)| *scope).collect();
        let managed = self
            .access
            .allowed_among_while_frozen(actor, MANAGE, &scopes)
            .await?;
        let writable: Vec<ScopeId> = managed.iter().copied().collect();
        let writable = self.access.allowed_among(actor, MANAGE, &writable).await?;
        let reading = Reading {
            owner: Some(owner),
            scopes: &scopes,
            managed: &managed,
            from,
            to,
        };
        let mut items = self.entries_among(actor, &reading).await?;
        let courses: BTreeMap<CourseId, ScopeId> = scopes
            .iter()
            .filter_map(|scope| Some((named.get(scope)?.course?, *scope)))
            .collect();
        items.extend(self.dates_among(actor, &courses, from, to, services).await?);
        items.sort_by_key(|i| i.starts_at);
        let mut calendars: Vec<Followed> = places
            .into_iter()
            .map(|(scope, kind)| {
                let name = named.get(&scope);
                Followed {
                    scope,
                    kind,
                    course: name.and_then(|n| n.course),
                    name: name.map(|n| n.name.clone()),
                    manages: writable.contains(&scope),
                }
            })
            .collect();
        calendars.sort_by(|a, b| (rank(a.kind), &a.name).cmp(&(rank(b.kind), &b.name)));
        Ok(Agenda { items, calendars })
    }
}

/// Where a kind of calendar goes in a list: the campus, then categories, then courses.
const fn rank(kind: ScopeKind) -> u8 {
    match kind {
        ScopeKind::Campus => 0,
        ScopeKind::Category => 1,
        _ => 2,
    }
}
