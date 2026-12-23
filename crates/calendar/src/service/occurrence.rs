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

//! The items an entry, or an event read from another calendar, gives in a window: itself, or each time it repeats with
//! the changes of single occurrences applied.

use std::collections::{BTreeMap, BTreeSet};

use jiff::tz::TimeZone;
use kampus_access::ScopeId;
use kampus_common::Timestamp;

use super::entry::{from_jiff, to_jiff};
use crate::support::recurrence::Rule;
use crate::{Entry, EntryId, Item, ItemKind};

/// What happens once, or again and again by a rule.
pub(super) struct Series<'a> {
    /// What kind of item it gives.
    pub(super) kind: ItemKind,
    /// The entry it is, when it is one.
    pub(super) entry: Option<EntryId>,
    /// The scope it is in; none for a personal entry.
    pub(super) scope: Option<ScopeId>,
    /// Its title.
    pub(super) title: String,
    /// When it starts the first time.
    pub(super) starts_at: Timestamp,
    /// When it ends the first time.
    pub(super) ends_at: Timestamp,
    /// Whether it lasts whole days.
    pub(super) all_day: bool,
    /// The time zone its times of day and its days are in.
    pub(super) time_zone: &'a str,
    /// The rule it repeats by.
    pub(super) recurrence: Option<String>,
}

impl<'a> Series<'a> {
    /// The series of an entry.
    pub(super) fn of(entry: &'a Entry) -> Self {
        Self {
            kind: ItemKind::Entry,
            entry: Some(entry.id),
            scope: entry.scope,
            title: entry.title.clone(),
            starts_at: entry.starts_at,
            ends_at: entry.ends_at,
            all_day: entry.all_day,
            time_zone: &entry.time_zone,
            recurrence: entry.recurrence.clone(),
        }
    }

    /// The item it gives at a moment.
    fn item(&self, starts_at: Timestamp, ends_at: Timestamp, occurrence: Option<Timestamp>) -> Item {
        Item {
            kind: self.kind,
            title: self.title.clone(),
            starts_at,
            ends_at: Some(ends_at),
            all_day: self.all_day,
            time_zone: self.all_day.then(|| self.time_zone.to_owned()),
            occurrence,
            entry: self.entry,
            course_module: None,
            scope: self.scope,
        }
    }
}

/// The change of one occurrence of an entry that repeats, named by when the rule starts it.
pub(super) struct Change {
    /// When the rule starts it.
    pub(super) occurrence: Timestamp,
    /// Whether it does not happen.
    pub(super) cancelled: bool,
    /// Its own title.
    pub(super) title: Option<String>,
    /// When it starts instead.
    pub(super) starts_at: Option<Timestamp>,
    /// When it ends instead.
    pub(super) ends_at: Option<Timestamp>,
}

/// When an occurrence of a series that starts at a moment ends: as long after it as the first one lasts, or as many
/// days for whole days, which are not always of twenty-four hours.
fn end_of(series: &Series<'_>, zone: &TimeZone, starts_at: Timestamp) -> Timestamp {
    let length = series.ends_at.as_offset_date_time() - series.starts_at.as_offset_date_time();
    let days = (length.whole_hours() + 12) / 24;
    if series.all_day
        && let Ok(days) = jiff::Span::new().try_days(days)
        && let Ok(ends) = to_jiff(starts_at)
            .to_zoned_datetime(zone.clone())
            .checked_add(days)
    {
        return from_jiff(ends.timestamp());
    }
    Timestamp::from_offset_date_time(starts_at.as_offset_date_time() + length)
}

/// The items of a series that touch a window. An occurrence moved into the window is there even when the rule starts
/// it outside, and one moved out of it is not.
pub(super) fn occurrences(
    series: &Series<'_>,
    changes: &[Change],
    from: Timestamp,
    to: Timestamp,
) -> Vec<Item> {
    let touches = |item: &Item| item.starts_at < to && item.ends_at.is_none_or(|ends| ends > from);
    let Some(recurrence) = series.recurrence.as_deref() else {
        let once = series.item(series.starts_at, series.ends_at, None);
        return Some(once).filter(touches).into_iter().collect();
    };
    let (Ok(rule), Ok(zone)) = (Rule::parse(recurrence), TimeZone::get(series.time_zone)) else {
        return Vec::new();
    };
    let length = series.ends_at.as_offset_date_time() - series.starts_at.as_offset_date_time();
    let earliest =
        Timestamp::from_offset_date_time(from.as_offset_date_time() - length - time::Duration::HOUR);
    let start = to_jiff(series.starts_at);
    let mut at: Vec<Timestamp> = rule
        .occurrences(start, &zone, to_jiff(earliest), to_jiff(to))
        .into_iter()
        .map(from_jiff)
        .collect();
    let changes: BTreeMap<Timestamp, &Change> = changes.iter().map(|c| (c.occurrence, c)).collect();
    let told: BTreeSet<Timestamp> = at.iter().copied().collect();
    for moved in changes
        .values()
        .filter(|c| c.starts_at.is_some() && !told.contains(&c.occurrence))
    {
        let named = to_jiff(moved.occurrence);
        let next = named.checked_add(jiff::Span::new().seconds(1)).unwrap_or(named);
        if rule.occurrences(start, &zone, named, next).first() == Some(&named) {
            at.push(moved.occurrence);
        }
    }
    let mut items = Vec::with_capacity(at.len());
    for occurrence in at {
        let change = changes.get(&occurrence);
        if change.is_some_and(|c| c.cancelled) {
            continue;
        }
        let starts_at = change.and_then(|c| c.starts_at).unwrap_or(occurrence);
        let ends_at = change
            .and_then(|c| c.ends_at)
            .unwrap_or_else(|| end_of(series, &zone, starts_at));
        let named = (series.kind == ItemKind::Entry).then_some(occurrence);
        let mut item = series.item(starts_at, ends_at, named);
        if let Some(title) = change.and_then(|c| c.title.clone()) {
            item.title = title;
        }
        items.push(item);
    }
    items.retain(touches);
    items
}
