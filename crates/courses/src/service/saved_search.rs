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

//! Saved searches: named queries of the catalogue a campus or a category offers, in an explicit order. They keep
//! their categories and choices as references, so deleting a category or a choice takes it out of them; a page that
//! names a saved search that is gone shows the whole catalogue.

use std::collections::{BTreeMap, BTreeSet};

use kampus_access::{Actor, PathScope, ScopeId, ScopeKind};
use kampus_common::{Error, FieldError, Result};
use kampus_customise::{ChoiceId, Field, FieldChoice, FieldId, FieldType, FieldVisibility};
use serde_json::json;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::catalogue_config::field_code;
use super::{check_version, taken};
use crate::db::steps::{CATALOGUE_VIEWS, STATES};
use crate::permissions::CATEGORY_MANAGE;
use crate::{CategoryId, CourseState, Courses, SavedSearch, SavedSearchFields, SavedSearchId, sql};

/// The longest code and name of a saved search.
const MAX_TEXT: usize = 200;

/// The longest text a saved search searches.
const MAX_SEARCH: usize = 500;

/// The most categories or choices a saved search keeps.
const MAX_REFERENCES: usize = 200;

/// The most saved searches of one scope.
const MAX_SEARCHES: i64 = 100;

/// The largest size of page.
const MAX_SIZE: u32 = 500;

/// The columns of a saved search, with its categories and choices.
const COLUMNS: &str = "s.id, s.scope_id, s.code, s.labels, s.q, s.states, s.sort_field_id, s.sort_attribute, s.descending, \
    s.\"view\", s.\"size\", s.position, s.version";

/// A saved search as stored, before its references are named.
pub(crate) struct Stored {
    /// The saved search.
    id: SavedSearchId,
    /// Its scope.
    scope: ScopeId,
    /// Its code.
    pub(crate) code: String,
    /// Its names.
    pub(crate) labels: BTreeMap<String, String>,
    /// Its text.
    q: String,
    /// Its states.
    states: Vec<String>,
    /// The field it orders by.
    sort_field: Option<FieldId>,
    /// The attribute it orders by.
    sort_attribute: Option<String>,
    /// Whether the order goes the other way.
    descending: bool,
    /// Its layout.
    view: Option<String>,
    /// Its size of page.
    size: Option<u32>,
    /// Its place.
    position: u32,
    /// Its version.
    version: i32,
    /// Its categories.
    categories: Vec<CategoryId>,
    /// Its choices.
    choices: Vec<ChoiceId>,
}

/// A saved search from its row.
fn stored(row: &PgRow) -> Stored {
    Stored {
        id: SavedSearchId::from_uuid(row.get("id")),
        scope: ScopeId::from_uuid(row.get("scope_id")),
        code: row.get("code"),
        labels: serde_json::from_value(row.get("labels")).unwrap_or_default(),
        q: row.get("q"),
        states: row.get::<Option<Vec<String>>, _>("states").unwrap_or_default(),
        sort_field: row
            .get::<Option<uuid::Uuid>, _>("sort_field_id")
            .map(FieldId::from_uuid),
        sort_attribute: row.get("sort_attribute"),
        descending: row.get("descending"),
        view: row.get("view"),
        size: row
            .get::<Option<i32>, _>("size")
            .and_then(|s| u32::try_from(s).ok()),
        position: u32::try_from(row.get::<i32, _>("position")).unwrap_or(0),
        version: row.get("version"),
        categories: row
            .get::<Vec<uuid::Uuid>, _>("categories")
            .into_iter()
            .map(CategoryId::from_uuid)
            .collect(),
        choices: row
            .get::<Vec<uuid::Uuid>, _>("choices")
            .into_iter()
            .map(ChoiceId::from_uuid)
            .collect(),
    }
}

/// What a saved search keeps, checked.
struct Checked {
    /// Its code.
    code: String,
    /// Its names, trimmed.
    labels: serde_json::Value,
    /// Its text.
    q: String,
    /// Its categories.
    categories: Vec<uuid::Uuid>,
    /// Its choices.
    choices: Vec<uuid::Uuid>,
    /// Its states, when it narrows to some.
    states: Option<Vec<String>>,
    /// The field it orders by.
    sort_field: Option<uuid::Uuid>,
    /// The attribute it orders by.
    sort_attribute: Option<String>,
    /// Its layout.
    view: Option<String>,
    /// Its size of page.
    size: Option<i32>,
}

/// The problems of the code and the names of a saved search.
fn naming_problems(code: &str, labels: &BTreeMap<String, String>, problems: &mut Vec<FieldError>) {
    let is_code = !code.is_empty()
        && code.len() <= MAX_TEXT
        && code
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !is_code {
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
}

/// The name of a saved search in a language: its own, the one of the language without its region, or the first.
pub(crate) fn label_in(labels: &BTreeMap<String, String>, locale: Option<&str>) -> String {
    let base = locale.map(|l| l.split('-').next().unwrap_or(l));
    locale
        .and_then(|l| labels.get(l))
        .or_else(|| base.and_then(|b| labels.get(b)))
        .or_else(|| labels.values().next())
        .cloned()
        .unwrap_or_default()
}

/// A saved search as read, its references named: the choices by their fields' codes, its order by its code.
pub(crate) fn named(stored: Stored, fields: &[Field], choices: &[FieldChoice]) -> SavedSearch {
    let mut by_field: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in &stored.choices {
        let Some(choice) = choices.iter().find(|c| c.id == *id) else {
            continue;
        };
        if let Some(field) = choice_fields(fields).find(|f| f.id == choice.field) {
            by_field
                .entry(field.code.clone())
                .or_default()
                .push(choice.code.clone());
        }
    }
    let sort = stored.sort_attribute.clone().or_else(|| {
        stored
            .sort_field
            .and_then(|id| fields.iter().find(|f| f.id == id))
            .map(field_code)
    });
    SavedSearch {
        id: stored.id,
        scope: stored.scope,
        code: stored.code,
        labels: stored.labels,
        q: stored.q,
        categories: stored.categories,
        fields: by_field,
        states: stored
            .states
            .iter()
            .filter_map(|s| s.parse::<CourseState>().ok())
            .collect(),
        sort,
        descending: stored.descending,
        view: stored.view,
        size: stored.size,
        position: stored.position,
        version: stored.version,
    }
}

/// The choice fields a saved search may narrow to: public fields of one or several choices.
fn choice_fields(fields: &[Field]) -> impl Iterator<Item = &Field> {
    fields.iter().filter(|f| {
        f.visibility == FieldVisibility::Public
            && matches!(f.field_type, FieldType::Choice | FieldType::Choices)
    })
}

impl Courses {
    /// The saved searches a campus or a category offers, those of the scopes above it first, each in its order.
    /// Whoever sees the catalogue reads them.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope or a category the actor does not see, `validation`
    /// (`courses.catalogue_scope`) for a scope that is neither a campus nor a category.
    pub async fn saved_searches(&self, actor: &Actor, scope: ScopeId) -> Result<Vec<SavedSearch>> {
        if !self.sees(actor, scope).await? {
            return Err(Error::not_found("courses.category_not_found"));
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.require_catalogue_scope_in(&mut conn, scope).await?;
        let path = self.access.path(&mut conn, scope).await?;
        let fields = self.course_fields_in(&mut conn, scope).await?;
        self.searches_in(&mut conn, &path, &fields).await
    }

    /// A saved search.
    ///
    /// # Errors
    ///
    /// `not_found` (`courses.saved_search_not_found`) for an unknown saved search.
    pub async fn saved_search(&self, id: SavedSearchId) -> Result<SavedSearch> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let found = self.stored_search_in(&mut conn, id, false).await?;
        let fields = self.course_fields_in(&mut conn, found.scope).await?;
        let choices = self.field_choices_in(&mut conn, &fields).await?;
        Ok(named(found, &fields, &choices))
    }

    /// Adds a saved search to a campus or a category, after its others. Needs `courses.category.manage` there.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` (`courses.saved_search_invalid`) for what does not
    /// fit, `conflict` (`courses.saved_search_taken`) for a code its scope has, (`courses.saved_search_limit`) past
    /// one hundred in a scope.
    pub async fn create_saved_search(
        &self,
        actor: &Actor,
        scope: ScopeId,
        fields: SavedSearchFields,
    ) -> Result<SavedSearch> {
        let mut tx = self.db.begin().await?;
        self.require_catalogue_scope_in(&mut tx, scope).await?;
        self.access
            .require_in(&mut tx, actor, CATEGORY_MANAGE, scope)
            .await?;
        let checked = self.checked_search_in(&mut tx, scope, &fields).await?;
        let row = sqlx::query(sql(format!(
            "select count(*) as n, coalesce(max(position) + 1, 0) as next from {} where scope_id = $1",
            self.table("saved_search")
        )))
        .bind(scope.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if row.get::<i64, _>("n") >= MAX_SEARCHES {
            return Err(Error::conflict("courses.saved_search_limit"));
        }
        let id = SavedSearchId::generate();
        sqlx::query(sql(format!(
            "insert into {} (id, scope_id, code, labels, q, states, sort_field_id, sort_attribute, descending, \"view\",
             \"size\", position, created_by) values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
            self.table("saved_search")
        )))
        .bind(id.as_uuid())
        .bind(scope.as_uuid())
        .bind(&checked.code)
        .bind(&checked.labels)
        .bind(&checked.q)
        .bind(&checked.states)
        .bind(checked.sort_field)
        .bind(&checked.sort_attribute)
        .bind(fields.descending)
        .bind(&checked.view)
        .bind(checked.size)
        .bind(row.get::<i32, _>("next"))
        .bind(principal(actor))
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)
        .map_err(taken("courses.saved_search_taken"))?;
        self.write_references_in(&mut tx, id, &checked).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.saved_search(id).await
    }

    /// Replaces a saved search; `expected_version` is the version read (`If-Match`). Needs
    /// `courses.category.manage` in its scope.
    ///
    /// # Errors
    ///
    /// As [`Courses::create_saved_search`], and `precondition_failed` when it changed since it was read.
    pub async fn update_saved_search(
        &self,
        actor: &Actor,
        id: SavedSearchId,
        fields: SavedSearchFields,
        expected_version: Option<i32>,
    ) -> Result<SavedSearch> {
        let mut tx = self.db.begin().await?;
        let found = self.stored_search_in(&mut tx, id, true).await?;
        self.access
            .require_in(&mut tx, actor, CATEGORY_MANAGE, found.scope)
            .await?;
        check_version(expected_version, found.version, "courses.saved_search_changed")?;
        let checked = self.checked_search_in(&mut tx, found.scope, &fields).await?;
        sqlx::query(sql(format!(
            "update {} set code = $2, labels = $3, q = $4, states = $5, sort_field_id = $6, sort_attribute = $7,
             descending = $8, \"view\" = $9, \"size\" = $10, version = version + 1, updated_at = now() where id = $1",
            self.table("saved_search")
        )))
        .bind(id.as_uuid())
        .bind(&checked.code)
        .bind(&checked.labels)
        .bind(&checked.q)
        .bind(&checked.states)
        .bind(checked.sort_field)
        .bind(&checked.sort_attribute)
        .bind(fields.descending)
        .bind(&checked.view)
        .bind(checked.size)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)
        .map_err(taken("courses.saved_search_taken"))?;
        for table in ["saved_search_category", "saved_search_choice"] {
            sqlx::query(sql(format!(
                "delete from {} where search_id = $1",
                self.table(table)
            )))
            .bind(id.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        self.write_references_in(&mut tx, id, &checked).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.saved_search(id).await
    }

    /// Deletes a saved search; `expected_version` is the version read (`If-Match`). Needs `courses.category.manage`
    /// in its scope.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown saved search, `permission_denied` without the permission, `precondition_failed`
    /// when it changed since it was read.
    pub async fn delete_saved_search(
        &self,
        actor: &Actor,
        id: SavedSearchId,
        expected_version: Option<i32>,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let found = self.stored_search_in(&mut tx, id, true).await?;
        self.access
            .require_in(&mut tx, actor, CATEGORY_MANAGE, found.scope)
            .await?;
        check_version(expected_version, found.version, "courses.saved_search_changed")?;
        sqlx::query(sql(format!(
            "delete from {} where id = $1",
            self.table("saved_search")
        )))
        .bind(id.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Puts the saved searches of a campus or a category in a new order, given whole. Needs
    /// `courses.category.manage` there.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` (`courses.saved_search_order`) unless the order
    /// names every saved search of the scope once.
    pub async fn order_saved_searches(
        &self,
        actor: &Actor,
        scope: ScopeId,
        order: &[SavedSearchId],
    ) -> Result<Vec<SavedSearch>> {
        let mut tx = self.db.begin().await?;
        self.require_catalogue_scope_in(&mut tx, scope).await?;
        self.access
            .require_in(&mut tx, actor, CATEGORY_MANAGE, scope)
            .await?;
        let stored: BTreeSet<uuid::Uuid> = sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select id from {} where scope_id = $1 for update",
            self.table("saved_search")
        )))
        .bind(scope.as_uuid())
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .collect();
        let given: Vec<uuid::Uuid> = order.iter().map(SavedSearchId::as_uuid).collect();
        let distinct: BTreeSet<uuid::Uuid> = given.iter().copied().collect();
        if distinct.len() != given.len() || distinct != stored {
            return Err(Error::validation(
                "courses.saved_search_order",
                vec![FieldError::new("searches", "all")],
            ));
        }
        let positions: Vec<i32> = (0..).take(given.len()).collect();
        // One statement for the whole order, which is written at once so no two saved searches share a place.
        sqlx::query(sql(format!(
            "update {} s set position = v.position, version = s.version + 1
             from unnest($1::uuid[], $2::integer[]) as v(id, position) where s.id = v.id",
            self.table("saved_search")
        )))
        .bind(&given)
        .bind(&positions)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let path = self.access.path(&mut tx, scope).await?;
        let fields = self.course_fields_in(&mut tx, scope).await?;
        let searches = self.searches_in(&mut tx, &path, &fields).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(searches)
    }

    /// The saved searches along a path, from the top scope down, each scope's in its order, named among the fields
    /// that apply at the start of the path.
    pub(crate) async fn searches_in(
        &self,
        conn: &mut PgConnection,
        path: &[PathScope],
        fields: &[Field],
    ) -> Result<Vec<SavedSearch>> {
        let stored = self.stored_searches_in(conn, path).await?;
        let choices = self.field_choices_in(conn, fields).await?;
        Ok(stored.into_iter().map(|s| named(s, fields, &choices)).collect())
    }

    /// The saved searches along a path as stored, from the top scope down, each scope's in its order.
    pub(crate) async fn stored_searches_in(
        &self,
        conn: &mut PgConnection,
        path: &[PathScope],
    ) -> Result<Vec<Stored>> {
        let ids: Vec<uuid::Uuid> = path.iter().map(|s| s.id.as_uuid()).collect();
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS},
             array(select c.category_id from {categories} c where c.search_id = s.id order by c.category_id) as categories,
             array(select c.choice_id from {choices} c where c.search_id = s.id order by c.choice_id) as choices
             from {searches} s where s.scope_id = any($1) order by s.position, s.id",
            categories = self.table("saved_search_category"),
            choices = self.table("saved_search_choice"),
            searches = self.table("saved_search")
        )))
        .bind(&ids)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let depth: BTreeMap<uuid::Uuid, i32> = path.iter().map(|s| (s.id.as_uuid(), s.depth)).collect();
        let mut found: Vec<Stored> = rows.iter().map(stored).collect();
        found.sort_by_key(|s| {
            (
                std::cmp::Reverse(depth.get(&s.scope.as_uuid()).copied().unwrap_or(0)),
                s.position,
            )
        });
        Ok(found)
    }

    /// The choices of the fields a saved search may narrow to, with their identities.
    pub(crate) async fn field_choices_in(
        &self,
        conn: &mut PgConnection,
        fields: &[Field],
    ) -> Result<Vec<FieldChoice>> {
        let ids: Vec<FieldId> = choice_fields(fields).map(|f| f.id).collect();
        match &self.customise {
            Some(customise) if !ids.is_empty() => customise.choices_in(conn, &ids).await,
            _ => Ok(Vec::new()),
        }
    }

    /// Reads a saved search as stored, locked for a change when `lock`.
    async fn stored_search_in(
        &self,
        conn: &mut PgConnection,
        id: SavedSearchId,
        lock: bool,
    ) -> Result<Stored> {
        let lock = if lock { " for update of s" } else { "" };
        let row = sqlx::query(sql(format!(
            "select {COLUMNS},
             array(select c.category_id from {categories} c where c.search_id = s.id order by c.category_id) as categories,
             array(select c.choice_id from {choices} c where c.search_id = s.id order by c.choice_id) as choices
             from {searches} s where s.id = $1{lock}",
            categories = self.table("saved_search_category"),
            choices = self.table("saved_search_choice"),
            searches = self.table("saved_search")
        )))
        .bind(id.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("courses.saved_search_not_found"))?;
        Ok(stored(&row))
    }

    /// Checks what a saved search keeps against its scope: categories of its campus and inside it, choices of public
    /// choice fields that apply there, and an order its catalogue offers.
    async fn checked_search_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        fields: &SavedSearchFields,
    ) -> Result<Checked> {
        let mut problems = Vec::new();
        let code = fields.code.trim().to_owned();
        naming_problems(&code, &fields.labels, &mut problems);
        if fields.q.chars().count() > MAX_SEARCH {
            problems.push(FieldError::new("q", "length"));
        }
        if fields.categories.len() > MAX_REFERENCES
            || fields.fields.values().map(Vec::len).sum::<usize>() > MAX_REFERENCES
        {
            problems.push(FieldError::new("categories", "length"));
        }
        if fields
            .view
            .as_deref()
            .is_some_and(|v| !CATALOGUE_VIEWS.contains(&v))
        {
            problems.push(FieldError::new("view", "one_of"));
        }
        if fields.size.is_some_and(|s| s == 0 || s > MAX_SIZE) {
            problems.push(FieldError::new("size", "range"));
        }
        let path = self.access.path(conn, scope).await?;
        let campus = path
            .iter()
            .find(|s| s.kind == ScopeKind::Campus)
            .map(|s| s.id)
            .ok_or_else(|| Error::not_found("access.scope_not_found"))?;
        let categories = self
            .checked_categories_in(conn, campus, scope, &fields.categories, &mut problems)
            .await?;
        let applying = self.course_fields_in(conn, scope).await?;
        let choices = self.field_choices_in(conn, &applying).await?;
        let mut choice_ids = Vec::new();
        for (field_code, codes) in &fields.fields {
            let Some(field) = choice_fields(&applying).find(|f| f.code == *field_code) else {
                problems.push(FieldError::new(format!("fields.{field_code}"), "field"));
                continue;
            };
            for code in codes {
                match choices.iter().find(|c| c.field == field.id && c.code == *code) {
                    Some(choice) => choice_ids.push(choice.id.as_uuid()),
                    None => problems.push(FieldError::new(format!("fields.{field_code}"), "choice")),
                }
            }
        }
        choice_ids.sort_unstable();
        choice_ids.dedup();
        let (mut sort_field, mut sort_attribute) = (None, None);
        if let Some(sort) = &fields.sort {
            let config = self.resolved_config_in(conn, &path, &applying).await?;
            match config.sorts.entries.iter().find(|e| e.code == *sort) {
                Some(entry) => {
                    sort_field = entry.entry.field.map(|f| f.as_uuid());
                    sort_attribute.clone_from(&entry.entry.attribute);
                }
                None => problems.push(FieldError::new("sort", "one_of")),
            }
        }
        if !problems.is_empty() {
            return Err(Error::validation("courses.saved_search_invalid", problems));
        }
        let mut states: Vec<String> = fields.states.iter().map(|s| s.as_str().to_owned()).collect();
        states.sort_by_key(|s| STATES.iter().position(|k| k == s));
        states.dedup();
        Ok(Checked {
            code,
            labels: json!(
                fields
                    .labels
                    .iter()
                    .map(|(language, text)| (language.clone(), text.trim().to_owned()))
                    .collect::<BTreeMap<_, _>>()
            ),
            q: fields.q.trim().to_owned(),
            categories,
            choices: choice_ids,
            states: Some(states).filter(|s| !s.is_empty()),
            sort_field,
            sort_attribute,
            view: fields.view.clone(),
            size: fields.size.and_then(|s| i32::try_from(s).ok()),
        })
    }

    /// The categories a saved search keeps: each of its campus and, for a category's, inside it.
    async fn checked_categories_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        scope: ScopeId,
        categories: &[CategoryId],
        problems: &mut Vec<FieldError>,
    ) -> Result<Vec<uuid::Uuid>> {
        let mut ids: Vec<uuid::Uuid> = categories.iter().map(CategoryId::as_uuid).collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.is_empty() {
            return Ok(ids);
        }
        let scopes: Vec<ScopeId> = sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select scope_id from {} where id = any($1) and campus_id = $2",
            self.table("category")
        )))
        .bind(&ids)
        .bind(campus.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .map(ScopeId::from_uuid)
        .collect();
        if scopes.len() != ids.len() || !self.access.within_in(conn, scope, &scopes).await? {
            problems.push(FieldError::new("categories", "scope"));
        }
        Ok(ids)
    }

    /// Writes the categories and choices of a saved search.
    async fn write_references_in(
        &self,
        conn: &mut PgConnection,
        id: SavedSearchId,
        checked: &Checked,
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {} (search_id, category_id) select $1, unnest($2::uuid[])",
            self.table("saved_search_category")
        )))
        .bind(id.as_uuid())
        .bind(&checked.categories)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (search_id, choice_id) select $1, unnest($2::uuid[])",
            self.table("saved_search_choice")
        )))
        .bind(id.as_uuid())
        .bind(&checked.choices)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}

/// The account of an actor that writes a saved search, for its record.
const fn principal(actor: &Actor) -> Option<uuid::Uuid> {
    match actor {
        Actor::Principal(p) => Some(p.as_uuid()),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}
