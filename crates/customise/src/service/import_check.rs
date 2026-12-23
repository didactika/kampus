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

//! What is wrong with a package in the scope it is read into: items that are not declared, do not fit, are locked
//! above or appear twice, and more of them than a scope holds.

use std::collections::{BTreeMap, BTreeSet};

use kampus_access::{Actor, ScopeId};
use kampus_common::{ErrorKind, FieldError, Result};
use sqlx::PgConnection;

use super::import::{KINDS, items};
use super::menu::flatten;
use super::rule::MAX_RULES;
use super::theme::{checked, low_contrast, merged};
use super::{is_code, is_language_tag, refuse_below_lock};
use crate::model::package::{FORMAT, Package, PackageField, PackageKind, PackageLayout, PackageTerm};
use crate::permissions::{
    FIELD_MANAGE, FLAG_MANAGE, LAYOUT_MANAGE, MENU_MANAGE, PACKAGE_MANAGE, TERM_MANAGE, THEME_MANAGE,
};
use crate::{Customise, FieldType, Origin, Placement, sql};

/// The most items of each kind a package holds.
const MAX_ITEMS: usize = 1000;

/// The longest form of a term, in characters.
const MAX_FORM: usize = 100;

/// The problems of the words of terms that do not depend on the scope.
fn term_problems(at: usize, term: &PackageTerm, problems: &mut Vec<FieldError>) {
    for (name, form) in [("singular", &term.singular), ("plural", &term.plural)] {
        let form = form.trim();
        if form.is_empty() || form.chars().count() > MAX_FORM {
            problems.push(FieldError::new(format!("terms[{at}].{name}"), "length"));
        }
    }
}

/// The problems of a custom field that do not depend on the scope.
fn field_problems(at: usize, field: &PackageField, problems: &mut Vec<FieldError>) {
    let spec = &field.spec;
    if !is_code(spec.code.trim()) || spec.code.contains('.') {
        problems.push(FieldError::new(format!("fields[{at}].code"), "code"));
    }
    if spec.name.trim().is_empty() {
        problems.push(FieldError::new(format!("fields[{at}].name"), "required"));
    }
    let with_choices = matches!(spec.field_type, FieldType::Choice | FieldType::Choices);
    if with_choices == spec.choices.is_empty() {
        problems.push(FieldError::new(format!("fields[{at}].choices"), "type"));
    }
}

/// Adds a problem for something a scope above locks.
fn locked(origin: Origin, scope: ScopeId, name: String, problems: &mut Vec<FieldError>) {
    if refuse_below_lock(origin, scope).is_err() {
        problems.push(FieldError::new(name, "locked_above"));
    }
}

/// The name of the list of a kind in a package.
const fn list_of(kind: PackageKind) -> &'static str {
    match kind {
        PackageKind::Terms => "terms",
        PackageKind::Flags => "flags",
        PackageKind::Fields => "fields",
        PackageKind::Layouts => "layouts",
        PackageKind::Menus => "menus",
        PackageKind::Theme => "theme",
        PackageKind::Rules => "rules",
    }
}

/// The problems of a package on its own: more items of a kind than it may hold, or one twice, of which only the last
/// would stay.
fn shape_problems(package: &Package) -> Vec<FieldError> {
    let mut problems = Vec::new();
    for kind in KINDS {
        let (list, items) = (list_of(*kind), items(package, *kind));
        if items.len() > MAX_ITEMS {
            problems.push(FieldError::new(list, "length"));
            continue;
        }
        let mut seen = BTreeSet::new();
        for (at, (key, _)) in items.into_iter().enumerate() {
            if !seen.insert(key) {
                problems.push(FieldError::new(format!("{list}[{at}]"), "unique"));
            }
        }
    }
    problems
}

impl Customise {
    /// The problems of a package in a scope; fails without a permission it needs.
    pub(super) async fn package_problems(
        &self,
        actor: &Actor,
        scope: ScopeId,
        package: &Package,
    ) -> Result<Vec<FieldError>> {
        self.access.require(actor, PACKAGE_MANAGE, scope).await?;
        let needed = [
            (!package.terms.is_empty(), TERM_MANAGE),
            (!package.flags.is_empty(), FLAG_MANAGE),
            (!package.fields.is_empty(), FIELD_MANAGE),
            (!package.layouts.is_empty(), LAYOUT_MANAGE),
            (!package.menus.is_empty(), MENU_MANAGE),
            (package.theme.is_some(), THEME_MANAGE),
        ];
        for (_, permission) in needed.iter().filter(|(used, _)| *used) {
            self.access.require(actor, permission, scope).await?;
        }
        let mut problems = shape_problems(package);
        if package.format != FORMAT {
            problems.push(FieldError::new("format", "one_of"));
        }
        // What its items need of the scope is read only for a package that holds together.
        if !problems.is_empty() {
            return Ok(problems);
        }
        self.declared_problems(scope, package, &mut problems).await?;
        self.page_problems(scope, package, &mut problems).await?;
        let mut names: BTreeMap<String, usize> = BTreeMap::new();
        if !package.rules.is_empty() {
            for rule in self.rules(scope).await? {
                *names.entry(rule.name).or_default() += 1;
            }
        }
        for (at, rule) in package.rules.iter().enumerate() {
            // Rules are matched by name, and several of the scope may share one.
            if names.get(rule.name.trim()).is_some_and(|same| *same > 1) {
                problems.push(FieldError::new(format!("rules[{at}].name"), "ambiguous"));
            }
        }
        let added = package
            .rules
            .iter()
            .filter(|r| !names.contains_key(r.name.trim()))
            .count();
        if names.values().sum::<usize>() + added > MAX_RULES {
            problems.push(FieldError::new("rules", "length"));
        }
        for (at, rule) in package.rules.iter().enumerate() {
            match self.checked_rule(actor, scope, rule).await {
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::Validation => problems.extend(
                    e.fields()
                        .iter()
                        .map(|f| FieldError::new(format!("rules[{at}].{}", f.field), f.rule.clone())),
                ),
                Err(e) => return Err(e),
            }
        }
        Ok(problems)
    }

    /// The problems of the terms, flags and fields of a package in a scope.
    async fn declared_problems(
        &self,
        scope: ScopeId,
        package: &Package,
        problems: &mut Vec<FieldError>,
    ) -> Result<()> {
        // Each language is read once with every term, and the flags and the fields of the scope once.
        let mut origins: BTreeMap<&str, BTreeMap<String, Origin>> = BTreeMap::new();
        for (at, term) in package.terms.iter().enumerate() {
            term_problems(at, term, problems);
            if !is_language_tag(&term.language) {
                problems.push(FieldError::new(format!("terms[{at}].language"), "language"));
                continue;
            }
            if !origins.contains_key(term.language.as_str()) {
                let read = self.terms(scope, &term.language).await?;
                origins.insert(
                    &term.language,
                    read.into_iter().map(|t| (t.code, t.origin)).collect(),
                );
            }
            match origins[term.language.as_str()].get(&term.code) {
                Some(origin) => locked(*origin, scope, format!("terms[{at}]"), problems),
                None => problems.push(FieldError::new(format!("terms[{at}].code"), "one_of")),
            }
        }
        let flags: BTreeMap<String, Origin> = if package.flags.is_empty() {
            BTreeMap::new()
        } else {
            let read = self.flags(scope).await?;
            read.into_iter().map(|f| (f.code, f.origin)).collect()
        };
        for (at, flag) in package.flags.iter().enumerate() {
            match flags.get(&flag.code) {
                Some(origin) => locked(*origin, scope, format!("flags[{at}]"), problems),
                None => problems.push(FieldError::new(format!("flags[{at}].code"), "one_of")),
            }
        }
        if package.fields.is_empty() {
            return Ok(());
        }
        let kinds: BTreeSet<String> = sqlx::query_scalar::<_, String>(sql(format!(
            "select code from {} where retired_at is null",
            self.table("field_kind")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .collect();
        let stored: BTreeMap<(String, String), FieldType> = self
            .set_in(scope, &[PackageKind::Fields])
            .await?
            .fields
            .into_iter()
            .map(|f| ((f.kind, f.spec.code), f.spec.field_type))
            .collect();
        for (at, field) in package.fields.iter().enumerate() {
            field_problems(at, field, problems);
            let key = (field.kind.clone(), field.spec.code.trim().to_owned());
            if !kinds.contains(&field.kind) {
                problems.push(FieldError::new(format!("fields[{at}].kind"), "one_of"));
            } else if stored.get(&key).is_some_and(|t| *t != field.spec.field_type) {
                problems.push(FieldError::new(format!("fields[{at}].type"), "unchangeable"));
            }
        }
        Ok(())
    }

    /// The placements of a layout of a package as a scope stores them, and whether something above locks the page
    /// there, a page template included.
    pub(super) async fn checked_layout_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        layout: &PackageLayout,
    ) -> Result<(Vec<Placement>, bool)> {
        let grid = self.grid(conn, &layout.page_kind).await?;
        let resolution = self.resolve_in(conn, &layout.page_kind, scope).await?;
        let held = self.held_in(conn, &resolution.above(0)).await?;
        let placements = self
            .checked_in(conn, &layout.page_kind, grid, &held, layout.placements.clone())
            .await?;
        Ok((placements, resolution.locked_above()))
    }

    /// The problems of the layouts, menus and theme of a package in a scope.
    async fn page_problems(
        &self,
        scope: ScopeId,
        package: &Package,
        problems: &mut Vec<FieldError>,
    ) -> Result<()> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        for (at, layout) in package.layouts.iter().enumerate() {
            match self.checked_layout_in(&mut conn, scope, layout).await {
                Ok((_, false)) => {}
                Ok((_, true)) => problems.push(FieldError::new(format!("layouts[{at}]"), "locked_above")),
                Err(e) if e.code() == "customise.page_kind_unknown" => {
                    problems.push(FieldError::new(format!("layouts[{at}].page_kind"), "one_of"));
                }
                Err(e) if e.kind() == ErrorKind::Validation => problems.extend(
                    e.fields()
                        .iter()
                        .map(|p| FieldError::new(format!("layouts[{at}].{}", p.field), p.rule.clone())),
                ),
                Err(e) => return Err(e),
            }
        }
        for (at, menu) in package.menus.iter().enumerate() {
            if self.require_menu_kind(&mut conn, &menu.kind).await.is_err() {
                problems.push(FieldError::new(format!("menus[{at}].kind"), "one_of"));
                continue;
            }
            problems.extend(
                flatten(&menu.items)
                    .1
                    .into_iter()
                    .map(|p| FieldError::new(format!("menus[{at}].{}", p.field), p.rule)),
            );
            if let Some((_, origin)) = self
                .nearest(&mut conn, ("menu", "menu_kind_code"), &menu.kind, scope)
                .await?
            {
                locked(origin, scope, format!("menus[{at}]"), problems);
            }
        }
        drop(conn);
        if let Some(theme) = &package.theme {
            match checked(&theme.tokens) {
                Err(found) => problems.extend(
                    found
                        .into_iter()
                        .map(|p| FieldError::new(format!("theme.{}", p.field), p.rule)),
                ),
                Ok(tokens) => {
                    let mut path = self.themes_along(scope).await?;
                    path.retain(|(_, at, _, _)| *at != scope);
                    if merged(&path).1.is_some() {
                        problems.push(FieldError::new("theme", "locked_above"));
                    }
                    path.push((0, scope, tokens, theme.locked));
                    problems.extend(
                        low_contrast(&merged(&path).0)
                            .into_iter()
                            .map(|p| FieldError::new(format!("theme.{}", p.field), p.rule)),
                    );
                }
            }
        }
        Ok(())
    }
}
