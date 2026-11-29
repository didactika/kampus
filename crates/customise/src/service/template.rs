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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Page templates: a scope that gathers others names arrangements of a page kind, orders them, gives each an
//! audience, and may discard in bulk the own arrangements of the pages a template reaches.

use std::collections::{BTreeMap, BTreeSet};

use kampus_access::{Actor, PrincipalId, ScopeId, ScopeKind};
use kampus_common::{Error, FieldError, Result};
use serde_json::{Value, json};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::effective::gathers;
use super::layout::Holder;
use super::{is_code, principal};
use crate::permissions::LAYOUT_MANAGE;
use crate::{
    AudienceGroups, AudienceSpec, Customise, Layout, NewTemplate, Origin, Placement, Reach, RoleAudience,
    Template, TemplateAudiences, TemplateId, TemplateSummary, sql,
};

/// The most templates a scope gives a page kind.
const MAX_TEMPLATES: i64 = 100;

/// The most roles and places, together, a template reaches, and the most groups of each kind.
const MAX_TARGETS: usize = 200;

/// The most accounts a template picks.
const MAX_ACCOUNTS: usize = 10_000;

/// How many people or pages are read, or discarded, at a time.
const CHUNK: u32 = 500;

/// The same, as a length.
const CHUNK_LEN: usize = 500;

/// The longest code and name of a template.
const MAX_TEXT: usize = 200;

/// The job that discards the own arrangements of the pages a template reaches.
pub const APPLY_JOB: &str = "customise.apply_template";

/// The columns of a template as listed.
const COLUMNS: &str = "t.id, t.scope_id, t.page_kind_code, t.code, t.labels, t.position, t.version, l.locked";

/// A template from its row.
fn summary(row: &PgRow, inherited: bool) -> TemplateSummary {
    TemplateSummary {
        id: TemplateId::from_uuid(row.get("id")),
        scope: ScopeId::from_uuid(row.get("scope_id")),
        page_kind: row.get("page_kind_code"),
        code: row.get("code"),
        labels: serde_json::from_value(row.get("labels")).unwrap_or_default(),
        position: u32::try_from(row.get::<i32, _>("position")).unwrap_or(0),
        locked: row.get("locked"),
        inherited,
        version: row.get("version"),
    }
}

/// The problems of the code and the names of a template.
fn naming_problems(code: &str, labels: &BTreeMap<String, String>) -> Vec<FieldError> {
    let mut problems = Vec::new();
    if !is_code(code) || code.len() > MAX_TEXT {
        problems.push(FieldError::new("code", "code"));
    }
    if labels.is_empty() {
        problems.push(FieldError::new("labels", "required"));
    }
    for (language, text) in labels {
        let tag = !language.is_empty()
            && language.len() <= 35
            && language.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !tag {
            problems.push(FieldError::new(format!("labels.{language}"), "language"));
        } else if text.trim().is_empty() {
            problems.push(FieldError::new(format!("labels.{language}"), "required"));
        } else if text.trim().chars().count() > MAX_TEXT {
            problems.push(FieldError::new(format!("labels.{language}"), "length"));
        }
    }
    problems
}

/// The names of a template as stored.
fn trimmed(labels: &BTreeMap<String, String>) -> Value {
    json!(
        labels
            .iter()
            .map(|(language, text)| (language.clone(), text.trim().to_owned()))
            .collect::<BTreeMap<_, _>>()
    )
}

/// Refused: the actor may not arrange pages in the scope.
fn denied() -> Error {
    Error::permission_denied("access.denied")
        .with_param("permission", LAYOUT_MANAGE)
        .with_param("rule", "no_allow")
}

/// A refused audience.
fn audience(code: &str, field: &str, rule: &str) -> Error {
    Error::validation(code, vec![FieldError::new(field, rule)])
}

/// Refuses an audience the page kind does not take, or one past the most targets of a kind.
fn shape(personal: bool, spec: &AudienceSpec) -> Option<Error> {
    if !personal {
        for (field, used) in [
            ("accounts", !spec.accounts.is_empty()),
            ("roles", !spec.roles.is_empty()),
            ("groups", !spec.groups.is_empty()),
            ("group_sets", !spec.group_sets.is_empty()),
            ("system_groups", !spec.system_groups.is_empty()),
        ] {
            if used {
                return Some(audience("customise.audience_kind", field, "page_kind"));
            }
        }
    }
    for (field, count, most) in [
        ("roles", spec.roles.len() + spec.places.len(), MAX_TARGETS),
        ("accounts", spec.accounts.len(), MAX_ACCOUNTS),
        ("groups", spec.groups.len(), MAX_TARGETS),
        ("group_sets", spec.group_sets.len(), MAX_TARGETS),
        ("system_groups", spec.system_groups.len(), MAX_TARGETS),
    ] {
        if count > most {
            return Some(audience("customise.audience_limit", field, "length"));
        }
    }
    None
}

impl Customise {
    /// The templates of a page kind a scope gives, then those of the scopes above it, which it only reads; each owner
    /// in its order.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `customise.layout.manage` in the scope.
    pub async fn templates(
        &self,
        actor: &Actor,
        scope: ScopeId,
        page_kind: &str,
    ) -> Result<Vec<TemplateSummary>> {
        if !self.access.check(actor, LAYOUT_MANAGE, scope).await?.allowed {
            return Err(denied());
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let depths = self.depths(&mut conn, scope).await?;
        let ids: Vec<uuid::Uuid> = depths.keys().copied().collect();
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} t join {} l on l.template_id = t.id
             where t.page_kind_code = $1 and t.scope_id = any($2)",
            self.table("page_template"),
            self.table("layout")
        )))
        .bind(page_kind)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        drop(conn);
        let mut listed: Vec<(i32, TemplateSummary)> = rows
            .iter()
            .map(|r| {
                let depth = depths
                    .get(&r.get::<uuid::Uuid, _>("scope_id"))
                    .copied()
                    .unwrap_or(i32::MAX);
                (depth, summary(r, depth > 0))
            })
            .collect();
        listed.sort_by(|a, b| (a.0, a.1.position, &a.1.code).cmp(&(b.0, b.1.position, &b.1.code)));
        Ok(listed.into_iter().map(|(_, t)| t).collect())
    }

    /// A template as stored, on the caller's connection.
    async fn summary_in(&self, conn: &mut PgConnection, id: TemplateId) -> Result<TemplateSummary> {
        let row = sqlx::query(sql(format!(
            "select {COLUMNS} from {} t join {} l on l.template_id = t.id where t.id = $1",
            self.table("page_template"),
            self.table("layout")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("customise.template_not_found"))?;
        Ok(summary(&row, false))
    }

    /// The scope that owns a template.
    ///
    /// # Errors
    ///
    /// `not_found` (`customise.template_not_found`).
    pub async fn template_scope(&self, id: TemplateId) -> Result<ScopeId> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        Ok(self.summary_in(&mut conn, id).await?.scope)
    }

    /// A template, read on a connection of its own, for who may arrange pages in its scope.
    async fn managed(&self, actor: &Actor, id: TemplateId) -> Result<TemplateSummary> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let found = self.summary_in(&mut conn, id).await?;
        drop(conn);
        if self
            .access
            .check(actor, LAYOUT_MANAGE, found.scope)
            .await?
            .allowed
        {
            Ok(found)
        } else {
            Err(denied())
        }
    }

    /// A template with its audiences.
    ///
    /// # Errors
    ///
    /// `not_found` (`customise.template_not_found`), `permission_denied` without `customise.layout.manage` in its
    /// scope.
    pub async fn template(&self, actor: &Actor, id: TemplateId) -> Result<Template> {
        let summary = self.managed(actor, id).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let accounts: Vec<PrincipalId> = sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select principal_id from {} where template_id = $1 order by principal_id",
            self.table("page_template_account")
        )))
        .bind(id.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .map(PrincipalId::from_uuid)
        .collect();
        let roles: Vec<RoleAudience> = sqlx::query(sql(format!(
            "select role_id, scope_id from {} where template_id = $1 order by role_id, scope_id",
            self.table("page_template_role")
        )))
        .bind(id.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| RoleAudience {
            role: kampus_access::RoleId::from_uuid(r.get("role_id")),
            within: Some(ScopeId::from_uuid(r.get("scope_id"))),
        })
        .collect();
        let places = self.places_in(&mut conn, id).await?;
        let view = self
            .audiences
            .describe_in(&mut conn, id, &accounts, &places)
            .await?;
        drop(conn);
        Ok(Template {
            summary,
            audiences: TemplateAudiences {
                accounts: view.accounts,
                roles,
                places: view.places,
                groups: view.groups,
                group_sets: view.group_sets,
                system_groups: view.system_groups,
            },
        })
    }

    /// The places a template reaches.
    async fn places_in(&self, conn: &mut PgConnection, id: TemplateId) -> Result<Vec<ScopeId>> {
        Ok(sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select scope_id from {} where template_id = $1 order by scope_id",
            self.table("page_template_place")
        )))
        .bind(id.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .map(ScopeId::from_uuid)
        .collect())
    }

    /// Creates a template of a page kind in a scope that gathers others, last in its order: empty, or as the page of a
    /// scope resolves for the creator, without the widgets held over it.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `customise.layout.manage` in the scope or when the creator may not arrange the
    /// page it starts as, `not_found` for an unknown page kind, `validation` (`customise.template_invalid`) for a
    /// code or a name that is not one, (`customise.template_scope`) for a scope that gathers none, or a category for a
    /// personal page, `conflict` (`customise.template_code_taken`) for a code the scope gives the page kind already
    /// and (`customise.template_limit`) past the most templates a scope gives a page kind.
    pub async fn create_template(&self, actor: &Actor, scope: ScopeId, new: NewTemplate) -> Result<Template> {
        if !self.access.check(actor, LAYOUT_MANAGE, scope).await?.allowed {
            return Err(denied());
        }
        let problems = naming_problems(&new.code, &new.labels);
        if !problems.is_empty() {
            return Err(Error::validation("customise.template_invalid", problems));
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.grid(&mut conn, &new.page_kind).await?;
        let kind = self
            .access
            .path(&mut conn, scope)
            .await?
            .first()
            .map(|s| s.kind)
            .ok_or_else(|| Error::not_found("access.scope_not_found"))?;
        drop(conn);
        if !gathers(kind) || (self.personal(&new.page_kind) && kind == ScopeKind::Category) {
            return Err(audience("customise.template_scope", "scope", "kind"));
        }
        let placements: Vec<Placement> = match new.from {
            Some(from) => {
                if !self.arranges(actor, &new.page_kind, from).await? {
                    return Err(denied());
                }
                self.layout(actor, &new.page_kind, from)
                    .await?
                    .placements
                    .into_iter()
                    .filter(|p| !p.held)
                    .map(|p| Placement { grows: false, ..p })
                    .collect()
            }
            None => Vec::new(),
        };
        let mut tx = self.db.begin().await?;
        let count: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where scope_id = $1 and page_kind_code = $2",
            self.table("page_template")
        )))
        .bind(scope.as_uuid())
        .bind(&new.page_kind)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if count >= MAX_TEMPLATES {
            return Err(Error::conflict("customise.template_limit"));
        }
        let id: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "insert into {t} (id, scope_id, page_kind_code, code, labels, position, created_by)
             select $1, $2, $3, $4, $5, coalesce(max(position) + 1, 0), $6 from {t}
             where scope_id = $2 and page_kind_code = $3
             on conflict (scope_id, page_kind_code, code) do nothing returning id",
            t = self.table("page_template")
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(scope.as_uuid())
        .bind(&new.page_kind)
        .bind(&new.code)
        .bind(trimmed(&new.labels))
        .bind(principal(actor))
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let id = TemplateId::from_uuid(id.ok_or_else(|| Error::conflict("customise.template_code_taken"))?);
        self.write_layout_in(
            &mut tx,
            &new.page_kind,
            Holder::Template(id),
            &placements,
            new.locked,
        )
        .await?;
        self.record_in(
            &mut tx,
            "template",
            &new.code,
            scope,
            principal(actor),
            (
                None,
                Some(json!({ "template": id, "page_kind": new.page_kind, "labels": new.labels, "placements": placements, "locked": new.locked })),
            ),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.template(actor, id).await
    }

    /// Renames a template, on the version it was read at.
    ///
    /// # Errors
    ///
    /// Those of [`Customise::template`], `validation` (`customise.template_invalid`), `conflict`
    /// (`customise.template_code_taken`) and (`customise.template_changed`) when it changed since it was read.
    pub async fn update_template(
        &self,
        actor: &Actor,
        id: TemplateId,
        (code, labels): (&str, &BTreeMap<String, String>),
        version: i32,
    ) -> Result<Template> {
        let stored = self.managed(actor, id).await?;
        let problems = naming_problems(code, labels);
        if !problems.is_empty() {
            return Err(Error::validation("customise.template_invalid", problems));
        }
        let mut tx = self.db.begin().await?;
        let changed = sqlx::query(sql(format!(
            "update {} set code = $2, labels = $3, version = version + 1, updated_at = now()
             where id = $1 and version = $4",
            self.table("page_template")
        )))
        .bind(id.as_uuid())
        .bind(code)
        .bind(trimmed(labels))
        .bind(version)
        .execute(&mut *tx)
        .await
        .map_err(|e| match kampus_db::classify(e) {
            taken if taken.code() == "db.unique_violation" => {
                Error::conflict("customise.template_code_taken")
            }
            other => other,
        })?
        .rows_affected();
        if changed == 0 {
            return Err(Error::conflict("customise.template_changed"));
        }
        self.record_in(
            &mut tx,
            "template",
            code,
            stored.scope,
            principal(actor),
            (
                Some(json!({ "code": stored.code, "labels": stored.labels })),
                Some(json!({ "code": code, "labels": labels })),
            ),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.template(actor, id).await
    }

    /// Deletes a template with its arrangement and its audiences.
    ///
    /// # Errors
    ///
    /// Those of [`Customise::template`].
    pub async fn delete_template(&self, actor: &Actor, id: TemplateId) -> Result<()> {
        let stored = self.managed(actor, id).await?;
        let mut tx = self.db.begin().await?;
        sqlx::query(sql(format!(
            "delete from {} where id = $1",
            self.table("page_template")
        )))
        .bind(id.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.record_in(
            &mut tx,
            "template",
            &stored.code,
            stored.scope,
            principal(actor),
            (
                Some(json!({ "template": id, "page_kind": stored.page_kind })),
                None,
            ),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Puts the templates a scope gives a page kind in a new order, every one of them, the first first.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `customise.layout.manage` in the scope, `validation` (`customise.template_order`)
    /// when the list is not every template of the scope and the page kind once.
    pub async fn order_templates(
        &self,
        actor: &Actor,
        scope: ScopeId,
        page_kind: &str,
        order: &[TemplateId],
    ) -> Result<Vec<TemplateSummary>> {
        if !self.access.check(actor, LAYOUT_MANAGE, scope).await?.allowed {
            return Err(denied());
        }
        let mut tx = self.db.begin().await?;
        let stored: BTreeSet<uuid::Uuid> = sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select id from {} where scope_id = $1 and page_kind_code = $2 for update",
            self.table("page_template")
        )))
        .bind(scope.as_uuid())
        .bind(page_kind)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .collect();
        let given: Vec<uuid::Uuid> = order.iter().map(TemplateId::as_uuid).collect();
        let distinct: BTreeSet<uuid::Uuid> = given.iter().copied().collect();
        if distinct.len() != given.len() || distinct != stored {
            return Err(audience("customise.template_order", "templates", "all"));
        }
        let positions: Vec<i32> = (0..).take(given.len()).collect();
        // One statement for the whole order, which is written at once so no two templates ever share a place.
        sqlx::query(sql(format!(
            "update {} t set position = v.position from unnest($1::uuid[], $2::integer[]) as v(id, position)
             where t.id = v.id",
            self.table("page_template")
        )))
        .bind(&given)
        .bind(&positions)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.record_in(
            &mut tx,
            "template",
            page_kind,
            scope,
            principal(actor),
            (None, Some(json!({ "order": given }))),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.templates(actor, scope, page_kind).await
    }

    /// The arrangement of a template, with the widgets the scopes above its owner lock on it.
    ///
    /// # Errors
    ///
    /// Those of [`Customise::template`].
    pub async fn template_layout(&self, actor: &Actor, id: TemplateId) -> Result<Layout> {
        let stored = self.managed(actor, id).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let grid = self.grid(&mut conn, &stored.page_kind).await?;
        let resolution = self
            .resolve_in(&mut conn, &stored.page_kind, stored.scope)
            .await?;
        let layout: uuid::Uuid = sqlx::query_scalar(sql(format!(
            "select id from {} where template_id = $1",
            self.table("layout")
        )))
        .bind(id.as_uuid())
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let rows = self.placements_in(&mut conn, layout).await?;
        let held_rows = self.held_in(&mut conn, &resolution.above(0)).await?;
        let available = self.available(&mut conn, &stored.page_kind).await?;
        drop(conn);
        let editable = !resolution.locked_above();
        let placements = self
            .compose(
                actor,
                (&stored.page_kind, stored.scope, grid),
                (&rows, &held_rows),
                Some(available.as_slice()),
            )
            .await?;
        Ok(Layout {
            page_kind: stored.page_kind,
            grid,
            placements,
            origin: Origin::Template {
                template: id,
                scope: stored.scope,
                locked: stored.locked,
            },
            editable,
            lockable: editable,
            widgets: if editable { available } else { Vec::new() },
        })
    }

    /// Replaces the arrangement of a template, locked or not.
    ///
    /// # Errors
    ///
    /// Those of [`Customise::template`], and those of [`Customise::set_layout`] for the placements.
    pub async fn set_template_layout(
        &self,
        actor: &Actor,
        id: TemplateId,
        placements: Vec<Placement>,
        locked: bool,
    ) -> Result<Layout> {
        let stored = self.managed(actor, id).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let grid = self.grid(&mut conn, &stored.page_kind).await?;
        let resolution = self
            .resolve_in(&mut conn, &stored.page_kind, stored.scope)
            .await?;
        let held_rows = self.held_in(&mut conn, &resolution.above(0)).await?;
        let placements = self
            .checked_in(&mut conn, &stored.page_kind, grid, &held_rows, placements)
            .await?;
        drop(conn);
        if resolution.locked_above() {
            return Err(Error::conflict("customise.locked_above"));
        }
        let mut tx = self.db.begin().await?;
        self.write_layout_in(
            &mut tx,
            &stored.page_kind,
            Holder::Template(id),
            &placements,
            locked,
        )
        .await?;
        self.record_in(
            &mut tx,
            "template",
            &stored.code,
            stored.scope,
            principal(actor),
            (
                None,
                Some(json!({ "template": id, "placements": placements, "locked": locked })),
            ),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.template_layout(actor, id).await
    }

    /// Replaces whom or what a template reaches: on a personal page people, on any other page only places.
    ///
    /// # Errors
    ///
    /// Those of [`Customise::template`], `validation` (`customise.audience_kind`) for an audience the page kind does
    /// not take or a place that is not a category nor a course, (`customise.audience_outside`) for a target outside
    /// the scope of the template, (`customise.audience_implicit`) for a role that holds without a grant, and
    /// (`customise.audience_limit`) past the most targets of a kind.
    pub async fn set_audiences(&self, actor: &Actor, id: TemplateId, spec: AudienceSpec) -> Result<Template> {
        let stored = self.managed(actor, id).await?;
        let owner = stored.scope;
        let personal = self.personal(&stored.page_kind);
        if let Some(refused) = shape(personal, &spec) {
            return Err(refused);
        }
        let roles: Vec<(kampus_access::RoleId, ScopeId)> = spec
            .roles
            .iter()
            .map(|r| (r.role, r.within.unwrap_or(owner)))
            .collect();
        let mut tx = self.db.begin().await?;
        self.check_targets_in(&mut tx, owner, &roles, &spec).await?;
        let places: BTreeSet<ScopeId> = spec.places.iter().copied().collect();
        for table in [
            "page_template_account",
            "page_template_role",
            "page_template_place",
        ] {
            sqlx::query(sql(format!(
                "delete from {} where template_id = $1",
                self.table(table)
            )))
            .bind(id.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        let accounts: Vec<uuid::Uuid> = spec.accounts.iter().map(PrincipalId::as_uuid).collect();
        sqlx::query(sql(format!(
            "insert into {} (template_id, principal_id) select $1, unnest($2::uuid[]) on conflict do nothing",
            self.table("page_template_account")
        )))
        .bind(id.as_uuid())
        .bind(&accounts)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let (role_uuids, within): (Vec<uuid::Uuid>, Vec<uuid::Uuid>) =
            roles.iter().map(|(r, s)| (r.as_uuid(), s.as_uuid())).unzip();
        sqlx::query(sql(format!(
            "insert into {} (template_id, role_id, scope_id) select $1, u.role_id, u.scope_id
             from unnest($2::uuid[], $3::uuid[]) as u(role_id, scope_id) on conflict do nothing",
            self.table("page_template_role")
        )))
        .bind(id.as_uuid())
        .bind(&role_uuids)
        .bind(&within)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let place_ids: Vec<uuid::Uuid> = places.iter().map(ScopeId::as_uuid).collect();
        sqlx::query(sql(format!(
            "insert into {} (template_id, scope_id) select $1, unnest($2::uuid[]) on conflict do nothing",
            self.table("page_template_place")
        )))
        .bind(id.as_uuid())
        .bind(&place_ids)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let groups = AudienceGroups {
            groups: spec.groups.clone(),
            group_sets: spec.group_sets.clone(),
            system_groups: spec.system_groups.clone(),
        };
        self.audiences.set_groups_in(&mut tx, id, owner, &groups).await?;
        sqlx::query(sql(format!(
            "update {} set version = version + 1, updated_at = now() where id = $1",
            self.table("page_template")
        )))
        .bind(id.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.record_in(
            &mut tx,
            "template",
            &stored.code,
            owner,
            principal(actor),
            (
                None,
                Some(json!({
                    "template": id,
                    "accounts": accounts.len(),
                    "roles": spec.roles,
                    "places": place_ids,
                    "groups": spec.groups,
                    "group_sets": spec.group_sets,
                    "system_groups": spec.system_groups,
                })),
            ),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.template(actor, id).await
    }

    /// Fails unless the targets of an audience are what a template may reach: roles given by grants, places that are
    /// categories or courses, and everything in the owner of the template.
    async fn check_targets_in(
        &self,
        conn: &mut PgConnection,
        owner: ScopeId,
        roles: &[(kampus_access::RoleId, ScopeId)],
        spec: &AudienceSpec,
    ) -> Result<()> {
        let role_ids: Vec<kampus_access::RoleId> = roles.iter().map(|(r, _)| *r).collect();
        if !self
            .access
            .implicit_roles_in(&mut *conn, &role_ids)
            .await?
            .is_empty()
        {
            return Err(audience("customise.audience_implicit", "roles", "implicit"));
        }
        let kinds = self.access.kinds_in(&mut *conn, &spec.places).await?;
        let places: BTreeSet<ScopeId> = spec.places.iter().copied().collect();
        if kinds.len() != places.len()
            || kinds
                .iter()
                .any(|(_, k)| !matches!(k, ScopeKind::Category | ScopeKind::Course))
        {
            return Err(audience("customise.audience_kind", "places", "kind"));
        }
        let mut inside: Vec<ScopeId> = places.iter().copied().collect();
        inside.extend(roles.iter().map(|(_, within)| *within));
        if !self.access.within_in(&mut *conn, owner, &inside).await?
            || !self
                .access
                .principals_within_in(&mut *conn, owner, &spec.accounts)
                .await?
        {
            return Err(audience("customise.audience_outside", "audiences", "scope"));
        }
        Ok(())
    }

    /// How many people, or pages, a template reaches, and how many of them have an arrangement of their own.
    ///
    /// # Errors
    ///
    /// Those of [`Customise::template`].
    pub async fn reach(&self, actor: &Actor, id: TemplateId) -> Result<Reach> {
        let stored = self.managed(actor, id).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let (reached, scopes) = self.reached_scopes_in(&mut conn, &stored).await?;
        let mut own = 0_u64;
        for chunk in scopes.chunks(CHUNK_LEN) {
            let ids: Vec<uuid::Uuid> = chunk.iter().map(ScopeId::as_uuid).collect();
            let found: i64 = sqlx::query_scalar(sql(format!(
                "select count(*) from {} where page_kind_code = $1 and scope_id = any($2)",
                self.table("layout")
            )))
            .bind(&stored.page_kind)
            .bind(&ids)
            .fetch_one(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            own += u64::try_from(found).unwrap_or(0);
        }
        drop(conn);
        Ok(Reach { reached, own })
    }

    /// Asks for the own arrangements of the pages a template reaches to be discarded, in the background.
    ///
    /// # Errors
    ///
    /// Those of [`Customise::template`].
    pub async fn apply_template(&self, actor: &Actor, id: TemplateId) -> Result<uuid::Uuid> {
        self.managed(actor, id).await?;
        let mut tx = self.db.begin().await?;
        let job = kampus_tasks::Tasks::new(self.db.clone())
            .enqueue_in(
                &mut tx,
                APPLY_JOB,
                &json!({ "template": id, "actor": principal(actor) }),
                None,
            )
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(job.as_uuid())
    }

    /// Discards, a chunk at a time, the own arrangements of the page kind of a template in the pages it reaches, and
    /// records it as one change; how many it discarded. A template that is gone discards nothing.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn run_apply(&self, id: TemplateId, actor: Option<uuid::Uuid>) -> Result<u64> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let stored = match self.summary_in(&mut conn, id).await {
            Ok(stored) => stored,
            Err(e) if e.kind() == kampus_common::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(e),
        };
        let (_, scopes) = self.reached_scopes_in(&mut conn, &stored).await?;
        drop(conn);
        let mut discarded = 0_u64;
        for chunk in scopes.chunks(CHUNK_LEN) {
            let ids: Vec<uuid::Uuid> = chunk.iter().map(ScopeId::as_uuid).collect();
            let mut tx = self.db.begin().await?;
            discarded += sqlx::query(sql(format!(
                "delete from {} where page_kind_code = $1 and scope_id = any($2)",
                self.table("layout")
            )))
            .bind(&stored.page_kind)
            .bind(&ids)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            tx.commit().await.map_err(kampus_db::classify)?;
        }
        let mut tx = self.db.begin().await?;
        self.record_in(
            &mut tx,
            "template",
            &stored.code,
            stored.scope,
            actor,
            (None, Some(json!({ "template": id, "applied": discarded }))),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(discarded)
    }

    /// How many people or pages a template reaches, and the scopes of their pages: of the people for a personal page,
    /// of the courses under its places for any other.
    async fn reached_scopes_in(
        &self,
        conn: &mut PgConnection,
        stored: &TemplateSummary,
    ) -> Result<(u64, Vec<ScopeId>)> {
        let places = self.places_in(conn, stored.id).await?;
        if !self.personal(&stored.page_kind) {
            let mut pages = BTreeSet::new();
            for place in places {
                let mut after = None;
                loop {
                    let found = self
                        .access
                        .descendants_in(conn, place, ScopeKind::Course, after, CHUNK)
                        .await?;
                    after = found.last().copied();
                    let done = found.len() < CHUNK_LEN;
                    pages.extend(found);
                    if done {
                        break;
                    }
                }
            }
            return Ok((
                u64::try_from(pages.len()).unwrap_or(u64::MAX),
                pages.into_iter().collect(),
            ));
        }
        let mut people: BTreeSet<PrincipalId> = sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select principal_id from {} where template_id = $1",
            self.table("page_template_account")
        )))
        .bind(stored.id.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .map(PrincipalId::from_uuid)
        .collect();
        let mut held: Vec<(Option<kampus_access::RoleId>, ScopeId)> = sqlx::query(sql(format!(
            "select role_id, scope_id from {} where template_id = $1",
            self.table("page_template_role")
        )))
        .bind(stored.id.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| {
            (
                Some(kampus_access::RoleId::from_uuid(r.get("role_id"))),
                ScopeId::from_uuid(r.get("scope_id")),
            )
        })
        .collect();
        held.extend(places.into_iter().map(|p| (None, p)));
        for (role, within) in held {
            let mut after = None;
            loop {
                let found = self.access.holders_in(conn, role, within, after, CHUNK).await?;
                after = found.last().copied();
                let done = found.len() < CHUNK_LEN;
                people.extend(found);
                if done {
                    break;
                }
            }
        }
        let mut after = None;
        loop {
            let found = self.audiences.people_in(conn, stored.id, after, CHUNK).await?;
            after = found.last().copied();
            let done = found.len() < CHUNK_LEN;
            people.extend(found);
            if done {
                break;
            }
        }
        let everyone: Vec<PrincipalId> = people.iter().copied().collect();
        let mut scopes = Vec::new();
        for chunk in everyone.chunks(CHUNK_LEN) {
            scopes.extend(self.owners.scopes_of_in(conn, chunk).await?);
        }
        Ok((u64::try_from(people.len()).unwrap_or(u64::MAX), scopes))
    }
}
