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

//! Importing: a package is validated against the declarations, locks and permissions of the scope it goes
//! into, its differences with what the scope sets are kept for review, and applying it writes everything
//! in one transaction, recorded as one change. An import adds and changes; it never removes.

use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, Result, Timestamp};
use kampus_module::Gender;
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};

use super::export::checksum;
use super::menu::flatten;
use super::principal;
use super::theme::checked;
use crate::model::package::{Difference, Import, ImportId, Package, PackageField, PackageFile, PackageKind};
use crate::permissions::PACKAGE_MANAGE;
use crate::{Customise, FieldVisibility, sql};

/// Every kind a package holds, in the order they are compared and applied.
pub(super) const KINDS: &[PackageKind] = &[
    PackageKind::Terms,
    PackageKind::Flags,
    PackageKind::Fields,
    PackageKind::Layouts,
    PackageKind::Menus,
    PackageKind::Theme,
    PackageKind::Rules,
];

/// Each item of a kind of a package with its key, as JSON.
pub(super) fn items(package: &Package, kind: PackageKind) -> Vec<(String, Value)> {
    let keyed = |key: String, value: Value| (key, value);
    match kind {
        PackageKind::Terms => package
            .terms
            .iter()
            .map(|t| keyed(format!("{}/{}", t.code, t.language), json!(t)))
            .collect(),
        PackageKind::Flags => package
            .flags
            .iter()
            .map(|f| keyed(f.code.clone(), json!(f)))
            .collect(),
        PackageKind::Fields => package
            .fields
            .iter()
            .map(|f| keyed(format!("{}/{}", f.kind, f.spec.code), json!(f)))
            .collect(),
        PackageKind::Layouts => package
            .layouts
            .iter()
            .map(|l| keyed(l.page_kind.clone(), json!(l)))
            .collect(),
        PackageKind::Menus => package
            .menus
            .iter()
            .map(|m| keyed(m.kind.clone(), json!(m)))
            .collect(),
        PackageKind::Theme => package
            .theme
            .iter()
            .map(|t| keyed("theme".to_owned(), json!(t)))
            .collect(),
        PackageKind::Rules => package
            .rules
            .iter()
            .map(|r| keyed(r.name.trim().to_owned(), json!(r)))
            .collect(),
    }
}

/// What a package adds or changes against what a scope sets.
fn differences(package: &Package, current: &Package) -> Vec<Difference> {
    let mut found = Vec::new();
    for kind in KINDS {
        let now = items(current, *kind);
        for (key, after) in items(package, *kind) {
            let before = now.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone());
            if before.as_ref() != Some(&after) {
                found.push(Difference {
                    kind: *kind,
                    key,
                    before,
                    after,
                });
            }
        }
    }
    found
}

impl Customise {
    /// Reads a package for a scope: validates it against what the scope may set and keeps it with its
    /// differences, to be applied later; needs `customise.package.manage` and the permission of every kind
    /// it holds there. What needs something the installation does not have is left out, and told.
    ///
    /// # Errors
    ///
    /// `permission_denied` without a permission, `validation` (`customise.package_invalid`) naming every
    /// item that does not fit or is locked above, where the file has it.
    pub async fn preview_import(
        &self,
        actor: &Actor,
        scope: ScopeId,
        file: impl Into<PackageFile>,
    ) -> Result<Import> {
        let file = file.into();
        self.access.require(actor, PACKAGE_MANAGE, scope).await?;
        let written = checksum(&file.package);
        let parts = self.applicable(file).await?;
        let problems = self.package_problems(actor, scope, &parts.package).await?;
        if !problems.is_empty() {
            return Err(Error::validation(
                "customise.package_invalid",
                parts.in_the_file(problems),
            ));
        }
        let package = parts.package;
        let current = self.set_in(scope, KINDS).await?;
        let found = differences(&package, &current);
        let id = ImportId::generate();
        sqlx::query(sql(format!(
            "insert into {} (id, scope_id, actor, checksum, package, differences, not_applicable)
             values ($1, $2, $3, $4, $5, $6, $7)",
            self.table("package_import")
        )))
        .bind(id.as_uuid())
        .bind(scope.as_uuid())
        .bind(principal(actor))
        .bind(written)
        .bind(json!(package))
        .bind(json!(found))
        .bind(json!(parts.not_applicable))
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        self.import(id).await
    }

    /// An import with its differences.
    ///
    /// # Errors
    ///
    /// `not_found` (`customise.import_not_found`) for an unknown import.
    pub async fn import(&self, id: ImportId) -> Result<Import> {
        let row = sqlx::query(sql(format!(
            "select scope_id, checksum, differences, not_applicable, applied_at from {} where id = $1",
            self.table("package_import")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("customise.import_not_found"))?;
        Ok(Import {
            id,
            scope: ScopeId::from_uuid(row.get("scope_id")),
            checksum: row.get("checksum"),
            differences: serde_json::from_value(row.get("differences")).unwrap_or_default(),
            not_applicable: row
                .get::<Option<Value>, _>("not_applicable")
                .and_then(|v| serde_json::from_value(v).ok())
                .unwrap_or_default(),
            applied_at: row
                .get::<Option<time::OffsetDateTime>, _>("applied_at")
                .map(Timestamp::from_offset_date_time),
        })
    }

    /// Applies an import in one transaction, recorded as one change; it is checked again first, since the
    /// scope may have changed.
    ///
    /// # Errors
    ///
    /// Those of [`Customise::preview_import`], `not_found` for an unknown import, and `conflict`
    /// (`customise.import_applied`) for one already applied.
    pub async fn apply_import(&self, actor: &Actor, id: ImportId) -> Result<Import> {
        let stored = self.import(id).await?;
        if stored.applied_at.is_some() {
            return Err(Error::conflict("customise.import_applied"));
        }
        let package: Package = sqlx::query_scalar::<_, Value>(sql(format!(
            "select package from {} where id = $1",
            self.table("package_import")
        )))
        .bind(id.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .and_then(|v| {
            serde_json::from_value(v).map_err(|_| Error::internal("customise.import_unreadable"))
        })?;
        let problems = self.package_problems(actor, stored.scope, &package).await?;
        if !problems.is_empty() {
            return Err(Error::validation("customise.package_invalid", problems));
        }
        let owner = principal(actor).ok_or_else(|| Error::permission_denied("customise.rule_owner"))?;
        let mut tx = self.db.begin().await?;
        let applied = sqlx::query(sql(format!(
            "update {} set applied_at = now() where id = $1 and applied_at is null",
            self.table("package_import")
        )))
        .bind(id.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if applied == 0 {
            return Err(Error::conflict("customise.import_applied"));
        }
        self.write_package_in(&mut tx, stored.scope, &package, owner)
            .await?;
        let summary = json!({
            "terms": package.terms.len(), "flags": package.flags.len(), "fields": package.fields.len(),
            "layouts": package.layouts.len(), "menus": package.menus.len(),
            "theme": package.theme.is_some(), "rules": package.rules.len(),
        });
        self.record_in(
            &mut tx,
            "package",
            &stored.checksum,
            stored.scope,
            Some(owner),
            (None, Some(summary)),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.import(id).await
    }

    /// Writes every item of a package in a scope, inside the transaction of the import.
    async fn write_package_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        package: &Package,
        owner: uuid::Uuid,
    ) -> Result<()> {
        for term in &package.terms {
            sqlx::query(sql(format!(
                "insert into {t} (term_code, scope_id, language_code, singular, plural, locked, gender) values ($1, $2, $3, $4, $5, $6, $7)
                 on conflict (term_code, scope_id, language_code) do update set singular = excluded.singular,
                 plural = excluded.plural, locked = excluded.locked, gender = excluded.gender, version = {t}.version + 1",
                t = self.table("term_override")
            )))
            .bind(&term.code)
            .bind(scope.as_uuid())
            .bind(&term.language)
            .bind(term.singular.trim())
            .bind(term.plural.trim())
            .bind(term.locked)
            .bind(term.gender.map(Gender::as_str))
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        for flag in &package.flags {
            sqlx::query(sql(format!(
                "insert into {} (flag_code, scope_id, enabled, locked) values ($1, $2, $3, $4)
                 on conflict (flag_code, scope_id) do update set enabled = excluded.enabled, locked = excluded.locked",
                self.table("flag_value")
            )))
            .bind(&flag.code)
            .bind(scope.as_uuid())
            .bind(flag.enabled)
            .bind(flag.locked)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        for field in &package.fields {
            self.write_field_in(conn, scope, field).await?;
        }
        for layout in &package.layouts {
            // Checked again on the connection that writes it, and stored as any layout is: without what the scopes
            // above hold on it, settled, and with its rich text sanitised.
            let (placements, locked) = self.checked_layout_in(conn, scope, layout).await?;
            if locked {
                return Err(Error::conflict("customise.locked_above"));
            }
            self.write_layout_in(
                conn,
                &layout.page_kind,
                super::layout::Holder::Scope(scope),
                &placements,
                layout.locked,
            )
            .await?;
        }
        for menu in &package.menus {
            let id: uuid::Uuid = sqlx::query_scalar(sql(format!(
                "insert into {t} (id, menu_kind_code, scope_id, locked) values ($1, $2, $3, $4)
                 on conflict (menu_kind_code, scope_id) do update set locked = excluded.locked,
                 version = {t}.version + 1 returning id",
                t = self.table("menu")
            )))
            .bind(uuid::Uuid::now_v7())
            .bind(&menu.kind)
            .bind(scope.as_uuid())
            .bind(menu.locked)
            .fetch_one(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            self.write_items_in(conn, id, &flatten(&menu.items).0).await?;
        }
        if let Some(theme) = &package.theme {
            let tokens =
                checked(&theme.tokens).map_err(|p| Error::validation("customise.package_invalid", p))?;
            sqlx::query(sql(format!(
                "insert into {t} (id, scope_id, tokens, locked) values ($1, $2, $3, $4)
                 on conflict (scope_id) do update set tokens = excluded.tokens, locked = excluded.locked,
                 version = {t}.version + 1",
                t = self.table("theme")
            )))
            .bind(uuid::Uuid::now_v7())
            .bind(scope.as_uuid())
            .bind(json!(tokens))
            .bind(theme.locked)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        for rule in &package.rules {
            self.write_rule_in(conn, scope, rule, owner).await?;
        }
        Ok(())
    }

    /// Adds a custom field to a scope, or changes the one it has with that code, with its choices.
    async fn write_field_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        field: &PackageField,
    ) -> Result<()> {
        let spec = &field.spec;
        let id: uuid::Uuid = sqlx::query_scalar(sql(format!(
            "insert into {t} (id, kind_code, scope_id, code, name, type, required, visibility, max_length, sort_key)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $1::text)
             on conflict (kind_code, scope_id, code) do update set name = excluded.name, required = excluded.required,
             visibility = excluded.visibility, max_length = excluded.max_length, version = {t}.version + 1
             returning id",
            t = self.table("field")
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(&field.kind)
        .bind(scope.as_uuid())
        .bind(spec.code.trim())
        .bind(spec.name.trim())
        .bind(spec.field_type.as_str())
        .bind(spec.required)
        .bind(match spec.visibility {
            FieldVisibility::Public => "public",
            FieldVisibility::Private => "private",
        })
        .bind(spec.max_length)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        for (position, choice) in spec.choices.iter().enumerate() {
            sqlx::query(sql(format!(
                "insert into {} (id, field_id, code, label, sort_key) values ($1, $2, $3, $4, $5)
                 on conflict (field_id, code) do update set label = excluded.label, sort_key = excluded.sort_key",
                self.table("field_choice")
            )))
            .bind(uuid::Uuid::now_v7())
            .bind(id)
            .bind(choice.code.trim())
            .bind(choice.label.trim())
            .bind(format!("{position:06}"))
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(())
    }

    /// Changes the rule of a scope with a name, or adds it; the importer becomes its owner.
    async fn write_rule_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        rule: &crate::RuleSpec,
        owner: uuid::Uuid,
    ) -> Result<()> {
        let conditions = rule.conditions.as_ref().map(|c| json!(c));
        let changed = sqlx::query(sql(format!(
            "update {} set owner = $3, trigger = $4, conditions = $5, actions = $6, enabled = $7, version = version + 1
             where scope_id = $1 and name = $2",
            self.table("rule")
        )))
        .bind(scope.as_uuid())
        .bind(rule.name.trim())
        .bind(owner)
        .bind(&rule.trigger)
        .bind(&conditions)
        .bind(json!(rule.actions))
        .bind(rule.enabled)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if changed == 0 {
            sqlx::query(sql(format!(
                "insert into {} (id, scope_id, owner, name, trigger, conditions, actions, enabled)
                 values ($1, $2, $3, $4, $5, $6, $7, $8)",
                self.table("rule")
            )))
            .bind(uuid::Uuid::now_v7())
            .bind(scope.as_uuid())
            .bind(owner)
            .bind(rule.name.trim())
            .bind(&rule.trigger)
            .bind(&conditions)
            .bind(json!(rule.actions))
            .bind(rule.enabled)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(())
    }
}
