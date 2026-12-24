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

//! What of a package an installation can take: a part that needs something no module here declares, such as a widget, an
//! event or a term, is left out and told, and the rest is imported.

use std::collections::{BTreeMap, BTreeSet};

use kampus_common::{FieldError, Result};
use sqlx::PgConnection;

use crate::model::package::{NotApplicable, Package, PackageFile, PackageKind, PackageLayout};
use crate::{Customise, RuleSpec, sql};

/// What a scope can take of a package, with what is left out of it.
pub(super) struct Parts {
    /// The package without what cannot be taken.
    pub(super) package: Package,
    /// What is left out.
    pub(super) not_applicable: Vec<NotApplicable>,
    /// Where each item was in the file, by where it is in the package, of those that moved.
    moved: BTreeMap<String, String>,
}

/// Something an item needs that the installation does not have: the name of the item and the code of what is missing.
type Missing = Option<(String, String)>;

impl Parts {
    /// The items of a list that lack nothing; the others are noted. Each place in the list is told as in the file.
    fn keep<T>(
        &mut self,
        (kind, list): (PackageKind, &str),
        items: Vec<(usize, T)>,
        missing: impl Fn(&T) -> Missing,
    ) -> Vec<(usize, T)> {
        let mut kept = Vec::new();
        for (at, item) in items {
            if let Some((key, missing)) = missing(&item) {
                self.not_applicable.push(NotApplicable {
                    kind,
                    key,
                    missing,
                    partial: false,
                });
                continue;
            }
            self.place(format!("{list}[{}]", kept.len()), format!("{list}[{at}]"));
            kept.push((at, item));
        }
        kept
    }

    /// Notes where something was in the file, when it is not where it is now.
    fn place(&mut self, now: String, before: String) {
        if now != before {
            self.moved.insert(now, before);
        }
    }

    /// The problems of the package, each named where the file has it.
    pub(super) fn in_the_file(&self, problems: Vec<FieldError>) -> Vec<FieldError> {
        let original = |field: &str| {
            field
                .rmatch_indices(']')
                .find_map(|(end, _)| {
                    let before = self.moved.get(&field[..=end])?;
                    Some(format!("{before}{}", &field[end + 1..]))
                })
                .unwrap_or_else(|| field.to_owned())
        };
        problems
            .into_iter()
            .map(|p| FieldError::new(original(&p.field), p.rule))
            .collect()
    }
}

/// The items of a list with the place of each.
fn placed<T>(items: Vec<T>) -> Vec<(usize, T)> {
    items.into_iter().enumerate().collect()
}

/// The items of a list without their places.
fn bare<T>(items: Vec<(usize, T)>) -> Vec<T> {
    items.into_iter().map(|(_, item)| item).collect()
}

impl Customise {
    /// What this installation can take of a package read from a file.
    pub(super) async fn applicable(&self, file: PackageFile) -> Result<Parts> {
        let PackageFile {
            mut package,
            not_applicable,
            fields,
        } = file;
        let mut parts = Parts {
            package: Package::empty(),
            not_applicable,
            moved: BTreeMap::new(),
        };
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let terms = self
            .declared(&mut conn, "term", !package.terms.is_empty())
            .await?;
        package.terms = bare(
            parts.keep((PackageKind::Terms, "terms"), placed(package.terms), |t| {
                (!terms.contains(&t.code)).then(|| (format!("{}/{}", t.code, t.language), t.code.clone()))
            }),
        );
        let flags = self
            .declared(&mut conn, "flag", !package.flags.is_empty())
            .await?;
        package.flags = bare(
            parts.keep((PackageKind::Flags, "flags"), placed(package.flags), |f| {
                (!flags.contains(&f.code)).then(|| (f.code.clone(), f.code.clone()))
            }),
        );
        let kinds = self
            .declared(&mut conn, "field_kind", !package.fields.is_empty())
            .await?;
        package.fields = bare(parts.keep(
            (PackageKind::Fields, "fields"),
            fields.into_iter().zip(package.fields).collect(),
            |f| (!kinds.contains(&f.kind)).then(|| (format!("{}/{}", f.kind, f.spec.code), f.kind.clone())),
        ));
        package.layouts = self
            .applicable_layouts(&mut conn, &mut parts, package.layouts)
            .await?;
        let menus = self
            .declared(&mut conn, "menu_kind", !package.menus.is_empty())
            .await?;
        package.menus = bare(
            parts.keep((PackageKind::Menus, "menus"), placed(package.menus), |m| {
                (!menus.contains(&m.kind)).then(|| (m.kind.clone(), m.kind.clone()))
            }),
        );
        drop(conn);
        package.rules = self.applicable_rules(&mut parts, package.rules).await?;
        parts.package = package;
        Ok(parts)
    }

    /// The codes a table of declarations holds; none when they are not needed.
    async fn declared(&self, conn: &mut PgConnection, table: &str, needed: bool) -> Result<BTreeSet<String>> {
        if !needed {
            return Ok(BTreeSet::new());
        }
        let codes: Vec<String> = sqlx::query_scalar(sql(format!(
            "select code from {} where retired_at is null",
            self.table(table)
        )))
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(codes.into_iter().collect())
    }

    /// The layouts of the pages there are, without the widgets there are not; a page left with none is not taken, since
    /// it would empty the one the scope has.
    async fn applicable_layouts(
        &self,
        conn: &mut PgConnection,
        parts: &mut Parts,
        layouts: Vec<PackageLayout>,
    ) -> Result<Vec<PackageLayout>> {
        let pages = self.declared(conn, "page_kind", !layouts.is_empty()).await?;
        let widgets = self.declared(conn, "widget", !layouts.is_empty()).await?;
        let kept = parts.keep((PackageKind::Layouts, "layouts"), placed(layouts), |l| {
            let missing = if pages.contains(&l.page_kind) {
                let none = !l.placements.iter().any(|p| widgets.contains(&p.widget));
                l.placements.first().filter(|_| none).map(|p| p.widget.clone())
            } else {
                Some(l.page_kind.clone())
            };
            missing.map(|missing| (l.page_kind.clone(), missing))
        });
        let mut layouts = Vec::new();
        for (now, (at, mut layout)) in kept.into_iter().enumerate() {
            let mut placements = Vec::new();
            let mut absent = BTreeSet::new();
            for (before, placement) in layout.placements.into_iter().enumerate() {
                if widgets.contains(&placement.widget) {
                    parts.place(
                        format!("layouts[{now}].placements[{}]", placements.len()),
                        format!("layouts[{at}].placements[{before}]"),
                    );
                    placements.push(placement);
                } else {
                    absent.insert(placement.widget);
                }
            }
            parts
                .not_applicable
                .extend(absent.into_iter().map(|missing| NotApplicable {
                    kind: PackageKind::Layouts,
                    key: layout.page_kind.clone(),
                    missing,
                    partial: true,
                }));
            layout.placements = placements;
            layouts.push(layout);
        }
        Ok(layouts)
    }

    /// The rules whose event and actions are all declared: a rule without one of its actions would do something else, so
    /// it is not taken in part.
    async fn applicable_rules(&self, parts: &mut Parts, rules: Vec<RuleSpec>) -> Result<Vec<RuleSpec>> {
        let events = kampus_events::Events::new(self.db.clone());
        let mut unknown = BTreeSet::new();
        for trigger in rules.iter().map(|r| &r.trigger).collect::<BTreeSet<_>>() {
            if events.declared_fields(trigger).await?.is_none() {
                unknown.insert(trigger.clone());
            }
        }
        Ok(bare(parts.keep(
            (PackageKind::Rules, "rules"),
            placed(rules),
            |rule| {
                let action = || {
                    let mut named = rule.actions.iter().map(|a| &a.action);
                    named.find(|action| self.rule_action(action).is_none())
                };
                let missing = Some(&rule.trigger)
                    .filter(|t| unknown.contains(*t))
                    .or_else(action)?;
                Some((rule.name.trim().to_owned(), missing.clone()))
            },
        )))
    }
}
