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

//! The configuration of the catalogue of a campus or a category: its facets, the fields of its cards and its orders.
//! For each list the nearest scope that sets one replaces those above it; only public custom fields of courses that
//! apply in the scope are used, and one that turns private later is left out when read.

use std::collections::BTreeMap;

use kampus_access::{Actor, PathScope, ScopeId, ScopeKind};
use kampus_common::{Error, FieldError, Result};
use kampus_customise::{Field, FieldId, FieldType, FieldVisibility};
use sqlx::{PgConnection, Row};

use crate::db::steps::SORT_ATTRIBUTES;
use crate::permissions::CATEGORY_MANAGE;
use crate::settings::customise::COURSE_KIND;
use crate::{
    CatalogueConfig, CatalogueConfigFields, CatalogueEntry, ConfiguredEntry, ConfiguredList, Courses, sql,
};

/// The own attributes a catalogue counts as facets.
pub const FACET_ATTRIBUTES: &[&str] = &["category", "state", "language"];

/// The own attributes a card shows.
pub const CARD_ATTRIBUTES: &[&str] = &["code", "starts", "ends", "language"];

/// The facets of a catalogue no scope configures.
const DEFAULT_FACETS: &[&str] = &["category", "state"];

/// The orders of a catalogue no scope configures, the first the default.
const DEFAULT_SORTS: &[&str] = &["name", "starts", "code"];

/// The most entries of one list.
const MAX_ENTRIES: usize = 50;

/// What a list of the catalogue is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Usage {
    /// Facets.
    Facet,
    /// Fields of a card.
    Card,
    /// Orders.
    Sort,
}

impl Usage {
    /// Every usage.
    const ALL: [Self; 3] = [Self::Facet, Self::Card, Self::Sort];

    /// The usage as stored.
    const fn as_str(self) -> &'static str {
        match self {
            Self::Facet => "facet",
            Self::Card => "card",
            Self::Sort => "sort",
        }
    }

    /// The name of its list in a body.
    const fn list(self) -> &'static str {
        match self {
            Self::Facet => "facets",
            Self::Card => "card",
            Self::Sort => "sorts",
        }
    }

    /// The own attributes it takes.
    const fn attributes(self) -> &'static [&'static str] {
        match self {
            Self::Facet => FACET_ATTRIBUTES,
            Self::Card => CARD_ATTRIBUTES,
            Self::Sort => SORT_ATTRIBUTES,
        }
    }

    /// Whether a type of custom field serves it.
    const fn takes(self, field_type: FieldType) -> bool {
        match self {
            Self::Facet => matches!(
                field_type,
                FieldType::Choice | FieldType::Choices | FieldType::Boolean
            ),
            Self::Card => !matches!(field_type, FieldType::Account),
            Self::Sort => matches!(field_type, FieldType::Integer | FieldType::Date | FieldType::Text),
        }
    }
}

/// The code of a custom field in the catalogue, as its parameter and its entries name it.
pub(crate) fn field_code(field: &Field) -> String {
    format!("field.{}", field.code)
}

/// An entry as the catalogue uses it, when it still serves its usage among the fields that apply.
fn configured(usage: Usage, entry: CatalogueEntry, fields: &[Field]) -> Option<ConfiguredEntry> {
    match (&entry.field, &entry.attribute) {
        (Some(id), None) => {
            let field = fields.iter().find(|f| {
                f.id == *id && f.visibility == FieldVisibility::Public && usage.takes(f.field_type)
            })?;
            Some(ConfiguredEntry {
                code: field_code(field),
                label: field.name.clone(),
                entry,
            })
        }
        (None, Some(attribute)) if usage.attributes().contains(&attribute.as_str()) => {
            Some(ConfiguredEntry {
                code: attribute.clone(),
                label: attribute.clone(),
                entry,
            })
        }
        _ => None,
    }
}

/// The entries of a default list.
fn defaults(usage: Usage) -> Vec<ConfiguredEntry> {
    let codes: &[&str] = match usage {
        Usage::Facet => DEFAULT_FACETS,
        Usage::Card => &[],
        Usage::Sort => DEFAULT_SORTS,
    };
    codes
        .iter()
        .map(|code| ConfiguredEntry {
            code: (*code).to_owned(),
            label: (*code).to_owned(),
            entry: CatalogueEntry {
                field: None,
                attribute: Some((*code).to_owned()),
                descending: false,
            },
        })
        .collect()
}

/// The problems of the entries of one list, every one at once.
fn problems_of(usage: Usage, entries: &[CatalogueEntry], fields: &[Field], problems: &mut Vec<FieldError>) {
    if entries.len() > MAX_ENTRIES {
        problems.push(FieldError::new(usage.list(), "length"));
    }
    let mut seen: Vec<String> = Vec::new();
    for (position, entry) in entries.iter().enumerate() {
        let at = format!("{}.{position}", usage.list());
        let reason = match (&entry.field, &entry.attribute) {
            (Some(id), None) => match fields.iter().find(|f| f.id == *id) {
                None => Some("scope"),
                Some(field) if field.visibility != FieldVisibility::Public => Some("private"),
                Some(field) if !usage.takes(field.field_type) => Some("type"),
                Some(_) => None,
            },
            (None, Some(attribute)) if !usage.attributes().contains(&attribute.as_str()) => Some("attribute"),
            (None, Some(_)) => None,
            _ => Some("one_of"),
        };
        if let Some(reason) = reason {
            problems.push(FieldError::new(at, reason));
            continue;
        }
        let key = entry
            .field
            .map_or_else(|| entry.attribute.clone().unwrap_or_default(), |f| f.to_string());
        if seen.contains(&key) {
            problems.push(FieldError::new(at, "repeated"));
        }
        seen.push(key);
    }
}

impl Courses {
    /// The configuration of the catalogue as it applies in a campus or a category, with where each list comes from.
    /// Needs `courses.category.manage` there.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` (`courses.catalogue_scope`) for a scope that is
    /// neither a campus nor a category, `not_found` for an unknown scope.
    pub async fn catalogue_config(&self, actor: &Actor, scope: ScopeId) -> Result<CatalogueConfig> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.require_catalogue_scope_in(&mut conn, scope).await?;
        self.access
            .require_in(&mut conn, actor, CATEGORY_MANAGE, scope)
            .await?;
        let path = self.access.path(&mut conn, scope).await?;
        let fields = self.course_fields_in(&mut conn, scope).await?;
        self.resolved_config_in(&mut conn, &path, &fields).await
    }

    /// Replaces the lists a campus or a category sets for its catalogue; a list left empty is the one of the scopes
    /// above. Needs `courses.category.manage` there.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` (`courses.catalogue_field`) for a custom field that
    /// does not apply in the scope, is private or of a type the list does not take, an attribute the list does not
    /// take, or an entry repeated; (`courses.catalogue_scope`) for a scope that is neither a campus nor a category.
    pub async fn set_catalogue_config(
        &self,
        actor: &Actor,
        scope: ScopeId,
        config: CatalogueConfigFields,
    ) -> Result<CatalogueConfig> {
        let mut tx = self.db.begin().await?;
        self.require_catalogue_scope_in(&mut tx, scope).await?;
        self.access
            .require_in(&mut tx, actor, CATEGORY_MANAGE, scope)
            .await?;
        let fields = self.course_fields_in(&mut tx, scope).await?;
        let lists = [
            (Usage::Facet, &config.facets),
            (Usage::Card, &config.card),
            (Usage::Sort, &config.sorts),
        ];
        let mut problems = Vec::new();
        for (usage, entries) in lists {
            problems_of(usage, entries, &fields, &mut problems);
        }
        if !problems.is_empty() {
            return Err(Error::validation("courses.catalogue_field", problems));
        }
        self.clear_config_in(&mut tx, scope).await?;
        let (mut ids, mut usages, mut field_ids, mut attributes, mut descending, mut positions) = (
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        for (usage, entries) in lists {
            for (position, entry) in (0_i32..).zip(entries.iter()) {
                ids.push(uuid::Uuid::now_v7());
                usages.push(usage.as_str());
                field_ids.push(entry.field.map(|f| f.as_uuid()));
                attributes.push(entry.attribute.clone());
                descending.push(entry.descending);
                positions.push(position);
            }
        }
        // One statement for every entry of the three lists.
        sqlx::query(sql(format!(
            "insert into {} (id, scope_id, usage, field_id, attribute, descending, position)
             select v.id, $1, v.usage, v.field_id, v.attribute, v.descending, v.position
             from unnest($2::uuid[], $3::text[], $4::uuid[], $5::text[], $6::boolean[], $7::integer[])
                 as v(id, usage, field_id, attribute, descending, position)",
            self.table("catalogue_field")
        )))
        .bind(scope.as_uuid())
        .bind(&ids)
        .bind(&usages)
        .bind(&field_ids)
        .bind(&attributes)
        .bind(&descending)
        .bind(&positions)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let path = self.access.path(&mut tx, scope).await?;
        let resolved = self.resolved_config_in(&mut tx, &path, &fields).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(resolved)
    }

    /// Removes the lists a campus or a category sets for its catalogue, which then takes those of the scopes above.
    /// Needs `courses.category.manage` there.
    ///
    /// # Errors
    ///
    /// As [`Courses::catalogue_config`].
    pub async fn reset_catalogue_config(&self, actor: &Actor, scope: ScopeId) -> Result<CatalogueConfig> {
        let mut tx = self.db.begin().await?;
        self.require_catalogue_scope_in(&mut tx, scope).await?;
        self.access
            .require_in(&mut tx, actor, CATEGORY_MANAGE, scope)
            .await?;
        self.clear_config_in(&mut tx, scope).await?;
        let path = self.access.path(&mut tx, scope).await?;
        let fields = self.course_fields_in(&mut tx, scope).await?;
        let resolved = self.resolved_config_in(&mut tx, &path, &fields).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(resolved)
    }

    /// The custom fields of courses that apply in a scope, public and private; none without customisation.
    pub(crate) async fn course_fields_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
    ) -> Result<Vec<Field>> {
        match &self.customise {
            Some(customise) => customise.fields_for_in(conn, COURSE_KIND, scope).await,
            None => Ok(Vec::new()),
        }
    }

    /// The configuration that applies along a path, nearest first, among the fields that apply at its start.
    pub(crate) async fn resolved_config_in(
        &self,
        conn: &mut PgConnection,
        path: &[PathScope],
        fields: &[Field],
    ) -> Result<CatalogueConfig> {
        let ids: Vec<uuid::Uuid> = path.iter().map(|s| s.id.as_uuid()).collect();
        let rows = sqlx::query(sql(format!(
            "select scope_id, usage, field_id, attribute, descending from {} where scope_id = any($1)
             order by position, id",
            self.table("catalogue_field")
        )))
        .bind(&ids)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let depth: BTreeMap<uuid::Uuid, i32> = path.iter().map(|s| (s.id.as_uuid(), s.depth)).collect();
        let mut lists = Vec::with_capacity(3);
        for usage in Usage::ALL {
            let nearest = rows
                .iter()
                .filter(|r| r.get::<String, _>("usage") == usage.as_str())
                .filter_map(|r| depth.get(&r.get::<uuid::Uuid, _>("scope_id")).copied())
                .min();
            let list = match nearest {
                Some(at) => {
                    let scope = path.iter().find(|s| s.depth == at).map(|s| s.id);
                    let entries = rows
                        .iter()
                        .filter(|r| r.get::<String, _>("usage") == usage.as_str())
                        .filter(|r| depth.get(&r.get::<uuid::Uuid, _>("scope_id")) == Some(&at))
                        .filter_map(|r| {
                            let entry = CatalogueEntry {
                                field: r.get::<Option<uuid::Uuid>, _>("field_id").map(FieldId::from_uuid),
                                attribute: r.get("attribute"),
                                descending: r.get("descending"),
                            };
                            configured(usage, entry, fields)
                        })
                        .collect();
                    ConfiguredList { entries, from: scope }
                }
                None => ConfiguredList {
                    entries: defaults(usage),
                    from: None,
                },
            };
            lists.push(list);
        }
        let mut lists = lists.into_iter();
        let mut next = || {
            lists.next().unwrap_or(ConfiguredList {
                entries: Vec::new(),
                from: None,
            })
        };
        Ok(CatalogueConfig {
            facets: next(),
            card: next(),
            sorts: next(),
        })
    }

    /// Removes what a scope sets for its catalogue.
    async fn clear_config_in(&self, conn: &mut PgConnection, scope: ScopeId) -> Result<()> {
        sqlx::query(sql(format!(
            "delete from {} where scope_id = $1",
            self.table("catalogue_field")
        )))
        .bind(scope.as_uuid())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Fails unless a scope is a campus or a category, the scopes a catalogue belongs to.
    pub(crate) async fn require_catalogue_scope_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
    ) -> Result<()> {
        match self.access.kinds_in(conn, &[scope]).await?.first() {
            Some((_, ScopeKind::Campus | ScopeKind::Category)) => Ok(()),
            Some(_) => Err(Error::validation(
                "courses.catalogue_scope",
                vec![FieldError::new("scope", "kind")],
            )),
            None => Err(Error::not_found("access.scope_not_found")),
        }
    }
}
