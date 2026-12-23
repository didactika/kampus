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

//! The kinds of access condition activities provides itself: a window of dates, and belonging to a group, to
//! one of the groups of a set, or to any group of the course.

use std::collections::HashMap;

use kampus_access::PrincipalId;
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_courses::{CourseId, GroupId, GroupSetId, SectionId};
use kampus_module::{
    ConditionCheck, ConditionFuture, ConditionKindDeclaration, ConditionRead, ConditionWrite, nothing_depends,
};
use serde_json::{Value, json};
use sqlx::Row;

use crate::{Activities, sql};

/// The kind of a window of dates.
pub const DATE: &str = "activities.date";

/// The kind of belonging to a group.
pub const GROUP: &str = "activities.group";

/// The kinds of this module.
pub const KINDS: &[ConditionKindDeclaration] = &[
    ConditionKindDeclaration {
        code: DATE,
        summary: "From a moment, until a moment, or between both",
        store: store_date,
        params: date_params,
        met: date_met,
        depending_on: nothing_depends,
    },
    ConditionKindDeclaration {
        code: GROUP,
        summary: "Belonging to a group, to one of the groups of a set, or to any group of the course",
        store: store_group,
        params: group_params,
        met: group_met,
        depending_on: nothing_depends,
    },
    ConditionKindDeclaration {
        code: PROFILE,
        summary: "A field of the profile of the person is, is not, contains, starts or ends with a value, or is empty",
        store: store_profile,
        params: profile_params,
        met: profile_met,
        depending_on: nothing_depends,
    },
];

/// The kind of a field of the profile.
pub const PROFILE: &str = "activities.profile";

/// A wrong parameter.
fn wrong(field: &str, rule: &str) -> Error {
    Error::validation("activities.condition_invalid", vec![FieldError::new(field, rule)])
}

/// A moment among the parameters, when given.
fn moment(params: &Value, field: &str) -> Result<Option<Timestamp>> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Timestamp::parse_rfc3339(text)
            .map(Some)
            .map_err(|_| wrong(field, "format")),
        Some(_) => Err(wrong(field, "format")),
    }
}

/// An id among the parameters, when given.
fn id(params: &Value, field: &str) -> Result<Option<uuid::Uuid>> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => uuid::Uuid::parse_str(text)
            .map(Some)
            .map_err(|_| wrong(field, "format")),
        Some(_) => Err(wrong(field, "format")),
    }
}

/// Keeps a window of dates: at least one end, the end after the start.
fn store_date(write: ConditionWrite<'_>) -> ConditionFuture<'_, ()> {
    Box::pin(async move {
        let activities = write.services.service::<Activities>()?;
        let opens = moment(write.params, "opens_at")?;
        let closes = moment(write.params, "closes_at")?;
        if opens.is_none() && closes.is_none() {
            return Err(wrong("opens_at", "required"));
        }
        if let (Some(opens), Some(closes)) = (opens, closes)
            && closes <= opens
        {
            return Err(wrong("closes_at", "after"));
        }
        sqlx::query(sql(format!(
            "insert into {} (condition_id, opens_at, closes_at) values ($1, $2, $3)",
            activities.table("condition_date")
        )))
        .bind(write.condition)
        .bind(opens.map(|t| t.as_offset_date_time()))
        .bind(closes.map(|t| t.as_offset_date_time()))
        .execute(&mut *write.conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    })
}

/// The window of a leaf.
async fn window(
    activities: &Activities,
    condition: uuid::Uuid,
) -> Result<Option<(Option<Timestamp>, Option<Timestamp>)>> {
    let row = sqlx::query(sql(format!(
        "select opens_at, closes_at from {} where condition_id = $1",
        activities.table("condition_date")
    )))
    .bind(condition)
    .fetch_optional(activities.db.pool())
    .await
    .map_err(kampus_db::classify)?;
    Ok(row.map(|r| {
        let read = |c: &str| {
            r.get::<Option<time::OffsetDateTime>, _>(c)
                .map(Timestamp::from_offset_date_time)
        };
        (read("opens_at"), read("closes_at"))
    }))
}

/// The parameters of a window.
fn date_params(check: ConditionRead<'_>) -> ConditionFuture<'_, Option<Value>> {
    Box::pin(async move {
        let activities = check.services.service::<Activities>()?;
        Ok(window(&activities, check.condition)
            .await?
            .map(|(opens, closes)| json!({ "opens_at": opens, "closes_at": closes })))
    })
}

/// Whether now is inside each window: from its start included, until its end excluded.
fn date_met(check: ConditionCheck<'_>) -> ConditionFuture<'_, HashMap<uuid::Uuid, bool>> {
    Box::pin(async move {
        let activities = check.services.service::<Activities>()?;
        let rows = sqlx::query(sql(format!(
            "select condition_id, (opens_at is null or opens_at <= $2) and (closes_at is null or $2 < closes_at) as met
             from {} where condition_id = any($1)",
            activities.table("condition_date")
        )))
        .bind(check.conditions)
        .bind(time::OffsetDateTime::now_utc())
        .fetch_all(activities.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| (r.get("condition_id"), r.get("met")))
            .collect())
    })
}

/// Keeps a group condition: a group or a set of the course, or neither for any group.
fn store_group(write: ConditionWrite<'_>) -> ConditionFuture<'_, ()> {
    Box::pin(async move {
        let activities = write.services.service::<Activities>()?;
        let group = id(write.params, "group")?;
        let set = id(write.params, "group_set")?;
        if group.is_some() && set.is_some() {
            return Err(wrong("group_set", "exclusive"));
        }
        let course = CourseId::from_uuid(write.course);
        if let Some(group) = group {
            let found = activities
                .courses
                .group_in(&mut *write.conn, GroupId::from_uuid(group))
                .await
                .map_err(|_| wrong("group", "exists"))?;
            if found.course != course {
                return Err(wrong("group", "same_course"));
            }
        }
        if let Some(set) = set {
            let found = activities
                .courses
                .group_set_in(&mut *write.conn, GroupSetId::from_uuid(set))
                .await
                .map_err(|_| wrong("group_set", "exists"))?;
            if found.course != course {
                return Err(wrong("group_set", "same_course"));
            }
        }
        sqlx::query(sql(format!(
            "insert into {} (condition_id, group_id, group_set_id) values ($1, $2, $3)",
            activities.table("condition_group")
        )))
        .bind(write.condition)
        .bind(group)
        .bind(set)
        .execute(&mut *write.conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    })
}

/// The group and set of a leaf, when it exists.
async fn group_leaf(
    activities: &Activities,
    condition: uuid::Uuid,
) -> Result<Option<(Option<uuid::Uuid>, Option<uuid::Uuid>)>> {
    let row = sqlx::query(sql(format!(
        "select group_id, group_set_id from {} where condition_id = $1",
        activities.table("condition_group")
    )))
    .bind(condition)
    .fetch_optional(activities.db.pool())
    .await
    .map_err(kampus_db::classify)?;
    Ok(row.map(|r| (r.get("group_id"), r.get("group_set_id"))))
}

/// The parameters of a group condition.
fn group_params(check: ConditionRead<'_>) -> ConditionFuture<'_, Option<Value>> {
    Box::pin(async move {
        let activities = check.services.service::<Activities>()?;
        Ok(group_leaf(&activities, check.condition)
            .await?
            .map(|(group, set)| json!({ "group": group, "group_set": set })))
    })
}

/// Whether the person belongs to the group of each leaf, to a group of its set, or to any group of its course.
fn group_met(check: ConditionCheck<'_>) -> ConditionFuture<'_, HashMap<uuid::Uuid, bool>> {
    Box::pin(async move {
        let activities = check.services.service::<Activities>()?;
        let rows = sqlx::query(sql(format!(
            "select condition_id, group_id, group_set_id from {} where condition_id = any($1)",
            activities.table("condition_group")
        )))
        .bind(check.conditions)
        .fetch_all(activities.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mine = activities
            .courses
            .memberships_of(PrincipalId::from_uuid(check.account))
            .await?;
        let mut any_group = Vec::new();
        let mut sets = Vec::new();
        for row in &rows {
            match (
                row.get::<Option<uuid::Uuid>, _>("group_id"),
                row.get::<Option<uuid::Uuid>, _>("group_set_id"),
            ) {
                (None, Some(set)) => sets.push(GroupSetId::from_uuid(set)),
                (None, None) => any_group.push(row.get("condition_id")),
                (Some(_), _) => {}
            }
        }
        let in_sets = activities.courses.groups_of_sets(&sets).await?;
        let courses = activities.courses_of_conditions(&any_group).await?;
        Ok(rows
            .iter()
            .map(|row| {
                let leaf: uuid::Uuid = row.get("condition_id");
                let met = match (
                    row.get::<Option<uuid::Uuid>, _>("group_id"),
                    row.get::<Option<uuid::Uuid>, _>("group_set_id"),
                ) {
                    (Some(group), _) => mine.iter().any(|(g, _)| g.as_uuid() == group),
                    (None, Some(set)) => in_sets
                        .iter()
                        .any(|(s, group)| s.as_uuid() == set && mine.iter().any(|(g, _)| g == group)),
                    (None, None) => courses
                        .get(&leaf)
                        .is_some_and(|course| mine.iter().any(|(_, c)| c == course)),
                };
                (leaf, met)
            })
            .collect())
    })
}

/// The fields of the profile a condition may look at.
pub const PROFILE_FIELDS: &[&str] = &[
    "given_name",
    "family_name",
    "display_name",
    "language_code",
    "time_zone",
];

/// How a profile condition compares the field.
pub const PROFILE_OPERATORS: &[&str] = &[
    "is",
    "is_not",
    "contains",
    "starts_with",
    "ends_with",
    "empty",
    "not_empty",
];

/// Keeps a profile condition: a field, an operator and, but for `empty` and `not_empty`, a value.
fn store_profile(write: ConditionWrite<'_>) -> ConditionFuture<'_, ()> {
    Box::pin(async move {
        let activities = write.services.service::<Activities>()?;
        let text = |field: &str| write.params.get(field).and_then(Value::as_str);
        let field = text("field")
            .filter(|f| PROFILE_FIELDS.contains(f))
            .ok_or_else(|| wrong("field", "one_of"))?;
        let operator = text("operator")
            .filter(|o| PROFILE_OPERATORS.contains(o))
            .ok_or_else(|| wrong("operator", "one_of"))?;
        let value = text("value").map(str::trim).filter(|v| !v.is_empty());
        if value.is_none() && !matches!(operator, "empty" | "not_empty") {
            return Err(wrong("value", "required"));
        }
        sqlx::query(sql(format!(
            "insert into {} (condition_id, field, operator, value) values ($1, $2, $3, $4)",
            activities.table("condition_profile")
        )))
        .bind(write.condition)
        .bind(field)
        .bind(operator)
        .bind(value)
        .execute(&mut *write.conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    })
}

/// The field, operator and value of a profile condition.
async fn profile_leaf(
    activities: &Activities,
    condition: uuid::Uuid,
) -> Result<Option<(String, String, Option<String>)>> {
    let row = sqlx::query(sql(format!(
        "select field, operator, value from {} where condition_id = $1",
        activities.table("condition_profile")
    )))
    .bind(condition)
    .fetch_optional(activities.db.pool())
    .await
    .map_err(kampus_db::classify)?;
    Ok(row.map(|r| (r.get("field"), r.get("operator"), r.get("value"))))
}

/// The parameters of a profile condition.
fn profile_params(check: ConditionRead<'_>) -> ConditionFuture<'_, Option<Value>> {
    Box::pin(async move {
        let activities = check.services.service::<Activities>()?;
        Ok(profile_leaf(&activities, check.condition)
            .await?
            .map(|(field, operator, value)| json!({ "field": field, "operator": operator, "value": value })))
    })
}

/// How a field of a profile compares with what a condition asks, ignoring case.
fn compares(actual: Option<&str>, operator: &str, wanted: &str) -> bool {
    match (operator, actual) {
        ("empty", actual) => actual.is_none(),
        ("not_empty", actual) => actual.is_some(),
        (_, None) => operator == "is_not",
        ("is", Some(actual)) => actual == wanted,
        ("is_not", Some(actual)) => actual != wanted,
        ("contains", Some(actual)) => actual.contains(wanted),
        ("starts_with", Some(actual)) => actual.starts_with(wanted),
        ("ends_with", Some(actual)) => actual.ends_with(wanted),
        _ => false,
    }
}

/// Whether the field of the profile of the person each leaf names compares as it asks, ignoring case.
fn profile_met(check: ConditionCheck<'_>) -> ConditionFuture<'_, HashMap<uuid::Uuid, bool>> {
    Box::pin(async move {
        let activities = check.services.service::<Activities>()?;
        let rows = sqlx::query(sql(format!(
            "select condition_id, field, operator, value from {} where condition_id = any($1)",
            activities.table("condition_profile")
        )))
        .bind(check.conditions)
        .fetch_all(activities.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let users = check.services.service::<kampus_users::Users>()?;
        let profile = users
            .profile(
                &kampus_access::Actor::Principal(PrincipalId::from_uuid(check.account)),
                kampus_identity::AccountId::from_uuid(check.account),
            )
            .await
            .ok();
        Ok(rows
            .iter()
            .map(|row| {
                let met = profile.as_ref().is_some_and(|profile| {
                    let actual = match row.get::<String, _>("field").as_str() {
                        "given_name" => profile.given_name.as_deref(),
                        "family_name" => profile.family_name.as_deref(),
                        "display_name" => profile.display_name.as_deref(),
                        "language_code" => profile.language_code.as_deref(),
                        "time_zone" => profile.time_zone.as_deref(),
                        _ => None,
                    }
                    .map(|v| v.trim().to_lowercase())
                    .filter(|v| !v.is_empty());
                    let wanted = row
                        .get::<Option<String>, _>("value")
                        .unwrap_or_default()
                        .to_lowercase();
                    compares(actual.as_deref(), &row.get::<String, _>("operator"), &wanted)
                });
                (row.get("condition_id"), met)
            })
            .collect())
    })
}

impl Activities {
    /// The course each of some leaves belongs to, through the root of its tree; an unknown leaf is left out.
    async fn courses_of_conditions(&self, leaves: &[uuid::Uuid]) -> Result<HashMap<uuid::Uuid, CourseId>> {
        if leaves.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = sqlx::query(sql(format!(
            "with recursive up as (
                 select id as leaf, id, parent_id, course_module_id, section_id from {c} where id = any($1)
                 union all
                 select up.leaf, c.id, c.parent_id, c.course_module_id, c.section_id
                 from {c} c join up on c.id = up.parent_id
             ) select up.leaf, coalesce(m.section_id, up.section_id) as section_id
             from up left join {m} m on m.id = up.course_module_id where up.parent_id is null",
            c = self.table("condition"),
            m = self.table("course_module")
        )))
        .bind(leaves)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let sections: Vec<SectionId> = rows
            .iter()
            .map(|r| SectionId::from_uuid(r.get("section_id")))
            .collect();
        let courses = self.courses.courses_of_sections(&sections).await?;
        Ok(rows
            .iter()
            .filter_map(|r| {
                courses
                    .get(&SectionId::from_uuid(r.get("section_id")))
                    .map(|course| (r.get("leaf"), *course))
            })
            .collect())
    }
}
