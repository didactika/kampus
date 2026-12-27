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

//! The dates of one person, instead of those of the assignment: more time, or a last moment that already passed so they
//! hand nothing else in. They are kept as an exception of the course module, so whatever else reads the dates of an
//! activity finds them, and the exceptions of the course module show them.

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_activities::permissions::EXCEPTION_MANAGE;
use kampus_activities::{Exception, ModuleId, Target, Values};
use kampus_common::{Clock, Error, FieldError, Result, SystemClock, Timestamp};
use kampus_module::ServiceContext;
use serde::Deserialize;
use uuid::Uuid;

use super::changed;
use crate::module::NAME;
use crate::permissions::SUBMISSIONS_VIEW;
use crate::{Assignments, OwnDates, Reviewing};

/// The dates to give to one person. The ones left out are those of the assignment again.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewDates {
    /// When theirs is due.
    #[serde(default)]
    pub due_at: Option<Timestamp>,
    /// Their last moment to hand in.
    #[serde(default)]
    pub cutoff_at: Option<Timestamp>,
    /// Whether they hand in nothing else from now on, whatever the last moment says.
    #[serde(default)]
    pub closed: bool,
    /// Why, for whoever manages the exceptions.
    #[serde(default)]
    pub reason: Option<String>,
}

/// The dates an exception gives; none when it changes other things. Why it was given is only for whoever manages them.
pub(super) fn own_dates(exception: Exception, manages: bool) -> Option<OwnDates> {
    let Values {
        due_at, cutoff_at, ..
    } = exception.values;
    (due_at.is_some() || cutoff_at.is_some()).then(|| OwnDates {
        due_at,
        cutoff_at,
        closed: cutoff_at.is_some_and(|at| at <= SystemClock.now()),
        reason: exception.reason.filter(|_| manages),
    })
}

impl Assignments {
    /// Whether the actor may give somebody other dates in an assignment.
    pub(super) async fn moves_dates(&self, actor: &Actor, scope: ScopeId) -> Result<bool> {
        let allowed = self
            .access
            .allowed_among_while_frozen(actor, EXCEPTION_MANAGE, &[scope])
            .await?;
        Ok(!allowed.is_empty())
    }

    /// Gives a person other dates than the assignment, or those of the assignment again; what else their exception
    /// changes stays. `version` is that of the dates that were read, 0 when they had none. Needs
    /// `activity_assignment.submissions.view` and `activities.exception.manage`.
    ///
    /// # Errors
    ///
    /// Those of [`Assignments::work_of`] and of [`Activities::change_exception`](kampus_activities::Activities), and
    /// `validation` (`activity_assignment.dates_invalid`) for a last moment before the due date that has not passed.
    pub async fn set_dates(
        &self,
        actor: &Actor,
        (id, key): (ModuleId, Uuid),
        (dates, version): (NewDates, i32),
        services: &ServiceContext,
    ) -> Result<Reviewing> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let account = PrincipalId::from_uuid(key);
        self.require_looks_at(actor, SUBMISSIONS_VIEW, &opened, account)
            .await?;
        self.access
            .require(actor, EXCEPTION_MANAGE, opened.module.scope)
            .await?;
        let before = self
            .activities
            .exceptions_of_people(id, &[account])
            .await?
            .remove(&account);
        if before.as_ref().map_or(0, |before| before.version) != version {
            return Err(changed());
        }
        let now = SystemClock.now();
        let there = before.as_ref().map_or_default(|before| before.values);
        let ended = there.cutoff_at.filter(|at| *at <= now);
        let values = Values {
            due_at: dates.due_at,
            cutoff_at: if dates.closed {
                ended.or(Some(now))
            } else {
                dates.cutoff_at
            },
            ..there
        };
        let of_all = self.activities.module_values(id).await?;
        let (due, cutoff) = (
            values.due_at.or(of_all.due_at),
            values.cutoff_at.or(of_all.cutoff_at),
        );
        if cutoff.is_some_and(|cutoff| cutoff > now && due.is_some_and(|due| cutoff < due)) {
            return Err(Error::validation(
                "activity_assignment.dates_invalid",
                vec![FieldError::new("cutoff_at", "after")],
            ));
        }
        match before {
            Some(before) if values == Values::default() => {
                self.activities.remove_exception(actor, before.id).await?;
            }
            None if values == Values::default() => {}
            _ => {
                let reason = dates.reason.as_deref();
                self.activities
                    .change_exception(actor, (id, Target::Person(account)), (values, reason), version)
                    .await?;
            }
        }
        self.reviewed(actor, (&opened, account)).await
    }
}
