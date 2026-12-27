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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a course requires: typed criteria, combined with `all` or `any`, each checked against the course when it is
//! defined, and the approvals people give for those that ask for one.

use std::collections::{BTreeMap, BTreeSet};

use kampus_access::{Actor, PrincipalId, RoleId};
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_courses::{Course, CourseId, Entrance};
use kampus_records::RecordId;
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::{PgConnection, Row};

use super::principal;
use crate::permissions::MANAGE;
use crate::{CourseCriteria, Criterion, Progress, events, sql};

/// The most criteria a course may have.
const MAX_CRITERIA: usize = 50;

/// A wrong criterion.
fn wrong(field: &str, rule: &str) -> Error {
    Error::validation("progress.criterion_invalid", vec![FieldError::new(field, rule)])
}

/// The kind of a criterion as stored.
const fn kind(criterion: &Criterion) -> &'static str {
    match criterion {
        Criterion::Activity { .. } => "activity",
        Criterion::Grade { .. } => "grade",
        Criterion::Date { .. } => "date",
        Criterion::Duration { .. } => "duration",
        Criterion::RoleApproval { .. } => "role_approval",
        Criterion::Course { .. } => "course",
    }
}

impl Progress {
    /// The course and its scope, for someone who takes part in it or runs it: a guest has no progress.
    pub(crate) async fn seen_course(&self, actor: &Actor, course: CourseId) -> Result<Course> {
        let found = self.courses.course(course).await?;
        if self.courses.entrance(actor, found.scope).await? != Some(Entrance::Member) {
            return Err(Error::not_found("courses.course_not_found"));
        }
        Ok(found)
    }

    /// Checks a criterion against the course it is for.
    async fn check_criterion(&self, course: &Course, criterion: &Criterion) -> Result<()> {
        match criterion {
            Criterion::Activity { module, required } => {
                if !crate::db::steps::ACTIVITY_REQUIRED.contains(&required.as_str()) {
                    return Err(wrong("required", "one_of"));
                }
                let of = self
                    .activities
                    .course_of_module(*module)
                    .await
                    .map_err(|_| wrong("module", "exists"))?;
                if of != course.id {
                    return Err(wrong("module", "same_course"));
                }
            }
            Criterion::Grade { record, min_percent } => {
                if *min_percent < Decimal::ZERO || *min_percent > Decimal::ONE_HUNDRED {
                    return Err(wrong("min_percent", "range"));
                }
                let of = self
                    .records
                    .course_of_record(*record)
                    .await
                    .map_err(|_| wrong("record", "exists"))?;
                if of != course.id {
                    return Err(wrong("record", "same_course"));
                }
            }
            Criterion::Date { .. } | Criterion::RoleApproval { .. } => {}
            Criterion::Duration { enrolled_days } => {
                if !(1..=3650).contains(enrolled_days) {
                    return Err(wrong("enrolled_days", "range"));
                }
            }
            Criterion::Course { course: other } => {
                if *other == course.id {
                    return Err(wrong("course", "itself"));
                }
                self.courses
                    .course(*other)
                    .await
                    .map_err(|_| wrong("course", "exists"))?;
            }
        }
        Ok(())
    }

    /// The courses a course requires, through its course criteria and its prerequisites.
    pub(crate) async fn required_courses_in(
        &self,
        conn: &mut PgConnection,
    ) -> Result<BTreeMap<uuid::Uuid, BTreeSet<uuid::Uuid>>> {
        let rows = sqlx::query(sql(format!(
            "select c.course_id, k.required_course_id from {} c join {} k on k.criterion_id = c.id",
            self.table("criterion"),
            self.table("criterion_course")
        )))
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut graph: BTreeMap<uuid::Uuid, BTreeSet<uuid::Uuid>> = BTreeMap::new();
        for row in &rows {
            graph
                .entry(row.get("course_id"))
                .or_default()
                .insert(row.get("required_course_id"));
        }
        Ok(graph)
    }

    /// Whether `target` is required, directly or through others, by `from`.
    pub(crate) fn requires(
        graph: &BTreeMap<uuid::Uuid, BTreeSet<uuid::Uuid>>,
        from: uuid::Uuid,
        target: uuid::Uuid,
    ) -> bool {
        let mut seen = BTreeSet::new();
        let mut pending = vec![from];
        while let Some(id) = pending.pop() {
            if id == target {
                return true;
            }
            if seen.insert(id) {
                pending.extend(graph.get(&id).into_iter().flatten().copied());
            }
        }
        false
    }

    /// Replaces what a course requires; needs `progress.manage` in the course. A criterion that stays the same
    /// keeps its approvals; everyone followed is evaluated again.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation` (`progress.criterion_invalid`) for a criterion that does
    /// not fit the course, (`progress.criteria_cycle`) for a course that would require itself.
    pub async fn define_criteria(
        &self,
        actor: &Actor,
        course: CourseId,
        criteria: CourseCriteria,
    ) -> Result<CourseCriteria> {
        let found = self.seen_course(actor, course).await?;
        self.access.require(actor, MANAGE, found.scope).await?;
        if !crate::db::steps::AGGREGATIONS.contains(&criteria.aggregation.as_str()) {
            return Err(wrong("aggregation", "one_of"));
        }
        if criteria.criteria.len() > MAX_CRITERIA {
            return Err(wrong("criteria", "max"));
        }
        for criterion in &criteria.criteria {
            self.check_criterion(&found, criterion).await?;
        }
        let people = self.tracked(&found).await?;
        let mut tx = self.db.begin().await?;
        let mut graph = self.requirement_graph_in(&mut tx, Some(course), None).await?;
        for criterion in &criteria.criteria {
            if let Criterion::Course { course: other } = criterion {
                if Self::requires(&graph, other.as_uuid(), course.as_uuid()) {
                    return Err(Error::validation(
                        "progress.criteria_cycle",
                        vec![FieldError::new("course", "cycle")],
                    ));
                }
                graph.entry(course.as_uuid()).or_default().insert(other.as_uuid());
            }
        }
        sqlx::query(sql(format!(
            "insert into {} (course_id, aggregation, \"final\") values ($1, $2, $3)
             on conflict (course_id) do update set aggregation = excluded.aggregation, \"final\" = excluded.\"final\",
                 updated_at = now()",
            self.table("course_setting")
        )))
        .bind(course.as_uuid())
        .bind(&criteria.aggregation)
        .bind(criteria.is_final)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let existing = self.criteria_in(&mut tx, course).await?;
        let mut kept = BTreeSet::new();
        for (position, criterion) in criteria.criteria.iter().enumerate() {
            let position = i32::try_from(position).unwrap_or(i32::MAX);
            let reused = existing
                .iter()
                .find(|(id, c)| c == criterion && !kept.contains(id))
                .map(|(id, _)| *id);
            let id = match reused {
                Some(id) => {
                    sqlx::query(sql(format!(
                        "update {} set position = $2 where id = $1",
                        self.table("criterion")
                    )))
                    .bind(id)
                    .bind(position)
                    .execute(&mut *tx)
                    .await
                    .map_err(kampus_db::classify)?;
                    id
                }
                None => {
                    self.insert_criterion_in(&mut tx, course, position, criterion)
                        .await?
                }
            };
            kept.insert(id);
        }
        let gone: Vec<uuid::Uuid> = existing
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| !kept.contains(id))
            .collect();
        sqlx::query(sql(format!(
            "delete from {} where id = any($1)",
            self.table("criterion")
        )))
        .bind(&gone)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.publish_course_in(&mut tx, events::CRITERIA_CHANGED, &found, None, principal(actor))
            .await?;
        self.queue_course_in(&mut tx, course, &people).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.course_criteria(actor, course).await
    }

    /// Writes a new criterion and its leaf.
    async fn insert_criterion_in(
        &self,
        conn: &mut PgConnection,
        course: CourseId,
        position: i32,
        criterion: &Criterion,
    ) -> Result<uuid::Uuid> {
        let id = uuid::Uuid::now_v7();
        sqlx::query(sql(format!(
            "insert into {} (id, course_id, kind, position) values ($1, $2, $3, $4)",
            self.table("criterion")
        )))
        .bind(id)
        .bind(course.as_uuid())
        .bind(kind(criterion))
        .bind(position)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let (table, columns, values): (&str, &str, Vec<serde_json::Value>) = match criterion {
            Criterion::Activity { module, required } => (
                "criterion_activity",
                "course_module_id, required",
                vec![json!(module), json!(required)],
            ),
            Criterion::Grade { record, min_percent } => (
                "criterion_grade",
                "record_id, min_percent",
                vec![json!(record), json!(min_percent)],
            ),
            Criterion::Date { on_or_after } => ("criterion_date", "on_or_after", vec![json!(on_or_after)]),
            Criterion::Duration { enrolled_days } => {
                ("criterion_duration", "enrolled_days", vec![json!(enrolled_days)])
            }
            Criterion::RoleApproval { role } => ("criterion_role_approval", "role_id", vec![json!(role)]),
            Criterion::Course { course } => ("criterion_course", "required_course_id", vec![json!(course)]),
        };
        let casts: Vec<String> = values
            .iter()
            .enumerate()
            .map(|(i, _)| format!("(($1::jsonb) ->> {i})::{}", cast(table, i)))
            .collect();
        sqlx::query(sql(format!(
            "insert into {} (criterion_id, {columns}) select $2, {}",
            self.table(table),
            casts.join(", ")
        )))
        .bind(serde_json::Value::Array(values))
        .bind(id)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)
        .map_err(|e| {
            if e.code() == "db.foreign_key_violation" {
                wrong("target", "exists")
            } else {
                e
            }
        })?;
        Ok(id)
    }

    /// The criteria of a course with their ids, in order.
    pub(crate) async fn criteria_in(
        &self,
        conn: &mut PgConnection,
        course: CourseId,
    ) -> Result<Vec<(uuid::Uuid, Criterion)>> {
        let rows = sqlx::query(sql(format!(
            "select c.id, c.kind, a.course_module_id, a.required, g.record_id, g.min_percent, d.on_or_after,
                 u.enrolled_days, r.role_id, k.required_course_id
             from {c} c
             left join {a} a on a.criterion_id = c.id left join {g} g on g.criterion_id = c.id
             left join {d} d on d.criterion_id = c.id left join {u} u on u.criterion_id = c.id
             left join {r} r on r.criterion_id = c.id left join {k} k on k.criterion_id = c.id
             where c.course_id = $1 order by c.position, c.id",
            c = self.table("criterion"),
            a = self.table("criterion_activity"),
            g = self.table("criterion_grade"),
            d = self.table("criterion_date"),
            u = self.table("criterion_duration"),
            r = self.table("criterion_role_approval"),
            k = self.table("criterion_course")
        )))
        .bind(course.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let id: uuid::Uuid = row.get("id");
                let found = match row.get::<String, _>("kind").as_str() {
                    "activity" => Criterion::Activity {
                        module: kampus_activities::ModuleId::from_uuid(
                            row.get::<Option<uuid::Uuid>, _>("course_module_id")?,
                        ),
                        required: row.get::<Option<String>, _>("required")?,
                    },
                    "grade" => Criterion::Grade {
                        record: RecordId::from_uuid(row.get::<Option<uuid::Uuid>, _>("record_id")?),
                        min_percent: row.get::<Option<Decimal>, _>("min_percent")?.normalize(),
                    },
                    "date" => Criterion::Date {
                        on_or_after: Timestamp::from_offset_date_time(
                            row.get::<Option<time::OffsetDateTime>, _>("on_or_after")?,
                        ),
                    },
                    "duration" => Criterion::Duration {
                        enrolled_days: row.get::<Option<i32>, _>("enrolled_days")?,
                    },
                    "role_approval" => Criterion::RoleApproval {
                        role: RoleId::from_uuid(row.get::<Option<uuid::Uuid>, _>("role_id")?),
                    },
                    "course" => Criterion::Course {
                        course: CourseId::from_uuid(row.get::<Option<uuid::Uuid>, _>("required_course_id")?),
                    },
                    _ => return None,
                };
                Some((id, found))
            })
            .collect())
    }

    /// How the criteria of a course combine and whether completion is final.
    pub(super) async fn setting(&self, course: CourseId) -> Result<(String, bool)> {
        let row = sqlx::query(sql(format!(
            "select aggregation, \"final\" from {} where course_id = $1",
            self.table("course_setting")
        )))
        .bind(course.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map_or_else(
            || ("all".to_owned(), false),
            |r| (r.get("aggregation"), r.get("final")),
        ))
    }

    /// What a course requires, for whoever sees it.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not see.
    pub async fn course_criteria(&self, actor: &Actor, course: CourseId) -> Result<CourseCriteria> {
        self.seen_course(actor, course).await?;
        let (aggregation, is_final) = self.setting(course).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let criteria = self.criteria_in(&mut conn, course).await?;
        Ok(CourseCriteria {
            aggregation,
            is_final,
            criteria: criteria.into_iter().map(|(_, c)| c).collect(),
        })
    }

    /// Publishes an event about a course, and a person when there is one.
    pub(super) async fn publish_course_in(
        &self,
        conn: &mut PgConnection,
        code: &str,
        course: &Course,
        account: Option<PrincipalId>,
        actor: Option<PrincipalId>,
    ) -> Result<()> {
        let mut payload = json!({ "course": course.id });
        if let Some(account) = account {
            payload["account"] = json!(account);
        }
        let mut event = kampus_events::Publish::new(code, Some(course.id.as_uuid()), payload);
        event.scope = Some(course.scope.as_uuid());
        event.actor = actor.map(|a| a.as_uuid());
        event.summary = Some(format!("{code} {}", course.id));
        kampus_events::Events::new(self.db.clone())
            .publish_in(conn, event)
            .await
            .map(drop)
    }

    /// Approves a person for a criterion of their course: whoever approves must hold the role the criterion
    /// names in the course and, in separate groups, share a group with the person. Approving twice changes nothing.
    ///
    /// # Errors
    ///
    /// `not_found` (`progress.criterion_not_found`) for an unknown criterion or one of another kind,
    /// `permission_denied` (`progress.role_required`) for someone without the role.
    pub async fn approve(&self, actor: &Actor, criterion: uuid::Uuid, account: PrincipalId) -> Result<()> {
        let by = principal(actor).ok_or_else(|| Error::permission_denied("access.denied"))?;
        let row = sqlx::query(sql(format!(
            "select c.course_id, r.role_id from {} c join {} r on r.criterion_id = c.id where c.id = $1",
            self.table("criterion"),
            self.table("criterion_role_approval")
        )))
        .bind(criterion)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("progress.criterion_not_found"))?;
        let course = self
            .seen_course(actor, CourseId::from_uuid(row.get("course_id")))
            .await?;
        let role = RoleId::from_uuid(row.get("role_id"));
        if !self.access.holds_role(by, role, course.scope).await? {
            return Err(
                Error::permission_denied("progress.role_required").with_param("role", role.to_string())
            );
        }
        self.activities
            .require_kept_to(actor, (course.id, course.scope), &[account])
            .await?;
        let mut tx = self.db.begin().await?;
        let inserted = sqlx::query(sql(format!(
            "insert into {} (criterion_id, account_id, approved_by) values ($1, $2, $3) on conflict do nothing",
            self.table("approval")
        )))
        .bind(criterion)
        .bind(account.as_uuid())
        .bind(by.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if inserted > 0 {
            let mut event = kampus_events::Publish::new(
                events::APPROVED,
                Some(criterion),
                json!({ "course": course.id, "criterion": criterion, "account": account }),
            );
            event.scope = Some(course.scope.as_uuid());
            event.actor = Some(by.as_uuid());
            event.summary = Some(format!("{} {criterion}", events::APPROVED));
            kampus_events::Events::new(self.db.clone())
                .publish_in(&mut tx, event)
                .await?;
            self.queue_course_in(&mut tx, course.id, &[account]).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)
    }
}

/// The type a leaf column is cast to from the parameters.
fn cast(table: &str, index: usize) -> &'static str {
    match (table, index) {
        ("criterion_activity", 1) => "text",
        ("criterion_grade", 1) => "numeric",
        ("criterion_date", _) => "timestamptz",
        ("criterion_duration", _) => "integer",
        _ => "uuid",
    }
}
