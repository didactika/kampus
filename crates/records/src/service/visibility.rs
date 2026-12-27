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
// @package   kampus-records
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The one rule of who sees which grade, which every reading goes through: their own when it is shown, everyone's with
//! `records.view_all`, or in separate groups those of their own groups, and what is hidden, or computed from something
//! hidden, only with `records.view_hidden`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Result, Timestamp};
use kampus_courses::{Course, CourseId};

use super::formula::{derived_order, reads};
use super::principal;
use super::recalc::Layout;
use crate::formula::Expr;
use crate::permissions::{VIEW_ALL, VIEW_HIDDEN, VIEW_OWN};
use crate::{Grade, Record, RecordId, Records};

/// What the viewer of a course may see.
#[derive(Debug, Clone)]
pub(super) struct Viewer {
    /// The person, when it is one.
    me: Option<uuid::Uuid>,
    /// Whether they see their own grades.
    own: bool,
    /// Whether they see everyone's.
    all: bool,
    /// The people they are kept to, when groups work apart.
    kept_to: Option<BTreeSet<PrincipalId>>,
    /// Whether they see what is hidden.
    hidden: bool,
}

/// Whether something hidden until a moment is hidden still.
fn hidden_at(until: Option<Timestamp>, now: Timestamp) -> bool {
    until.is_some_and(|until| until > now)
}

impl Viewer {
    /// Whether the viewer sees any grade of theirs.
    pub(super) const fn sees_own(&self) -> bool {
        self.own || self.all
    }

    /// Whether the viewer sees the grade of a person on a record.
    fn sees(&self, record: &Record, grade: &Grade, now: Timestamp) -> bool {
        if !self.hidden && (hidden_at(record.hidden_until, now) || hidden_at(grade.hidden_until, now)) {
            return false;
        }
        (self.all && self.reaches(grade.account))
            || (self.sees_own() && self.me == Some(grade.account.as_uuid()))
    }

    /// Whether a person is among those the viewer looks at in the course.
    pub(super) fn reaches(&self, account: PrincipalId) -> bool {
        self.kept_to.as_ref().is_none_or(|kept| kept.contains(&account))
    }
}

impl Records {
    /// What the actor may see in a course.
    pub(super) async fn viewer(&self, actor: &Actor, course: &Course) -> Result<Viewer> {
        Ok(Viewer {
            me: principal(actor),
            own: self.access.check(actor, VIEW_OWN, course.scope).await?.allowed,
            all: self.access.check(actor, VIEW_ALL, course.scope).await?.allowed,
            kept_to: self.activities.kept_to(actor, course.id, course.scope).await?,
            hidden: self.access.check(actor, VIEW_HIDDEN, course.scope).await?.allowed,
        })
    }

    /// The grades the viewer may see out of those of some people: what is hidden from them is left out, and so is a
    /// total or a formula computed from something hidden, so a hidden grade never leaks through another. The grades
    /// must be all those of each person in the course.
    pub(super) async fn visible_grades(
        &self,
        viewer: &Viewer,
        course: CourseId,
        all: Vec<Grade>,
    ) -> Result<Vec<Grade>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let layout = self.layout_in(&mut conn, course).await?;
        let formulas = if viewer.hidden {
            BTreeMap::new()
        } else {
            self.formulas_in(&mut conn, course).await?
        };
        drop(conn);
        Ok(visible(viewer, &layout, &formulas, all))
    }

    /// What the actor may see of their own in each of some courses, by the scope of each.
    pub(super) async fn viewers(
        &self,
        actor: &Actor,
        scopes: &[ScopeId],
    ) -> Result<HashMap<ScopeId, Viewer>> {
        let own = self.access.allowed_among(actor, VIEW_OWN, scopes).await?;
        let all = self.access.allowed_among(actor, VIEW_ALL, scopes).await?;
        let hidden = self.access.allowed_among(actor, VIEW_HIDDEN, scopes).await?;
        Ok(scopes
            .iter()
            .map(|scope| {
                let viewer = Viewer {
                    me: principal(actor),
                    own: own.contains(scope),
                    all: all.contains(scope),
                    kept_to: Some(BTreeSet::new()),
                    hidden: hidden.contains(scope),
                };
                (*scope, viewer)
            })
            .collect())
    }
}

/// The grades a viewer may see out of those of some people in a course, as [`Records::visible_grades`] tells, with its
/// layout and its formulas, which only who does not see what is hidden needs.
pub(super) fn visible(
    viewer: &Viewer,
    layout: &Layout,
    formulas: &BTreeMap<RecordId, Expr>,
    all: Vec<Grade>,
) -> Vec<Grade> {
    let now = Timestamp::from_offset_date_time(time::OffsetDateTime::now_utc());
    let revealing = if viewer.hidden {
        HashSet::new()
    } else {
        let mut read: HashMap<RecordId, BTreeSet<RecordId>> = HashMap::new();
        for id in derived_order(&layout.records, formulas) {
            let mut from = reads(&layout.records, formulas, id);
            for direct in from.clone() {
                from.extend(read.get(&direct).into_iter().flatten().copied());
            }
            read.insert(id, from);
        }
        revealing(layout, &read, &all, now)
    };
    let records: HashMap<RecordId, &Record> = layout.records.iter().map(|r| (r.id, r)).collect();
    all.into_iter()
        .filter(|g| {
            records.get(&g.record).is_some_and(|r| viewer.sees(r, g, now))
                && !revealing.contains(&(g.account, g.record))
        })
        .collect()
}

/// The derived grades each person may not see because they are computed, directly or through others, from a record or a
/// grade that is hidden. `read` is every record each derived one is computed from.
fn revealing(
    layout: &Layout,
    read: &HashMap<RecordId, BTreeSet<RecordId>>,
    grades: &[Grade],
    now: Timestamp,
) -> HashSet<(PrincipalId, RecordId)> {
    let hidden_records: HashSet<RecordId> = layout
        .records
        .iter()
        .filter(|r| hidden_at(r.hidden_until, now))
        .map(|r| r.id)
        .collect();
    let mut hidden_grades: HashMap<PrincipalId, Vec<RecordId>> = HashMap::new();
    for grade in grades.iter().filter(|g| hidden_at(g.hidden_until, now)) {
        hidden_grades.entry(grade.account).or_default().push(grade.record);
    }
    grades
        .iter()
        .filter(|grade| {
            read.get(&grade.record).is_some_and(|from| {
                from.iter().any(|r| hidden_records.contains(r))
                    || hidden_grades
                        .get(&grade.account)
                        .is_some_and(|theirs| theirs.iter().any(|r| from.contains(r)))
            })
        })
        .map(|grade| (grade.account, grade.record))
        .collect()
}
