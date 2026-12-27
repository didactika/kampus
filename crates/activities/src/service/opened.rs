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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What every type asks first of a course module: that the person may open it, what applies to them there, whether it is
//! open now, and whose work they may look at in it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::permissions::GROUPS_ACCESS_ALL;
use kampus_courses::{CourseId, GroupId, GroupMode};
use kampus_module::{Reviewed, ServiceContext, feature};
use sqlx::Row;

use super::exception::own_values;
use super::principal;
use crate::{Activities, Module, ModuleId, ModuleState, Values, sql};

/// A course module a person opened.
#[derive(Debug, Clone)]
pub struct Opened {
    /// The course module, with its settings.
    pub module: Module,
    /// Its course.
    pub course: CourseId,
    /// The dates, the time limit and the attempts that apply to them.
    pub values: Values,
}

/// Where a moment falls between the dates that apply to a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Window {
    /// Before it opens.
    Early,
    /// Open.
    Open,
    /// Past the due date, and still accepted.
    Late,
    /// Closed, or past the last moment a late one is accepted.
    Closed,
}

impl Values {
    /// Where a moment falls between these dates.
    #[must_use]
    pub fn window(&self, at: Timestamp) -> Window {
        let past = |date: Option<Timestamp>| date.is_some_and(|date| at >= date);
        if self.opens_at.is_some_and(|opens| at < opens) {
            Window::Early
        } else if past(self.closes_at) || past(self.cutoff_at) {
            Window::Closed
        } else if past(self.due_at) {
            Window::Late
        } else {
            Window::Open
        }
    }
}

impl Activities {
    /// Whether nobody may do anything any more in a course module: it closed, for the others and for whoever has an
    /// exception.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn closed_to_everybody(&self, module: &Module, at: Timestamp) -> Result<bool> {
        let own = own_values(module);
        if own.window(at) != Window::Closed {
            return Ok(false);
        }
        let row = sqlx::query(sql(format!(
            "select max(closes_at) as closes_at, max(cutoff_at) as cutoff_at from {} where course_module_id = $1",
            self.table("exception")
        )))
        .bind(module.id.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let last = |date: Option<Timestamp>, longest: &str| {
            let longest: Option<time::OffsetDateTime> = row.get(longest);
            date.map(|date| longest.map_or(date, |l| date.max(Timestamp::from_offset_date_time(l))))
        };
        let last = Values {
            closes_at: last(own.closes_at, "closes_at"),
            cutoff_at: last(own.cutoff_at, "cutoff_at"),
            ..own
        };
        Ok(last.window(at) == Window::Closed)
    }

    /// A course module of a type for whoever does something in it: they see it and meet its access conditions.
    ///
    /// # Errors
    ///
    /// `not_found` for one the actor does not see or of another type, which answer the same, and `permission_denied`
    /// (`activities.module_unavailable`) for one whose access conditions they do not meet.
    pub async fn opened(
        &self,
        actor: &Actor,
        id: ModuleId,
        type_code: &str,
        services: &ServiceContext,
    ) -> Result<Opened> {
        let module = self.available_module(actor, id, services).await?;
        if module.type_code != type_code {
            return Err(Error::not_found("activities.module_not_found"));
        }
        if !module.available {
            return Err(Error::permission_denied("activities.module_unavailable"));
        }
        let course = self.courses.section(module.section).await?.course;
        let values = match actor {
            Actor::Principal(person) => self
                .effective_values_among(std::slice::from_ref(&module), *person)
                .await?
                .remove(&id)
                .unwrap_or_default(),
            Actor::Visitor(_) | Actor::ViewAs(..) => own_values(&module),
        };
        Ok(Opened {
            module,
            course,
            values,
        })
    }

    /// A course module of a type with its own dates, whoever asks, for what no person does: a job or a reaction to an event.
    /// Whether somebody may open it is asked with [`Activities::opened`].
    ///
    /// # Errors
    ///
    /// `not_found` for one of another type or in the bin.
    pub async fn of_itself(&self, id: ModuleId, type_code: &str) -> Result<Opened> {
        let module = self.stored(id).await?;
        if module.type_code != type_code || module.state != ModuleState::Active {
            return Err(Error::not_found("activities.module_not_found"));
        }
        let course = self.courses.section(module.section).await?.course;
        Ok(Opened {
            values: own_values(&module),
            module,
            course,
        })
    }

    /// The course modules of a type that are due inside a window for everybody or for whoever has an exception, whoever
    /// asks, for a job that reminds of them.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn due_within(
        &self,
        type_code: &str,
        (from, to): (Timestamp, Timestamp),
    ) -> Result<Vec<ModuleId>> {
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select m.id from {} m left join {} s on s.course_module_id = m.id
             where m.type_code = $1 and m.state = 'active'
                 and (nullif(s.values ->> 'due_at', '')::timestamptz between $2 and $3
                     or exists (select 1 from {} e where e.course_module_id = m.id and e.due_at between $2 and $3))
             order by m.id",
            self.table("course_module"),
            self.table("module_setting"),
            self.table("exception")
        )))
        .bind(type_code)
        .bind(from.as_offset_date_time())
        .bind(to.as_offset_date_time())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(ids.into_iter().map(ModuleId::from_uuid).collect())
    }

    /// Whose work an actor looks at, with a permission, in each of some course modules of a course: everyone's, or in
    /// separate groups, without `courses.groups.access_all`, that of the members of their own groups. A course module
    /// where they do not hold the permission is left out. The number of queries does not grow with how many there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn reviewed_among(
        &self,
        actor: &Actor,
        permission: &str,
        course: CourseId,
        modules: &[&Module],
    ) -> Result<Vec<Reviewed>> {
        let scopes: Vec<ScopeId> = modules.iter().map(|m| m.scope).collect();
        let held = self
            .access
            .allowed_among_while_frozen(actor, permission, &scopes)
            .await?;
        let modules: Vec<&&Module> = modules.iter().filter(|m| held.contains(&m.scope)).collect();
        let grouped: Vec<ScopeId> = modules
            .iter()
            .filter(|m| {
                self.type_declaration(&m.type_code)
                    .is_some_and(|t| t.has(feature::GROUPS))
            })
            .map(|m| m.scope)
            .collect();
        let apart = self.apart_among(actor, &grouped).await?;
        let people: Vec<uuid::Uuid> = if apart.is_empty() {
            Vec::new()
        } else {
            self.group_companions(actor, course).await?
        };
        Ok(modules
            .into_iter()
            .map(|m| Reviewed {
                module: m.id.as_uuid(),
                people: apart.contains(&m.scope).then(|| people.clone()),
            })
            .collect())
    }

    /// Whose doings an actor looks at in a whole course with a permission: everyone's as none, or in separate groups,
    /// without `courses.groups.access_all`, those of the members of their own groups. With a group, only its members.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not enter, `permission_denied` without the permission or for a group whose
    /// members they may not look at.
    pub async fn looked_at(
        &self,
        actor: &Actor,
        permission: &str,
        course: CourseId,
        group: Option<GroupId>,
    ) -> Result<Option<Vec<uuid::Uuid>>> {
        let scope = self.courses.course(course).await?.scope;
        if !self.courses.enters(actor, scope).await? {
            return Err(Error::not_found("courses.course_not_found"));
        }
        self.access.require(actor, permission, scope).await?;
        let people = self
            .kept_to(actor, course, scope)
            .await?
            .map(|people| people.iter().map(PrincipalId::as_uuid).collect());
        self.only_group(actor, course, people, group).await
    }

    /// The people an actor is kept to in a course, or in a section or an activity of it given by its scope: none when
    /// they may look at everyone, and in separate groups, without `courses.groups.access_all`, the members of their own
    /// groups. It says nothing of what they may do with them, which is a permission to check apart.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn kept_to(
        &self,
        actor: &Actor,
        course: CourseId,
        scope: ScopeId,
    ) -> Result<Option<BTreeSet<PrincipalId>>> {
        if self.apart_among(actor, &[scope]).await?.is_empty() {
            return Ok(None);
        }
        let people = self.group_companions(actor, course).await?;
        Ok(Some(people.into_iter().map(PrincipalId::from_uuid).collect()))
    }

    /// Fails unless an actor may act on each of some people in a scope of a course, as [`Activities::kept_to`] tells.
    ///
    /// # Errors
    ///
    /// `permission_denied` when somebody is of no group of theirs.
    pub async fn require_kept_to(
        &self,
        actor: &Actor,
        (course, scope): (CourseId, ScopeId),
        people: &[PrincipalId],
    ) -> Result<()> {
        require_among(self.kept_to(actor, course, scope).await?.as_ref(), people)
    }

    /// Whose work an actor looks at in one course module, as [`Activities::reviewed_among`] answers for many: the
    /// people, or none for everyone's. With a group, only the members of that one, when they may look at it.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, or for a group whose work is not theirs to look at.
    pub async fn reviewed(
        &self,
        actor: &Actor,
        permission: &str,
        (course, module): (CourseId, &Module),
        group: Option<GroupId>,
    ) -> Result<Option<Vec<uuid::Uuid>>> {
        let denied =
            || Error::permission_denied("access.denied").with_param("permission", permission.to_owned());
        let found = self
            .reviewed_among(actor, permission, course, &[module])
            .await?
            .pop()
            .ok_or_else(denied)?;
        self.only_group(actor, course, found.people, group).await
    }

    /// The people an actor looks at, or with a group its members, when they may look at it.
    async fn only_group(
        &self,
        actor: &Actor,
        course: CourseId,
        people: Option<Vec<uuid::Uuid>>,
        group: Option<GroupId>,
    ) -> Result<Option<Vec<uuid::Uuid>>> {
        let Some(group) = group else {
            return Ok(people);
        };
        let of_course = self.courses.group(group).await?.course == course;
        let mine = match principal(actor) {
            _ if !of_course => false,
            _ if people.is_none() => true,
            Some(account) => self
                .courses
                .groups_of(course, PrincipalId::from_uuid(account))
                .await?
                .contains(&group),
            None => false,
        };
        if !mine {
            return Err(Error::permission_denied("activities.group_not_yours"));
        }
        let members = self.courses.group_members_of(group).await?;
        Ok(Some(members.iter().map(PrincipalId::as_uuid).collect()))
    }

    /// The scopes, among those given, where groups work apart and the actor does not see beyond their own.
    async fn apart_among(&self, actor: &Actor, scopes: &[ScopeId]) -> Result<HashSet<ScopeId>> {
        let modes: BTreeMap<ScopeId, GroupMode> = self.courses.group_modes(scopes).await?;
        let separate: Vec<ScopeId> = modes
            .into_iter()
            .filter(|(_, mode)| *mode == GroupMode::Separate)
            .map(|(scope, _)| scope)
            .collect();
        let beyond = self
            .access
            .allowed_among_while_frozen(actor, GROUPS_ACCESS_ALL, &separate)
            .await?;
        Ok(separate.into_iter().filter(|s| !beyond.contains(s)).collect())
    }

    /// The members of the groups of a course an actor belongs to.
    async fn group_companions(&self, actor: &Actor, course: CourseId) -> Result<Vec<uuid::Uuid>> {
        let Some(account) = principal(actor) else {
            return Ok(Vec::new());
        };
        let mine = self
            .courses
            .groups_of(course, PrincipalId::from_uuid(account))
            .await?;
        let people = self.courses.members_of_groups(&mine).await?;
        Ok(people.iter().map(PrincipalId::as_uuid).collect())
    }
}

/// Fails unless all of some people are among those an actor is kept to, or the actor is kept to nobody.
///
/// # Errors
///
/// `permission_denied` when somebody is not.
pub fn require_among(kept_to: Option<&BTreeSet<PrincipalId>>, people: &[PrincipalId]) -> Result<()> {
    if kept_to.is_none_or(|kept| people.iter().all(|person| kept.contains(person))) {
        return Ok(());
    }
    Err(Error::permission_denied("access.denied").with_param("permission", GROUPS_ACCESS_ALL))
}

/// Course modules by their type.
pub(super) fn by_type(modules: &[Module]) -> HashMap<&str, Vec<&Module>> {
    let mut found: HashMap<&str, Vec<&Module>> = HashMap::new();
    for module in modules {
        found.entry(module.type_code.as_str()).or_default().push(module);
    }
    found
}
