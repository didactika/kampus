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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What somebody finds when they come into a forum: its rules, their groups and what they may do, all that decides whether
//! they read or write something in it. Every way in asks here.

use std::collections::HashSet;

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened, Window};
use kampus_common::{Clock, Error, Result, SystemClock, Timestamp};
use kampus_courses::GroupMode;
use kampus_courses::permissions::GROUPS_ACCESS_ALL;
use kampus_module::ServiceContext;
use uuid::Uuid;

use super::follow::Level;
use super::person;
use super::rules::{self, Rules};
use crate::module::NAME;
use crate::permissions::{ANSWER, ANSWER_PRIVATELY, CLOSE, LEAD, MANAGE, PIN, START};
use crate::settings::campus::{DEFAULT_EDIT_MINUTES, EDIT_MINUTES};
use crate::{Closed, Forums, Kind, Rights, Told};

/// A discussion, by what decides who reads it and who writes in it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Placed {
    /// Whether it is the one of the forum.
    pub(super) main: bool,
    /// Whether it is of a group, also when the group is gone.
    pub(super) of_group: bool,
    /// The group.
    pub(super) group: Option<Uuid>,
    /// When it was closed.
    pub(super) closed_at: Option<Timestamp>,
    /// When something was last written in it.
    pub(super) last_at: Timestamp,
}

/// Somebody in a forum.
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is one thing they may do or not"
)]
pub(super) struct Here {
    /// How they act.
    pub(super) actor: Actor,
    /// The course module, with what applies to them.
    pub(super) opened: Opened,
    /// What the forum asks for.
    pub(super) rules: Rules,
    /// Who they are, when they act as themselves.
    pub(super) me: Option<PrincipalId>,
    /// What they may do whatever the discussion.
    pub(super) rights: Rights,
    /// Whether they read every answer, also those that wait for theirs.
    reads_all: bool,
    /// Whether they read the answers to one person alone.
    pub(super) reads_private: bool,
    /// Whether nothing is written any more in the course.
    frozen: bool,
    /// Whether they may start discussions where everybody may.
    start: bool,
    /// Whether they may answer.
    answer: bool,
    /// How the groups work.
    mode: GroupMode,
    /// Whether they see beyond their groups.
    beyond: bool,
    /// Their groups.
    pub(super) groups: HashSet<Uuid>,
    /// How much of the forum they are told of.
    pub(super) level: Level,
    /// The moment they came.
    pub(super) now: Timestamp,
}

impl Here {
    /// The course module.
    pub(super) const fn module(&self) -> ModuleId {
        self.opened.module.id
    }

    /// Their identifier, or none that is of nobody.
    pub(super) fn my_id(&self) -> Option<Uuid> {
        self.me.map(|me| me.as_uuid())
    }

    /// Whether they read the discussions of every group.
    pub(super) fn every_group(&self) -> bool {
        self.beyond || self.mode != GroupMode::Separate
    }

    /// Whether the groups count at all.
    pub(super) fn grouped(&self) -> bool {
        self.mode != GroupMode::None
    }

    /// Whether they write to every group and to everybody at once.
    pub(super) const fn beyond(&self) -> bool {
        self.beyond
    }

    /// Whether the groups let them write in a discussion they read: in one of a group, its members; in one of everybody,
    /// anybody but where groups are separate, since the others would read them.
    fn in_group(&self, placed: &Placed) -> bool {
        match self.mode {
            _ if self.beyond => true,
            GroupMode::Separate | GroupMode::Visible if placed.of_group => {
                placed.group.is_some_and(|group| self.groups.contains(&group))
            }
            GroupMode::Separate => false,
            GroupMode::None | GroupMode::Visible => true,
        }
    }

    /// Whether the answers of others wait for theirs in the discussions of the forum: while they may come, as what nobody
    /// writes in any more is read by all.
    pub(super) fn answers_first(&self) -> bool {
        self.rules.kind == Kind::Questions && !self.reads_all && !self.frozen && self.open().is_ok()
    }

    /// Refuses whoever may not write now, whatever the discussion.
    fn open(&self) -> Result<()> {
        let open = matches!(self.opened.values.window(self.now), Window::Open | Window::Late);
        if open || self.rights.close {
            return Ok(());
        }
        Err(Error::conflict("activity_forum.closed"))
    }

    /// Whether a discussion is closed, and why.
    pub(super) fn closed(&self, placed: &Placed) -> Option<Closed> {
        self.rules
            .closed((placed.main, placed.closed_at), placed.last_at, self.now)
    }

    /// Refuses whoever may not start discussions.
    pub(super) fn may_start(&self) -> Result<()> {
        if self.rules.kind == Kind::Single {
            return Err(Error::conflict("activity_forum.one_discussion"));
        }
        let allowed = if self.rules.led() {
            self.rights.lead
        } else {
            self.start || self.rights.lead
        };
        if self.me.is_none() || !allowed {
            return Err(Error::permission_denied("activity_forum.not_yours_to_start"));
        }
        if self.grouped() && !self.beyond && self.groups.is_empty() {
            return Err(Error::permission_denied("activity_forum.no_group"));
        }
        self.open()
    }

    /// Refuses whoever may not write in a discussion they read.
    pub(super) fn may_answer(&self, placed: &Placed) -> Result<()> {
        if self.me.is_none() || !self.answer {
            return Err(Error::permission_denied("activity_forum.not_yours_to_answer"));
        }
        if !self.rules.answered() && !self.rights.manage {
            return Err(Error::conflict("activity_forum.not_answered"));
        }
        if !self.in_group(placed) {
            return Err(Error::permission_denied("activity_forum.other_group"));
        }
        self.open()?;
        if self.closed(placed).is_some() && !self.rights.close {
            return Err(Error::conflict("activity_forum.discussion_closed"));
        }
        Ok(())
    }
}

impl Forums {
    /// What somebody finds in a forum.
    ///
    /// # Errors
    ///
    /// Those of opening its course module.
    pub(super) async fn here(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Here> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let scope = opened.module.scope;
        let mut held = HashSet::new();
        for permission in [
            START,
            ANSWER,
            LEAD,
            ANSWER_PRIVATELY,
            MANAGE,
            PIN,
            CLOSE,
            GROUPS_ACCESS_ALL,
        ] {
            let allowed = self
                .access
                .allowed_among_while_frozen(actor, permission, &[scope])
                .await?;
            if allowed.contains(&scope) {
                held.insert(permission);
            }
        }
        let mode = self
            .courses
            .group_modes(&[scope])
            .await?
            .get(&scope)
            .copied()
            .unwrap_or(GroupMode::None);
        let me = person(actor);
        let groups = match me {
            Some(me) if mode != GroupMode::None => self
                .courses
                .groups_of(opened.course, me)
                .await?
                .into_iter()
                .map(|group| group.as_uuid())
                .collect(),
            _ => HashSet::new(),
        };
        let edit_minutes = self.settings.resolve(EDIT_MINUTES, scope).await?.value;
        let has = |permission: &str| held.contains(permission);
        // Nothing is written in what is frozen, as an archived course is, and it is read as before.
        let frozen = self.access.path_of(scope).await?.iter().any(|above| above.frozen);
        let may = |permission: &str| !frozen && has(permission);
        let rules = rules::of(
            &opened.module.settings,
            edit_minutes.as_i64().unwrap_or(DEFAULT_EDIT_MINUTES),
        );
        let chosen = match me {
            Some(me) => self.chosen(id, me.as_uuid()).await?,
            None => None,
        };
        let least = if rules.always { Told::Started } else { Told::Mine };
        Ok(Here {
            level: Level {
                told: chosen.unwrap_or(rules.told).max(least),
                chosen: chosen.is_some(),
            },
            rules,
            actor: *actor,
            opened,
            me,
            rights: Rights {
                lead: may(LEAD),
                answer_privately: may(ANSWER_PRIVATELY),
                manage: may(MANAGE),
                pin: may(PIN),
                close: may(CLOSE),
            },
            reads_all: has(LEAD) || has(MANAGE),
            reads_private: has(ANSWER_PRIVATELY),
            frozen,
            start: may(START),
            answer: may(ANSWER),
            mode,
            beyond: has(GROUPS_ACCESS_ALL),
            groups,
            now: SystemClock.now(),
        })
    }
}
