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

//! Derived grades: the totals of categories and of the course follow the grades of their children. A change
//! queues the people it touches, a job recomputes them in the order the tree gives, and reading never
//! recalculates. What is locked stays as it is, and counts so in the totals above it. The range of the total of a natural category follows its children when they change.

use std::collections::{BTreeMap, HashMap};

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_courses::{Course, CourseId};
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::{PgConnection, Row};

use super::formula::derived_order;
use super::grade::counted;
use super::{CATEGORY_COLUMNS, RECORD_COLUMNS, category, record};
use crate::aggregation::{Child, Rule, aggregate, natural_range};
use crate::{Category, CategoryId, GradeType, Method, Record, RecordId, Records, events, sql};

/// How many queued people one run takes.
const BATCH: i64 = 200;

/// What a run of recalculation did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Recalculated {
    /// The people recalculated.
    pub people: u64,
    /// The totals that changed.
    pub totals_changed: u64,
}

/// The categories and records of a course.
#[derive(Default)]
pub(crate) struct Layout {
    /// The categories.
    pub(crate) categories: Vec<Category>,
    /// The records.
    pub(crate) records: Vec<Record>,
}

/// What a person has on a record, for the aggregation.
#[derive(Debug, Clone, Copy, Default)]
struct Held {
    /// What was graded, or computed.
    raw: Option<Decimal>,
    /// What counts of the grade.
    value: Option<Decimal>,
    /// Whether it is left out of the totals.
    excluded: bool,
    /// Whether a teacher overrode it.
    overridden: bool,
    /// Whether it is locked.
    locked: bool,
}

impl Held {
    /// What it becomes when the recalculation computes a value, with whether that changes what is stored.
    fn computed(self, value: Option<Decimal>) -> (Self, bool) {
        let counts = if self.overridden { self.value } else { value };
        let changed = self.raw != value || self.value != counts;
        let next = Self {
            raw: value,
            value: counts,
            ..self
        };
        (next, changed)
    }
}

/// Grades to write: a record, a person and a value, one list per column.
#[derive(Default)]
struct Writes {
    /// The records.
    records: Vec<uuid::Uuid>,
    /// The people.
    accounts: Vec<uuid::Uuid>,
    /// The values; none where nothing is left to compute from.
    values: Vec<Option<Decimal>>,
}

impl Writes {
    /// Adds a grade.
    fn push(&mut self, record: RecordId, account: PrincipalId, value: Option<Decimal>) {
        self.records.push(record.as_uuid());
        self.accounts.push(account.as_uuid());
        self.values.push(value);
    }
}

/// How deep each category is: the root is zero.
fn depths(categories: &[Category]) -> HashMap<CategoryId, usize> {
    let parents: HashMap<CategoryId, Option<CategoryId>> =
        categories.iter().map(|c| (c.id, c.parent)).collect();
    categories
        .iter()
        .map(|c| {
            let mut depth = 0;
            let mut at = c.parent;
            while let Some(parent) = at {
                depth += 1;
                at = parents.get(&parent).copied().flatten();
            }
            (c.id, depth)
        })
        .collect()
}

/// The categories from the deepest to the root, so that a total is computed after those it contains.
fn bottom_up(categories: &[Category]) -> Vec<&Category> {
    let depth = depths(categories);
    let mut ordered: Vec<&Category> = categories.iter().collect();
    ordered.sort_by_key(|c| std::cmp::Reverse(depth.get(&c.id).copied().unwrap_or(0)));
    ordered
}

/// The records that take part in the total of a category: its children that grade with numbers.
fn children_of(records: &[Record], category: CategoryId) -> impl Iterator<Item = &Record> {
    records
        .iter()
        .filter(move |r| r.category == Some(category) && r.grade_type == GradeType::Value)
}

impl Records {
    /// The categories and records of a course, whoever asks.
    pub(crate) async fn layout_in(&self, conn: &mut PgConnection, course: CourseId) -> Result<Layout> {
        Ok(self
            .layouts_in(conn, &[course])
            .await?
            .remove(&course)
            .unwrap_or_default())
    }

    /// The categories and records of each of some courses, in two queries; a course without any is left out.
    pub(crate) async fn layouts_in(
        &self,
        conn: &mut PgConnection,
        courses: &[CourseId],
    ) -> Result<HashMap<CourseId, Layout>> {
        let courses: Vec<uuid::Uuid> = courses.iter().map(CourseId::as_uuid).collect();
        let categories = sqlx::query(sql(format!(
            "select {CATEGORY_COLUMNS} from {} where course_id = any($1)",
            self.table("category")
        )))
        .bind(&courses)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let records = sqlx::query(sql(format!(
            "select {RECORD_COLUMNS} from {} where course_id = any($1)",
            self.table("record")
        )))
        .bind(&courses)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut layouts: HashMap<CourseId, Layout> = HashMap::new();
        for found in categories.iter().map(category) {
            layouts.entry(found.course).or_default().categories.push(found);
        }
        for found in records.iter().map(record) {
            layouts.entry(found.course).or_default().records.push(found);
        }
        Ok(layouts)
    }

    /// Gives the total of each natural category the range its children add up to, from the deepest up.
    pub(crate) async fn refresh_ranges_in(&self, conn: &mut PgConnection, course: CourseId) -> Result<()> {
        let mut layout = self.layout_in(&mut *conn, course).await?;
        for category in bottom_up(&layout.categories) {
            if category.method != Method::Natural {
                continue;
            }
            let children: Vec<Child> = children_of(&layout.records, category.id)
                .map(|r| Child {
                    grade: None,
                    min: r.min,
                    max: r.max,
                    weight: r.weight,
                    extra_credit: r.extra_credit,
                })
                .collect();
            let (low, mut high) = natural_range(&children);
            if high <= low {
                high = Decimal::ONE_HUNDRED;
            }
            let Some(total) = layout
                .records
                .iter_mut()
                .find(|r| r.total_of == Some(category.id))
            else {
                continue;
            };
            if total.min == low && total.max == high {
                continue;
            }
            sqlx::query(sql(format!(
                "update {} set \"min\" = $2, \"max\" = $3, version = version + 1 where id = $1",
                self.table("record")
            )))
            .bind(total.id.as_uuid())
            .bind(low)
            .bind(high)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            total.min = low;
            total.max = high;
        }
        Ok(())
    }

    /// Queues the people for recalculation, and a job to do it when something new was queued. Someone queued already is
    /// queued again from now, so a change that arrives while they are being recalculated is not lost.
    pub(crate) async fn queue_in(
        &self,
        conn: &mut PgConnection,
        course: CourseId,
        accounts: &[PrincipalId],
    ) -> Result<()> {
        if accounts.is_empty() {
            return Ok(());
        }
        let people: Vec<uuid::Uuid> = accounts.iter().map(PrincipalId::as_uuid).collect();
        self.queue_from_in(
            conn,
            course,
            "select distinct unnest($2::uuid[]) as account_id",
            &people,
        )
        .await
    }

    /// Queues everyone with a grade in the course, after a change to its structure, and brings the ranges of
    /// the natural totals up to date.
    pub(crate) async fn queue_course_in(&self, conn: &mut PgConnection, course: CourseId) -> Result<()> {
        self.refresh_ranges_in(conn, course).await?;
        let everyone = format!(
            "select distinct g.account_id from {} g join {} r on r.id = g.record_id
             where r.course_id = $1 and cardinality($2::uuid[]) = 0",
            self.table("grade"),
            self.table("record")
        );
        self.queue_from_in(conn, course, &everyone, &[]).await
    }

    /// Queues the people a query gives, always in the same order, so two changes that queue the same people never wait
    /// on each other.
    async fn queue_from_in(
        &self,
        conn: &mut PgConnection,
        course: CourseId,
        people: &str,
        accounts: &[uuid::Uuid],
    ) -> Result<()> {
        let fresh: i64 = sqlx::query_scalar(sql(format!(
            "with queued as (
                 insert into {} (course_id, account_id, queued_at)
                 select $1, p.account_id, clock_timestamp() from ({people}) p order by p.account_id
                 on conflict (course_id, account_id) do update set queued_at = excluded.queued_at
                 returning (xmax = 0) as fresh
             ) select count(*) filter (where fresh) from queued",
            self.table("recalculation")
        )))
        .bind(course.as_uuid())
        .bind(accounts)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.wake_in(conn, fresh).await
    }

    /// Asks the task runner to recalculate when something was queued.
    async fn wake_in(&self, conn: &mut PgConnection, queued: i64) -> Result<()> {
        if queued > 0 {
            kampus_tasks::Tasks::new(self.db.clone())
                .enqueue_in(conn, "records.recalculate", &json!({}), None)
                .await?;
        }
        Ok(())
    }

    /// Recalculates the totals of the people queued, at most a batch per run and a transaction per course, and says what
    /// changed. They leave the queue in the transaction that writes their totals, and only as they were queued when the
    /// run read them, so a run that fails leaves them for the next one and someone queued again meanwhile stays.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; the queue keeps what was not done.
    pub async fn recalculate(&self) -> Result<Recalculated> {
        let rows = sqlx::query(sql(format!(
            "select course_id, account_id, queued_at from {} order by queued_at limit $1",
            self.table("recalculation")
        )))
        .bind(BATCH)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut waiting: BTreeMap<CourseId, BTreeMap<PrincipalId, time::OffsetDateTime>> = BTreeMap::new();
        for row in &rows {
            waiting
                .entry(CourseId::from_uuid(row.get("course_id")))
                .or_default()
                .insert(
                    PrincipalId::from_uuid(row.get("account_id")),
                    row.get("queued_at"),
                );
        }
        let mut done = Recalculated::default();
        for (course, people) in waiting {
            let mut tx = self.db.begin().await?;
            let accounts: Vec<PrincipalId> = people.keys().copied().collect();
            if let Ok(course) = self.courses.course_in(&mut tx, course).await {
                done.totals_changed += self.recalculate_course_in(&mut tx, &course, &accounts).await?;
            }
            sqlx::query(sql(format!(
                "with done as materialized (
                     select q.account_id from {t} q
                     join unnest($2::uuid[], $3::timestamptz[]) as d(account_id, queued_at)
                         on d.account_id = q.account_id and d.queued_at = q.queued_at
                     where q.course_id = $1 order by q.account_id for update of q
                 )
                 delete from {t} q using done where q.course_id = $1 and q.account_id = done.account_id",
                t = self.table("recalculation")
            )))
            .bind(course.as_uuid())
            .bind(accounts.iter().map(PrincipalId::as_uuid).collect::<Vec<_>>())
            .bind(people.values().copied().collect::<Vec<_>>())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            tx.commit().await.map_err(kampus_db::classify)?;
            done.people += u64::try_from(people.len()).unwrap_or(u64::MAX);
        }
        Ok(done)
    }

    /// What some people have on the records of a course.
    async fn held_in(
        &self,
        conn: &mut PgConnection,
        course: CourseId,
        people: &[PrincipalId],
    ) -> Result<HashMap<(PrincipalId, RecordId), Held>> {
        let ids: Vec<uuid::Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select g.record_id, g.account_id, g.raw, g.\"final\", g.excluded, g.overridden,
                 g.locked_at is not null as locked from {} g
             join {} r on r.id = g.record_id where r.course_id = $1 and g.account_id = any($2)",
            self.table("grade"),
            self.table("record")
        )))
        .bind(course.as_uuid())
        .bind(&ids)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let number = |row: &sqlx::postgres::PgRow, column: &str| {
            row.get::<Option<Decimal>, _>(column).map(|d| d.normalize())
        };
        Ok(rows
            .iter()
            .map(|row| {
                (
                    (
                        PrincipalId::from_uuid(row.get("account_id")),
                        RecordId::from_uuid(row.get("record_id")),
                    ),
                    Held {
                        raw: number(row, "raw"),
                        value: number(row, "final"),
                        excluded: row.get("excluded"),
                        overridden: row.get("overridden"),
                        locked: row.get("locked"),
                    },
                )
            })
            .collect())
    }

    /// Recalculates the totals of some people in a course; returns how many totals changed.
    async fn recalculate_course_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        people: &[PrincipalId],
    ) -> Result<u64> {
        let layout = self.layout_in(&mut *conn, course.id).await?;
        let formulas = self.formulas_in(&mut *conn, course.id).await?;
        let derived: Vec<&Record> = derived_order(&layout.records, &formulas)
            .into_iter()
            .filter_map(|id| layout.records.iter().find(|r| r.id == id))
            .collect();
        let mut held = self.held_in(&mut *conn, course.id, people).await?;
        let mut writes = Writes::default();
        for person in people {
            for total in &derived {
                let current = held.get(&(*person, total.id)).copied().unwrap_or_default();
                if total.locked_at.is_some() || current.locked {
                    continue;
                }
                let value = if let Some(expr) = formulas.get(&total.id) {
                    expr.evaluate(&|read| {
                        held.get(&(*person, RecordId::from_uuid(read)))
                            .filter(|h| !h.excluded)
                            .and_then(|h| h.value)
                    })
                    .map(|v| v.round_dp(5).max(total.min).min(total.max).normalize())
                } else if let Some(category) = total
                    .total_of
                    .and_then(|c| layout.categories.iter().find(|k| k.id == c))
                {
                    category_value(&layout, category, total, &held, *person)
                        .map(|v| v.round_dp(5).normalize())
                } else {
                    continue;
                };
                let (next, changed) = current.computed(value);
                if changed {
                    writes.push(total.id, *person, value);
                }
                held.insert((*person, total.id), next);
            }
        }
        self.store_derived_in(conn, course, &writes).await
    }
}

/// The total of a category for a person, from the grades of its children.
fn category_value(
    layout: &Layout,
    category: &Category,
    total: &Record,
    held: &HashMap<(PrincipalId, RecordId), Held>,
    person: PrincipalId,
) -> Option<Decimal> {
    let children: Vec<Child> = children_of(&layout.records, category.id)
        .map(|r| Child {
            grade: held
                .get(&(person, r.id))
                .filter(|h| !h.excluded)
                .and_then(|h| h.value),
            min: r.min,
            max: r.max,
            weight: r.weight,
            extra_credit: r.extra_credit,
        })
        .collect();
    let rule = Rule {
        method: category.method,
        drop_lowest: usize::try_from(category.drop_lowest).unwrap_or(0),
        keep_highest: usize::try_from(category.keep_highest).unwrap_or(0),
        exclude_empty: category.exclude_empty,
    };
    aggregate(rule, &children, (total.min, total.max))
}

impl Records {
    /// Writes the derived grades that changed and publishes them; returns how many did. An override stays, what someone
    /// locked or overrode meanwhile is left alone, and a grade nothing computes any more goes, unless it says something
    /// of its own: that it is overridden, excluded or hidden.
    async fn store_derived_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        writes: &Writes,
    ) -> Result<u64> {
        if writes.records.is_empty() {
            return Ok(0);
        }
        let rows = sqlx::query(sql(format!(
            "with w as materialized (
                 select * from unnest($1::uuid[], $2::uuid[], $3::numeric[]) as w(record_id, account_id, value)
             ),
             set_values as (
                 insert into {t} (record_id, account_id, raw, \"final\")
                 select w.record_id, w.account_id, w.value, w.value from w where w.value is not null
                 order by w.record_id, w.account_id
                 on conflict (record_id, account_id) do update set raw = excluded.raw,
                     \"final\" = case when {t}.overridden then {t}.\"final\" else excluded.\"final\" end,
                     version = {t}.version + 1, updated_at = now()
                 where {t}.locked_at is null
                 returning record_id, account_id
             ),
             emptied as (
                 update {t} g set raw = null, \"final\" = case when g.overridden then g.\"final\" end,
                     version = g.version + 1, updated_at = now()
                 from w where w.value is null and g.record_id = w.record_id and g.account_id = w.account_id
                     and g.locked_at is null and (g.overridden or g.excluded or g.hidden_until is not null)
                 returning g.record_id, g.account_id
             ),
             gone as (
                 delete from {t} g using w
                 where w.value is null and g.record_id = w.record_id and g.account_id = w.account_id
                     and g.locked_at is null and not (g.overridden or g.excluded or g.hidden_until is not null)
                 returning g.record_id, g.account_id
             )
             select * from set_values union all select * from emptied union all select * from gone",
            t = self.table("grade")
        )))
        .bind(&writes.records)
        .bind(&writes.accounts)
        .bind(&writes.values)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let changed: Vec<(RecordId, PrincipalId)> = rows
            .iter()
            .map(|r| {
                (
                    RecordId::from_uuid(r.get("record_id")),
                    PrincipalId::from_uuid(r.get("account_id")),
                )
            })
            .collect();
        self.publish_grades_in(conn, events::TOTAL_CHANGED, course, &changed, None)
            .await?;
        Ok(u64::try_from(changed.len()).unwrap_or(u64::MAX))
    }

    /// Computes again what counts of the raw grades of a record, after its range, its multiplier or its offset changed.
    /// An override and a locked grade stay.
    pub(super) async fn recount_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        record: &Record,
        actor: Option<uuid::Uuid>,
    ) -> Result<()> {
        let rows = sqlx::query(sql(format!(
            "select account_id, raw, \"final\" from {} where record_id = $1 and raw is not null and not overridden
             and locked_at is null order by account_id for update",
            self.table("grade")
        )))
        .bind(record.id.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut writes = Writes::default();
        for row in &rows {
            let counts = counted(record, row.get("raw"));
            if row.get::<Option<Decimal>, _>("final") != Some(counts) {
                writes.push(
                    record.id,
                    PrincipalId::from_uuid(row.get("account_id")),
                    Some(counts),
                );
            }
        }
        if writes.records.is_empty() {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "update {} g set \"final\" = w.value, version = g.version + 1, updated_at = now()
             from unnest($2::uuid[], $3::numeric[]) as w(account_id, value)
             where g.record_id = $1 and g.account_id = w.account_id",
            self.table("grade")
        )))
        .bind(record.id.as_uuid())
        .bind(&writes.accounts)
        .bind(&writes.values)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let changed: Vec<(RecordId, PrincipalId)> = writes
            .accounts
            .iter()
            .map(|a| (record.id, PrincipalId::from_uuid(*a)))
            .collect();
        self.publish_grades_in(conn, events::GRADE_CHANGED, course, &changed, actor)
            .await
    }
}
