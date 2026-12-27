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

//! Exceptions: a change of the dates, the time limit or the attempts of a course module for one person or
//! one group, through one model for every type that supports them. What applies to a person is resolved in
//! one place: their own exception wins, setting by setting; otherwise, among the groups they belong to, the
//! most generous value of each setting; otherwise the value of the course module.

use std::collections::{BTreeSet, HashMap};

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, ErrorKind, FieldError, Result, Timestamp};
use kampus_courses::GroupId;
use kampus_courses::permissions::GROUPS_ACCESS_ALL;
use kampus_module::feature;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::principal;
use crate::permissions::EXCEPTION_MANAGE;
use crate::{Activities, Module, ModuleId, sql};

kampus_common::define_id! {
    /// Identifies an exception.
    pub struct ExceptionId;
}

/// Whom an exception is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// One person.
    Person(PrincipalId),
    /// Every member of a group.
    Group(GroupId),
}

/// The settings an exception may change; each left out keeps the value below it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Values {
    /// When it opens.
    #[serde(default)]
    pub opens_at: Option<Timestamp>,
    /// When it closes.
    #[serde(default)]
    pub closes_at: Option<Timestamp>,
    /// When it is due.
    #[serde(default)]
    pub due_at: Option<Timestamp>,
    /// The last moment a late one is accepted.
    #[serde(default)]
    pub cutoff_at: Option<Timestamp>,
    /// The time a person has once started, in seconds.
    #[serde(default)]
    pub time_limit_seconds: Option<i32>,
    /// How many attempts a person has.
    #[serde(default)]
    pub attempts: Option<i32>,
}

impl Values {
    /// Whether it changes nothing.
    const fn is_empty(&self) -> bool {
        self.opens_at.is_none()
            && self.closes_at.is_none()
            && self.due_at.is_none()
            && self.cutoff_at.is_none()
            && self.time_limit_seconds.is_none()
            && self.attempts.is_none()
    }

    /// What this takes from `other` where it sets nothing.
    const fn or(self, other: Self) -> Self {
        Self {
            opens_at: pick(self.opens_at, other.opens_at),
            closes_at: pick(self.closes_at, other.closes_at),
            due_at: pick(self.due_at, other.due_at),
            cutoff_at: pick(self.cutoff_at, other.cutoff_at),
            time_limit_seconds: pick(self.time_limit_seconds, other.time_limit_seconds),
            attempts: pick(self.attempts, other.attempts),
        }
    }
}

/// The first of two optional values that is set.
const fn pick<T: Copy>(first: Option<T>, second: Option<T>) -> Option<T> {
    match first {
        Some(_) => first,
        None => second,
    }
}

/// An exception of a course module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Exception {
    /// The exception.
    pub id: ExceptionId,
    /// The course module.
    pub module: ModuleId,
    /// Whom it is for.
    pub target: Target,
    /// What it changes.
    #[serde(flatten)]
    pub values: Values,
    /// Why it was granted.
    pub reason: Option<String>,
    /// The version, for `If-Match`.
    pub version: i32,
}

/// The columns of an exception.
pub(super) const COLUMNS: &str =
    "id, course_module_id, account_id, group_id, opens_at, closes_at, due_at, cutoff_at,
    time_limit_seconds, attempts, reason, version";

/// An instant read from a nullable column.
fn instant(row: &PgRow, column: &str) -> Option<Timestamp> {
    row.get::<Option<time::OffsetDateTime>, _>(column)
        .map(Timestamp::from_offset_date_time)
}

/// The values an exception row holds.
fn values_of(row: &PgRow) -> Values {
    Values {
        opens_at: instant(row, "opens_at"),
        closes_at: instant(row, "closes_at"),
        due_at: instant(row, "due_at"),
        cutoff_at: instant(row, "cutoff_at"),
        time_limit_seconds: row.get("time_limit_seconds"),
        attempts: row.get("attempts"),
    }
}

/// An exception from its row.
pub(super) fn exception(row: &PgRow) -> Exception {
    let target = match row.get::<Option<uuid::Uuid>, _>("account_id") {
        Some(account) => Target::Person(PrincipalId::from_uuid(account)),
        None => Target::Group(GroupId::from_uuid(row.get("group_id"))),
    };
    Exception {
        id: ExceptionId::from_uuid(row.get("id")),
        module: ModuleId::from_uuid(row.get("course_module_id")),
        target,
        values: values_of(row),
        reason: row.get("reason"),
        version: row.get("version"),
    }
}

/// The most generous of several values: the earliest to open, the latest to close, the largest to allow.
fn generous(groups: &[Values]) -> Values {
    let earliest = |f: fn(&Values) -> Option<Timestamp>| groups.iter().filter_map(f).min();
    let latest = |f: fn(&Values) -> Option<Timestamp>| groups.iter().filter_map(f).max();
    Values {
        opens_at: earliest(|v| v.opens_at),
        closes_at: latest(|v| v.closes_at),
        due_at: latest(|v| v.due_at),
        cutoff_at: latest(|v| v.cutoff_at),
        time_limit_seconds: groups.iter().filter_map(|v| v.time_limit_seconds).max(),
        attempts: groups.iter().filter_map(|v| v.attempts).max(),
    }
}

/// The value of a setting of a course module as a timestamp, when it holds one.
fn setting_time(module: &Module, key: &str) -> Option<Timestamp> {
    module
        .settings
        .get(key)
        .and_then(Value::as_str)
        .and_then(|t| Timestamp::parse_rfc3339(t).ok())
}

/// The value of a setting of a course module as a whole number, when it holds one.
fn setting_number(module: &Module, key: &str) -> Option<i32> {
    module
        .settings
        .get(key)
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
}

/// The dates, time limit and attempts a course module sets of its own.
pub(super) fn own_values(module: &Module) -> Values {
    Values {
        opens_at: setting_time(module, "opens_at"),
        closes_at: setting_time(module, "closes_at"),
        due_at: setting_time(module, "due_at"),
        cutoff_at: setting_time(module, "cutoff_at"),
        time_limit_seconds: setting_number(module, "time_limit_seconds"),
        attempts: setting_number(module, "attempts"),
    }
}

/// What a course module limits: its dates, and its time limit and attempts when they are not zero, which
/// means without a limit.
fn limits(module: &Module) -> Values {
    let own = own_values(module);
    Values {
        time_limit_seconds: own.time_limit_seconds.filter(|&t| t > 0),
        attempts: own.attempts.filter(|&a| a > 0),
        ..own
    }
}

/// The settings an exception changes that the course module does not limit: an exception moves what a
/// course module limits for someone, and never adds a date, a limit or a count the others do not have. The last moment is
/// the one it may add where the type keeps one, since that is how an activity ends for somebody before it does for the rest.
fn not_on_module(values: &Values, own: &Values, ends: bool) -> Vec<FieldError> {
    [
        ("opens_at", values.opens_at.is_some(), own.opens_at.is_some()),
        ("closes_at", values.closes_at.is_some(), own.closes_at.is_some()),
        ("due_at", values.due_at.is_some(), own.due_at.is_some()),
        (
            "cutoff_at",
            values.cutoff_at.is_some(),
            ends || own.cutoff_at.is_some(),
        ),
        (
            "time_limit_seconds",
            values.time_limit_seconds.is_some(),
            own.time_limit_seconds.is_some(),
        ),
        ("attempts", values.attempts.is_some(), own.attempts.is_some()),
    ]
    .into_iter()
    .filter(|&(_, wanted, set)| wanted && !set)
    .map(|(name, _, _)| FieldError::new(name, "not_on_module"))
    .collect()
}

/// What is wrong with the values of an exception of a course module, by what the course module limits.
fn problems_of(values: &Values, own: &Values, ends: bool) -> Vec<FieldError> {
    let mut problems = not_on_module(values, own, ends);
    if values.is_empty() {
        problems.push(FieldError::new("values", "required"));
    }
    if let (Some(opens), Some(closes)) = (values.opens_at, values.closes_at)
        && closes <= opens
    {
        problems.push(FieldError::new("closes_at", "after_opens_at"));
    }
    if values.time_limit_seconds.is_some_and(|t| t <= 0) {
        problems.push(FieldError::new("time_limit_seconds", "positive"));
    }
    if values.attempts.is_some_and(|a| a < 0) {
        problems.push(FieldError::new("attempts", "min"));
    }
    problems
}

/// Whom somebody may give exceptions to when groups work apart.
struct Reached {
    /// The people of their groups.
    people: BTreeSet<PrincipalId>,
    /// Their groups.
    groups: Vec<GroupId>,
}

impl Reached {
    /// Whether a person or a group is among them.
    fn holds(&self, target: Target) -> bool {
        match target {
            Target::Person(person) => self.people.contains(&person),
            Target::Group(group) => self.groups.contains(&group),
        }
    }
}

impl Activities {
    /// Whether a course module takes exceptions: its type supports them and it sets a date, a time limit
    /// or a number of attempts for them to change, or its type keeps a last moment, which may be set for
    /// somebody. A course module without any, such as one that is not graded and has no dates, needs none.
    #[must_use]
    pub fn takes_exceptions(&self, module: &Module) -> bool {
        self.type_declaration(&module.type_code)
            .is_some_and(|t| t.has(feature::EXCEPTIONS))
            && (self.ends(module) || !limits(module).is_empty())
    }

    /// Whether the type of a course module keeps a last moment to take part.
    fn ends(&self, module: &Module) -> bool {
        self.type_declaration(&module.type_code)
            .is_some_and(|t| t.settings.iter().any(|setting| setting.key == "cutoff_at"))
    }

    /// Fails unless a course module takes exceptions.
    fn require_exceptions(&self, module: &Module) -> Result<()> {
        let supports = self
            .type_declaration(&module.type_code)
            .is_some_and(|t| t.has(feature::EXCEPTIONS));
        if !supports {
            return Err(Error::validation(
                "activities.exceptions_unsupported",
                vec![FieldError::new("type", "feature")],
            )
            .with_param("type", module.type_code.clone()));
        }
        if limits(module).is_empty() && !self.ends(module) {
            return Err(Error::validation(
                "activities.exceptions_not_needed",
                vec![FieldError::new("module", "nothing_to_change")],
            ));
        }
        Ok(())
    }

    /// Grants an exception to a person or a group on a course module, replacing the one they had; needs
    /// `activities.exception.manage` in it.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation` (`activities.exceptions_unsupported`) for a type
    /// without them, (`activities.exceptions_not_needed`) for a course module that sets no date, time limit
    /// or attempts, (`activities.exception_invalid`) for one that changes nothing, changes what the course
    /// module does not set, has dates out of order or numbers not positive, and for a group of another course.
    pub async fn set_exception(
        &self,
        actor: &Actor,
        module: ModuleId,
        target: Target,
        values: Values,
        reason: Option<&str>,
    ) -> Result<Exception> {
        self.replace_exception(actor, (module, target), (values, reason), None)
            .await
    }

    /// As [`Activities::set_exception`], for whoever read the one there is: from its version, 0 when there is none.
    ///
    /// # Errors
    ///
    /// Those of [`Activities::set_exception`], and `precondition_failed` (`activities.exception_changed`) when it is
    /// another one by now.
    pub async fn change_exception(
        &self,
        actor: &Actor,
        (module, target): (ModuleId, Target),
        (values, reason): (Values, Option<&str>),
        version: i32,
    ) -> Result<Exception> {
        self.replace_exception(actor, (module, target), (values, reason), Some(version))
            .await
    }

    /// Writes an exception in the place of the one there is, which has to be of a version when one is given.
    async fn replace_exception(
        &self,
        actor: &Actor,
        (module, target): (ModuleId, Target),
        (values, reason): (Values, Option<&str>),
        expected: Option<i32>,
    ) -> Result<Exception> {
        let stored = self.stored(module).await?;
        self.access.require(actor, EXCEPTION_MANAGE, stored.scope).await?;
        self.require_reaching(actor, &stored, target).await?;
        self.require_exceptions(&stored)?;
        let mut problems = problems_of(&values, &limits(&stored), self.ends(&stored));
        if let Target::Group(group) = target {
            let course = self.courses.section(stored.section).await?.course;
            if !self
                .courses
                .groups(actor, course)
                .await?
                .iter()
                .any(|g| g.id == group)
            {
                problems.push(FieldError::new("group", "course"));
            }
        }
        if !problems.is_empty() {
            return Err(Error::validation("activities.exception_invalid", problems));
        }
        let (person, group) = match target {
            Target::Person(p) => (Some(p.as_uuid()), None),
            Target::Group(g) => (None, Some(g.as_uuid())),
        };
        let mut tx = self.db.begin().await?;
        // Of two people who set the same exception at once, the second waits here and replaces the first.
        self.stored_in(&mut tx, module, true).await?;
        let key = if person.is_some() {
            "account_id"
        } else {
            "group_id"
        };
        let before: Option<i32> = sqlx::query_scalar(sql(format!(
            "delete from {} where course_module_id = $1 and {key} = $2 returning version",
            self.table("exception")
        )))
        .bind(module.as_uuid())
        .bind(person.or(group))
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let before = before.unwrap_or_default();
        if expected.is_some_and(|expected| expected != before) {
            return Err(Error::new(
                ErrorKind::PreconditionFailed,
                "activities.exception_changed",
            ));
        }
        let row = sqlx::query(sql(format!(
            "insert into {} (id, course_module_id, account_id, group_id, opens_at, closes_at, due_at, cutoff_at,
             time_limit_seconds, attempts, reason, created_by, version)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
             returning {COLUMNS}",
            self.table("exception")
        )))
        .bind(ExceptionId::generate().as_uuid())
        .bind(module.as_uuid())
        .bind(person)
        .bind(group)
        .bind(values.opens_at.map(|t| t.as_offset_date_time()))
        .bind(values.closes_at.map(|t| t.as_offset_date_time()))
        .bind(values.due_at.map(|t| t.as_offset_date_time()))
        .bind(values.cutoff_at.map(|t| t.as_offset_date_time()))
        .bind(values.time_limit_seconds)
        .bind(values.attempts)
        .bind(reason.map(str::trim).filter(|r| !r.is_empty()))
        .bind(principal(actor))
        .bind(before + 1)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)
        .map_err(|error| {
            if error.code() == "db.foreign_key_violation" {
                Error::validation(
                    "activities.exception_invalid",
                    vec![FieldError::new("account", "exists")],
                )
            } else {
                error
            }
        })?;
        let written = exception(&row);
        self.publish_exception_in(&mut tx, &stored, written.target, actor)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(written)
    }

    /// The exceptions of a course module; needs `activities.exception.manage` in it.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`.
    pub async fn exceptions(&self, actor: &Actor, module: ModuleId) -> Result<Vec<Exception>> {
        let stored = self.stored(module).await?;
        self.access
            .require_while_frozen(actor, EXCEPTION_MANAGE, stored.scope)
            .await?;
        let reached = self.reached(actor, &stored).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let mut found = self.exceptions_in(&mut conn, module).await?;
        found.retain(|one| reached.as_ref().is_none_or(|reached| reached.holds(one.target)));
        Ok(found)
    }

    /// Whom an actor may give exceptions to in a course module: anybody, or in separate groups, without
    /// `courses.groups.access_all`, their own groups and the people in them.
    async fn reached(&self, actor: &Actor, module: &Module) -> Result<Option<Reached>> {
        let course = self.courses.section(module.section).await?.course;
        let Some(people) = self.kept_to(actor, course, module.scope).await? else {
            return Ok(None);
        };
        let groups = match principal(actor) {
            Some(me) => self.courses.groups_of(course, PrincipalId::from_uuid(me)).await?,
            None => Vec::new(),
        };
        Ok(Some(Reached { people, groups }))
    }

    /// Fails unless an actor may give an exception of a course module to somebody.
    async fn require_reaching(&self, actor: &Actor, module: &Module, target: Target) -> Result<()> {
        if self
            .reached(actor, module)
            .await?
            .is_none_or(|reached| reached.holds(target))
        {
            return Ok(());
        }
        Err(Error::permission_denied("access.denied").with_param("permission", GROUPS_ACCESS_ALL))
    }

    /// The exceptions of a course module for its groups, whoever asks.
    pub(super) async fn group_exceptions_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
    ) -> Result<Vec<Exception>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where course_module_id = $1 and group_id is not null order by created_at, id",
            self.table("exception")
        )))
        .bind(module.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(exception).collect())
    }

    /// The exceptions of a course module, whoever asks.
    pub(super) async fn exceptions_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
    ) -> Result<Vec<Exception>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where course_module_id = $1 order by created_at, id",
            self.table("exception")
        )))
        .bind(module.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(exception).collect())
    }

    /// The exceptions of some people on a course module, whoever asks: the module that shows them checks what it tells.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn exceptions_of_people(
        &self,
        module: ModuleId,
        accounts: &[PrincipalId],
    ) -> Result<HashMap<PrincipalId, Exception>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where course_module_id = $1 and account_id = any($2)",
            self.table("exception")
        )))
        .bind(module.as_uuid())
        .bind(accounts.iter().map(PrincipalId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(exception)
            .filter_map(|found| match found.target {
                Target::Person(account) => Some((account, found)),
                Target::Group(_) => None,
            })
            .collect())
    }

    /// Removes an exception; needs `activities.exception.manage` in its course module.
    ///
    /// # Errors
    ///
    /// `not_found` (`activities.exception_not_found`), `permission_denied`.
    pub async fn remove_exception(&self, actor: &Actor, id: ExceptionId) -> Result<()> {
        let row = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where id = $1",
            self.table("exception")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let found = row
            .as_ref()
            .map(exception)
            .ok_or_else(|| Error::not_found("activities.exception_not_found"))?;
        let stored = self.stored(found.module).await?;
        self.access.require(actor, EXCEPTION_MANAGE, stored.scope).await?;
        self.require_reaching(actor, &stored, found.target).await?;
        let mut tx = self.db.begin().await?;
        let row = sqlx::query(sql(format!(
            "delete from {} where id = $1 returning {COLUMNS}",
            self.table("exception")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("activities.exception_not_found"))?;
        self.publish_exception_in(&mut tx, &stored, exception(&row).target, actor)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Publishes that the exception of a person or a group changed, in the transaction of the change.
    async fn publish_exception_in(
        &self,
        conn: &mut PgConnection,
        module: &Module,
        target: Target,
        actor: &Actor,
    ) -> Result<()> {
        let whom = match target {
            Target::Person(account) => serde_json::json!({ "account": account, "group": null }),
            Target::Group(group) => serde_json::json!({ "account": null, "group": group }),
        };
        self.publish_with_in(
            conn,
            crate::events::EXCEPTION_CHANGED,
            (module, whom),
            principal(actor),
        )
        .await
    }

    /// The exception of a person or a group on a course module, whoever asks; none without one.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn exception_of(&self, module: ModuleId, target: Target) -> Result<Option<Exception>> {
        let (person, group) = match target {
            Target::Person(person) => (Some(person.as_uuid()), None),
            Target::Group(group) => (None, Some(group.as_uuid())),
        };
        let row = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where course_module_id = $1 and (account_id = $2 or group_id = $3)",
            self.table("exception")
        )))
        .bind(module.as_uuid())
        .bind(person)
        .bind(group)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.as_ref().map(exception))
    }

    /// What applies to a person on a course module: their own exception, setting by setting; otherwise the
    /// most generous of their groups'; otherwise the course module's own value (the settings `opens_at`,
    /// `closes_at`, `due_at`, `cutoff_at`, `time_limit_seconds` and `attempts`, when its type keeps them).
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course module.
    pub async fn effective_values(&self, module: ModuleId, account: PrincipalId) -> Result<Values> {
        let stored = self.stored(module).await?;
        Ok(self
            .effective_values_among(std::slice::from_ref(&stored), account)
            .await?
            .remove(&module)
            .unwrap_or_default())
    }

    /// What applies to a person on each of some course modules, as [`Activities::effective_values`] answers for one,
    /// in two queries.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn effective_values_among(
        &self,
        modules: &[Module],
        account: PrincipalId,
    ) -> Result<HashMap<ModuleId, Values>> {
        let groups: Vec<uuid::Uuid> = self
            .courses
            .memberships_of(account)
            .await?
            .into_iter()
            .map(|(group, _)| group.as_uuid())
            .collect();
        let ids: Vec<uuid::Uuid> = modules.iter().map(|m| m.id.as_uuid()).collect();
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where course_module_id = any($1) and (account_id = $2 or group_id = any($3))",
            self.table("exception")
        )))
        .bind(&ids)
        .bind(account.as_uuid())
        .bind(&groups)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut own: HashMap<ModuleId, Values> = HashMap::new();
        let mut of_groups: HashMap<ModuleId, Vec<Values>> = HashMap::new();
        for found in rows.iter().map(exception) {
            match found.target {
                Target::Person(_) => {
                    own.insert(found.module, found.values);
                }
                Target::Group(_) => of_groups.entry(found.module).or_default().push(found.values),
            }
        }
        Ok(modules
            .iter()
            .map(|module| {
                let mine = own.get(&module.id).copied().unwrap_or_default();
                let theirs = generous(of_groups.get(&module.id).map_or(&[], Vec::as_slice));
                (module.id, mine.or(theirs).or(own_values(module)))
            })
            .collect())
    }

    /// What applies to each of some people on a course module, as [`Activities::effective_values`] answers for one, in
    /// two queries however many they are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn effective_values_of_people(
        &self,
        module: &Module,
        accounts: &[PrincipalId],
    ) -> Result<HashMap<PrincipalId, Values>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where course_module_id = $1 and (account_id = any($2) or group_id is not null)",
            self.table("exception")
        )))
        .bind(module.id.as_uuid())
        .bind(accounts.iter().map(PrincipalId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut own: HashMap<PrincipalId, Values> = HashMap::new();
        let mut of_groups: HashMap<GroupId, Values> = HashMap::new();
        for found in rows.iter().map(exception) {
            match found.target {
                Target::Person(account) => drop(own.insert(account, found.values)),
                Target::Group(group) => drop(of_groups.insert(group, found.values)),
            }
        }
        let groups: Vec<GroupId> = of_groups.keys().copied().collect();
        let mut theirs: HashMap<PrincipalId, Vec<Values>> = HashMap::new();
        for (group, account) in self.courses.memberships_among(&groups, accounts).await? {
            theirs.entry(account).or_default().extend(of_groups.get(&group));
        }
        Ok(accounts
            .iter()
            .map(|account| {
                let mine = own.get(account).copied().unwrap_or_default();
                let theirs = generous(theirs.get(account).map_or(&[], Vec::as_slice));
                (*account, mine.or(theirs).or(own_values(module)))
            })
            .collect())
    }
}

impl Activities {
    /// The scope of the course module an exception belongs to, for the permission to manage it.
    ///
    /// # Errors
    ///
    /// `not_found` (`activities.exception_not_found`) for an unknown exception.
    pub async fn exception_scope(&self, id: ExceptionId) -> Result<kampus_access::ScopeId> {
        let module: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select course_module_id from {} where id = $1",
            self.table("exception")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let module = module.ok_or_else(|| Error::not_found("activities.exception_not_found"))?;
        self.scope_of(ModuleId::from_uuid(module)).await
    }

    /// What applies to a person on a course module, for that person (who sees the course module) or for
    /// someone with `activities.exception.manage` in it.
    ///
    /// # Errors
    ///
    /// `not_found` for a course module the actor does not see, `permission_denied` when asking about
    /// someone else without the permission, or of no group of theirs when groups work apart.
    pub async fn effective_values_for(
        &self,
        actor: &Actor,
        module: ModuleId,
        account: PrincipalId,
    ) -> Result<Values> {
        let stored = self.module(actor, module).await?;
        if principal(actor) != Some(account.as_uuid()) {
            self.access
                .require_while_frozen(actor, EXCEPTION_MANAGE, stored.scope)
                .await?;
            self.require_reaching(actor, &stored, Target::Person(account))
                .await?;
        }
        self.effective_values(module, account).await
    }
}

impl Activities {
    /// The dates, time limit and attempts a course module has of its own, without any exception, for the
    /// modules that show or project them, such as the calendar.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course module.
    pub async fn module_values(&self, module: ModuleId) -> Result<Values> {
        let stored = self.stored(module).await?;
        Ok(own_values(&stored))
    }
}
