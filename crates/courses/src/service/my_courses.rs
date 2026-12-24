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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The courses of a person: those they take part in and see, a page at a time, searched, narrowed by where each one is in
//! time or by the marks the person put on it, and ordered in the server, in a number of queries that does not grow with
//! how many they are.

use std::collections::BTreeMap;

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::text::fold::{pattern, words};
use kampus_common::{Cursor, Error, FieldError, Result};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::instant;
use super::visibility::Standing;
use crate::{
    CatalogueItem, CategoryId, CourseId, CourseMark, Courses, ItemCategory, MyCourse, MyCourses,
    MyCoursesCounts, MyCoursesQuery, MyCoursesSort, Stage, sql,
};

/// Where a course `k` is in time, with `$2` the instant.
const STAGE: &str = "case when k.state = 'archived' or k.ends_at <= $2 then 'past' \
    when k.starts_at > $2 then 'future' else 'in_progress' end";

/// The person an actor acts as, if it acts as one.
const fn person(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(p) => Some(*p),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}

/// The error of a cursor of another list.
fn wrong_cursor() -> Error {
    Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")])
}

impl Courses {
    /// A page of the courses of a campus the actor takes part in and sees, with how many each view holds; none for who
    /// is not signed in or looks as another role.
    ///
    /// # Errors
    ///
    /// `validation` (`common.page_invalid`) for a limit out of range or a cursor of another list, and
    /// (`courses.my_courses_query_invalid`) for a text too long.
    pub async fn my_courses(
        &self,
        actor: &Actor,
        campus: ScopeId,
        query: &MyCoursesQuery,
    ) -> Result<MyCourses> {
        let page = query.page()?;
        let after = match page.after() {
            Some(cursor) => Some(uuid::Uuid::from_slice(cursor.as_bytes()).map_err(|_| wrong_cursor())?),
            None => None,
        };
        let none = MyCourses {
            items: Vec::new(),
            next: None,
            counts: MyCoursesCounts::default(),
        };
        let Some(account) = person(actor) else {
            return Ok(none);
        };
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let taking = self.participants.courses_of_in(&mut conn, account).await?;
        let standings = self.own_courses_in(&mut conn, actor, campus, &taking).await?;
        if standings.is_empty() {
            return Ok(none);
        }
        let ids: Vec<uuid::Uuid> = standings.keys().copied().collect();
        let patterns: Vec<String> = words(query.q.as_deref().unwrap_or_default())
            .iter()
            .map(|w| pattern(w))
            .collect();
        let counts = self.counts_in(&mut conn, account, &ids, &patterns).await?;
        let collate = self.collation_in(&mut conn, query.locale.as_deref()).await?;
        let (key, beyond, direction) = match query.sort {
            MyCoursesSort::Name => (format!("full_name{collate}"), ">", "asc"),
            MyCoursesSort::Newest => ("coalesce(starts_at, '-infinity')".to_owned(), "<", "desc"),
        };
        let mut rows = sqlx::query(sql(format!(
            "select k.id, k.scope_id, k.category_id, k.short_name, k.full_name, k.code, k.summary, k.starts_at,
                 k.ends_at, k.state, k.language_code, {STAGE} as stage, coalesce(m.starred, false) as starred,
                 coalesce(m.put_away, false) as put_away
             from (select *, {key} as place from {course} where id = any($1)) k
             left join {mark} m on m.course_id = k.id and m.account_id = $3
             where k.search_text like all($4::text[])
                 and case $5 when 'put_away' then coalesce(m.put_away, false)
                     when 'starred' then coalesce(m.starred and not m.put_away, false)
                     when 'all' then not coalesce(m.put_away, false)
                     else not coalesce(m.put_away, false) and {STAGE} = $5 end
                 and ($6::uuid is null
                     or (k.place, k.id) {beyond} (select {key}, id from {course} where id = $6))
             order by k.place {direction}, k.id {direction} limit $7",
            course = self.table("course"),
            mark = self.table("course_mark"),
        )))
        .bind(&ids)
        .bind(self.now().as_offset_date_time())
        .bind(account.as_uuid())
        .bind(&patterns)
        .bind(query.view.as_str())
        .bind(after)
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let more = rows.len() > limit;
        rows.truncate(limit);
        let categories: Vec<uuid::Uuid> = rows.iter().map(|r| r.get("category_id")).collect();
        let paths = self.category_paths_in(&mut conn, &categories).await?;
        let items = rows
            .iter()
            .map(|row| my_course(row, &standings, &paths))
            .collect::<Result<Vec<_>>>()?;
        Ok(MyCourses {
            next: items
                .last()
                .filter(|_| more)
                .map(|last| Cursor::from_bytes(last.course.id.as_uuid().as_bytes().to_vec())),
            items,
            counts,
        })
    }

    /// Puts the marks of the actor on a course they take part in; none of them forgets the row.
    ///
    /// # Errors
    ///
    /// `not_found` (`courses.course_not_found`) for a course the actor does not see or takes no part in, so it does not
    /// tell which.
    pub async fn mark_course(&self, actor: &Actor, course: CourseId, mark: CourseMark) -> Result<CourseMark> {
        let hidden = || Error::not_found("courses.course_not_found");
        let account = person(actor).ok_or_else(hidden)?;
        let found = self.course(course).await?;
        if !self.sees(actor, found.scope).await? || !self.participants.takes_part(course, account).await? {
            return Err(hidden());
        }
        if mark == CourseMark::default() {
            sqlx::query(sql(format!(
                "delete from {} where course_id = $1 and account_id = $2",
                self.table("course_mark")
            )))
            .bind(course.as_uuid())
            .bind(account.as_uuid())
            .execute(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            return Ok(mark);
        }
        sqlx::query(sql(format!(
            "insert into {} (course_id, account_id, starred, put_away) values ($1, $2, $3, $4)
             on conflict (course_id, account_id)
             do update set starred = excluded.starred, put_away = excluded.put_away",
            self.table("course_mark")
        )))
        .bind(course.as_uuid())
        .bind(account.as_uuid())
        .bind(mark.starred)
        .bind(mark.put_away)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(mark)
    }

    /// The courses of a campus, among those given, that the actor sees, each with what it is now for learners.
    async fn own_courses_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        campus: ScopeId,
        courses: &[CourseId],
    ) -> Result<BTreeMap<uuid::Uuid, Standing>> {
        if courses.is_empty() {
            return Ok(BTreeMap::new());
        }
        let ids: Vec<uuid::Uuid> = courses.iter().map(CourseId::as_uuid).collect();
        let rows: Vec<(uuid::Uuid, uuid::Uuid)> = sqlx::query_as(sql(format!(
            "select id, scope_id from {} where campus_id = $1 and id = any($2)",
            self.table("course")
        )))
        .bind(campus.as_uuid())
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let scopes: Vec<ScopeId> = rows.iter().map(|(_, s)| ScopeId::from_uuid(*s)).collect();
        let standings = self.standings_in(&mut *conn, &scopes).await?;
        let seen = self.seen_of_in(conn, actor, &standings).await?;
        Ok(rows
            .into_iter()
            .filter_map(|(id, scope)| {
                let scope = ScopeId::from_uuid(scope);
                let standing = standings.get(&scope).filter(|_| seen.contains(&scope))?;
                Some((id, *standing))
            })
            .collect())
    }

    /// How many of some courses each view of a person holds, of those that have every word.
    async fn counts_in(
        &self,
        conn: &mut PgConnection,
        account: PrincipalId,
        ids: &[uuid::Uuid],
        patterns: &[String],
    ) -> Result<MyCoursesCounts> {
        let row = sqlx::query(sql(format!(
            "select count(*) filter (where not away) as every,
                 count(*) filter (where not away and stage = 'in_progress') as in_progress,
                 count(*) filter (where not away and stage = 'future') as future,
                 count(*) filter (where not away and stage = 'past') as past,
                 count(*) filter (where not away and starred) as starred,
                 count(*) filter (where away) as put_away
             from (select {STAGE} as stage, coalesce(m.starred, false) as starred,
                       coalesce(m.put_away, false) as away
                   from {course} k left join {mark} m on m.course_id = k.id and m.account_id = $3
                   where k.id = any($1) and k.search_text like all($4::text[])) c",
            course = self.table("course"),
            mark = self.table("course_mark"),
        )))
        .bind(ids)
        .bind(self.now().as_offset_date_time())
        .bind(account.as_uuid())
        .bind(patterns)
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(MyCoursesCounts {
            all: row.get("every"),
            in_progress: row.get("in_progress"),
            future: row.get("future"),
            past: row.get("past"),
            starred: row.get("starred"),
            put_away: row.get("put_away"),
        })
    }

    /// The names from the top of the campus down to each of some categories.
    async fn category_paths_in(
        &self,
        conn: &mut PgConnection,
        categories: &[uuid::Uuid],
    ) -> Result<BTreeMap<uuid::Uuid, Vec<String>>> {
        let rows: Vec<(uuid::Uuid, String)> = sqlx::query_as(sql(format!(
            "with recursive up as (
                 select id as of, name, parent_id, 0 as depth from {t} where id = any($1)
                 union all
                 select up.of, c.name, c.parent_id, up.depth + 1 from {t} c join up on c.id = up.parent_id
             ) select of, name from up order by of, depth desc",
            t = self.table("category")
        )))
        .bind(categories)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut paths: BTreeMap<uuid::Uuid, Vec<String>> = BTreeMap::new();
        for (category, name) in rows {
            paths.entry(category).or_default().push(name);
        }
        Ok(paths)
    }
}

/// A course of a person from its row.
fn my_course(
    row: &PgRow,
    standings: &BTreeMap<uuid::Uuid, Standing>,
    paths: &BTreeMap<uuid::Uuid, Vec<String>>,
) -> Result<MyCourse> {
    let id: uuid::Uuid = row.get("id");
    let category: uuid::Uuid = row.get("category_id");
    Ok(MyCourse {
        course: CatalogueItem {
            id: CourseId::from_uuid(id),
            scope: ScopeId::from_uuid(row.get("scope_id")),
            short_name: row.get("short_name"),
            full_name: row.get("full_name"),
            code: row.get("code"),
            summary: row.get("summary"),
            starts_at: instant(row, "starts_at"),
            ends_at: instant(row, "ends_at"),
            state: row.get::<String, _>("state").parse()?,
            language_code: row.get("language_code"),
            hidden: standings.get(&id) != Some(&Standing::Shown),
            category: ItemCategory {
                id: CategoryId::from_uuid(category),
                path: paths.get(&category).cloned().unwrap_or_default(),
            },
            fields: BTreeMap::new(),
        },
        stage: Stage::read(row.get("stage")),
        mark: CourseMark {
            starred: row.get("starred"),
            put_away: row.get("put_away"),
        },
    })
}
