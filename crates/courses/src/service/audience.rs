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

//! The audiences of page templates that courses keep: course groups and group sets, read and written on the caller's
//! connection, and the names of categories and courses as places.

use std::collections::BTreeSet;

use kampus_access::{PrincipalId, ScopeId};
use kampus_common::{Error, FieldError, Result};
use kampus_customise::AudienceLabel;
use sqlx::{PgConnection, Row};

use crate::{Courses, sql};

impl Courses {
    /// Among some templates, those whose groups, or the groups of whose group sets, hold a person.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn template_reaching_in(
        &self,
        conn: &mut PgConnection,
        person: PrincipalId,
        templates: &[uuid::Uuid],
    ) -> Result<Vec<uuid::Uuid>> {
        sqlx::query_scalar(sql(format!(
            "select pg.template_id from {tg} pg join {member} m on m.group_id = pg.group_id
             where m.account_id = $1 and pg.template_id = any($2)
             union
             select ps.template_id from {ts} ps join {set_group} sg on sg.set_id = ps.set_id
                 join {member} m on m.group_id = sg.group_id
             where m.account_id = $1 and ps.template_id = any($2)",
            tg = self.table("page_template_group"),
            ts = self.table("page_template_group_set"),
            set_group = self.table("group_set_group"),
            member = self.table("group_member")
        )))
        .bind(person.as_uuid())
        .bind(templates)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Replaces the groups and group sets a template reaches, each of which must exist; the scopes of their courses.
    ///
    /// # Errors
    ///
    /// `validation` (`customise.audience_unknown`) for a group or a set that does not exist.
    pub async fn set_template_groups_in(
        &self,
        conn: &mut PgConnection,
        template: uuid::Uuid,
        groups: &[uuid::Uuid],
        sets: &[uuid::Uuid],
    ) -> Result<Vec<ScopeId>> {
        for table in ["page_template_group", "page_template_group_set"] {
            sqlx::query(sql(format!(
                "delete from {} where template_id = $1",
                self.table(table)
            )))
            .bind(template)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        for (table, column, targets, field) in [
            ("page_template_group", "group_id", groups, "groups"),
            ("page_template_group_set", "set_id", sets, "group_sets"),
        ] {
            let wanted: BTreeSet<&uuid::Uuid> = targets.iter().collect();
            let source = if field == "groups" { "group" } else { "group_set" };
            let added = sqlx::query(sql(format!(
                "insert into {} (template_id, {column}) select $1, t.id from {} t where t.id = any($2)",
                self.table(table),
                self.table(source)
            )))
            .bind(template)
            .bind(targets)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            if usize::try_from(added).unwrap_or(0) != wanted.len() {
                return Err(Error::validation(
                    "customise.audience_unknown",
                    vec![FieldError::new(field, "exists")],
                ));
            }
        }
        let scopes: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select c.scope_id from {group} g join {course} c on c.id = g.course_id where g.id = any($1)
             union
             select c.scope_id from {set} s join {course} c on c.id = s.course_id where s.id = any($2)",
            group = self.table("group"),
            set = self.table("group_set"),
            course = self.table("course")
        )))
        .bind(groups)
        .bind(sets)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(scopes.into_iter().map(ScopeId::from_uuid).collect())
    }

    /// The groups and the group sets a template reaches, each named with its course.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn template_groups_in(
        &self,
        conn: &mut PgConnection,
        template: uuid::Uuid,
    ) -> Result<(Vec<AudienceLabel>, Vec<AudienceLabel>)> {
        let mut found = Vec::new();
        for (link, column, table) in [
            ("page_template_group", "group_id", "group"),
            ("page_template_group_set", "set_id", "group_set"),
        ] {
            let rows = sqlx::query(sql(format!(
                "select t.id, t.name, c.short_name from {} l join {} t on t.id = l.{column}
                     join {} c on c.id = t.course_id
                 where l.template_id = $1 order by c.short_name, t.name",
                self.table(link),
                self.table(table),
                self.table("course")
            )))
            .bind(template)
            .fetch_all(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            found.push(
                rows.iter()
                    .map(|r| AudienceLabel {
                        id: r.get("id"),
                        label: r.get("name"),
                        detail: Some(r.get("short_name")),
                    })
                    .collect::<Vec<_>>(),
            );
        }
        let sets = found.pop().unwrap_or_default();
        let groups = found.pop().unwrap_or_default();
        Ok((groups, sets))
    }

    /// The people the groups and group sets of a template hold, in order of id after `after`, at most `limit`.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn template_people_in(
        &self,
        conn: &mut PgConnection,
        template: uuid::Uuid,
        after: Option<PrincipalId>,
        limit: u32,
    ) -> Result<Vec<PrincipalId>> {
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct m.account_id from {member} m
             where (m.group_id in (select group_id from {tg} where template_id = $1)
                 or m.group_id in (select sg.group_id from {ts} ps join {set_group} sg on sg.set_id = ps.set_id
                                   where ps.template_id = $1))
                 and ($2::uuid is null or m.account_id > $2)
             order by m.account_id limit $3",
            member = self.table("group_member"),
            tg = self.table("page_template_group"),
            ts = self.table("page_template_group_set"),
            set_group = self.table("group_set_group")
        )))
        .bind(template)
        .bind(after.map(|a| a.as_uuid()))
        .bind(i64::from(limit))
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(ids.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// The names of the categories and courses of some scopes; a scope that is neither is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn place_labels_in(
        &self,
        conn: &mut PgConnection,
        places: &[ScopeId],
    ) -> Result<Vec<AudienceLabel>> {
        let ids: Vec<uuid::Uuid> = places.iter().map(ScopeId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select scope_id, name, null::text as detail from {} where scope_id = any($1)
             union all
             select scope_id, full_name, short_name from {} where scope_id = any($1)",
            self.table("category"),
            self.table("course")
        )))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| AudienceLabel {
                id: r.get("scope_id"),
                label: r.get("name"),
                detail: r.get("detail"),
            })
            .collect())
    }
}
