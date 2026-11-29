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
// @package   kampus-users
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The audiences of page templates that users keep: system groups, read and written on the caller's connection, and
//! the names of people.

use std::collections::BTreeSet;

use kampus_access::{PrincipalId, ScopeId};
use kampus_common::{Error, FieldError, Result};
use kampus_customise::AudienceLabel;
use sqlx::{PgConnection, Row};

use crate::{Users, sql};

impl Users {
    /// Among some templates, those whose system groups hold a person.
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
            "select distinct t.template_id from {} t join {} m on m.group_id = t.group_id
             where m.account_id = $1 and t.template_id = any($2)",
            self.table("page_template_system_group"),
            self.table("system_group_member")
        )))
        .bind(person.as_uuid())
        .bind(templates)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Replaces the system groups a template reaches, each of which must exist; the scopes they belong to.
    ///
    /// # Errors
    ///
    /// `validation` (`customise.audience_unknown`) for a group that does not exist.
    pub async fn set_template_groups_in(
        &self,
        conn: &mut PgConnection,
        template: uuid::Uuid,
        groups: &[uuid::Uuid],
    ) -> Result<Vec<ScopeId>> {
        sqlx::query(sql(format!(
            "delete from {} where template_id = $1",
            self.table("page_template_system_group")
        )))
        .bind(template)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let added = sqlx::query(sql(format!(
            "insert into {} (template_id, group_id) select $1, g.id from {} g where g.id = any($2)",
            self.table("page_template_system_group"),
            self.table("system_group")
        )))
        .bind(template)
        .bind(groups)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        let wanted: BTreeSet<&uuid::Uuid> = groups.iter().collect();
        if usize::try_from(added).unwrap_or(0) != wanted.len() {
            return Err(Error::validation(
                "customise.audience_unknown",
                vec![FieldError::new("system_groups", "exists")],
            ));
        }
        let scopes: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct scope_id from {} where id = any($1)",
            self.table("system_group")
        )))
        .bind(groups)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(scopes.into_iter().map(ScopeId::from_uuid).collect())
    }

    /// The system groups a template reaches, named.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn template_groups_in(
        &self,
        conn: &mut PgConnection,
        template: uuid::Uuid,
    ) -> Result<Vec<AudienceLabel>> {
        let rows = sqlx::query(sql(format!(
            "select g.id, g.name, g.code from {} t join {} g on g.id = t.group_id where t.template_id = $1
             order by g.name",
            self.table("page_template_system_group"),
            self.table("system_group")
        )))
        .bind(template)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| AudienceLabel {
                id: r.get("id"),
                label: r.get("name"),
                detail: Some(r.get("code")),
            })
            .collect())
    }

    /// The people the system groups of a template hold, in order of id after `after`, at most `limit`.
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
            "select distinct m.account_id from {} m join {} t on t.group_id = m.group_id
             where t.template_id = $1 and ($2::uuid is null or m.account_id > $2)
             order by m.account_id limit $3",
            self.table("system_group_member"),
            self.table("page_template_system_group")
        )))
        .bind(template)
        .bind(after.map(|a| a.as_uuid()))
        .bind(i64::from(limit))
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(ids.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// The names of some people, from their profiles; a person without a name is named by nothing.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn labels_in(
        &self,
        conn: &mut PgConnection,
        people: &[PrincipalId],
    ) -> Result<Vec<AudienceLabel>> {
        let ids: Vec<uuid::Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select u.id, coalesce(p.display_name, nullif(trim(concat_ws(' ', p.given_name, p.family_name)), ''), '') as name
             from unnest($1::uuid[]) as u(id) left join {} p on p.account_id = u.id",
            self.table("profile")
        )))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| AudienceLabel {
                id: r.get("id"),
                label: r.get("name"),
                detail: None,
            })
            .collect())
    }
}
