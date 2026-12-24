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

//! What modules declare for customisation: their terms, their feature flags and the kinds of entity that
//! accept custom fields, the page kinds, widgets and kinds of menu; what no module declares any more is
//! retired, and the customisations stay.

use std::collections::BTreeMap;

use kampus_common::Result;
use kampus_module::{Grid, Module, WidgetDeclaration, WidgetSize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::{Customise, sql};

impl Customise {
    /// Brings what the modules of the build declare for customisation into the database: terms, flags,
    /// field kinds, page kinds, widgets and kinds of menu.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn sync_declarations(&self, modules: &[&Module]) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let (mut terms, mut flags, mut kinds) = (Vec::new(), Vec::new(), Vec::new());
        for module in modules {
            for term in module.terms {
                terms.push(term.code.to_owned());
                let forms: Vec<_> = term
                    .forms
                    .iter()
                    .map(|f| json!({ "language": f.language, "singular": f.singular, "plural": f.plural, "gender": f.gender }))
                    .collect();
                sqlx::query(sql(format!(
                    "insert into {} (code, module, forms) values ($1, $2, $3)
                     on conflict (code) do update set module = excluded.module, forms = excluded.forms, retired_at = null",
                    self.table("term")
                )))
                .bind(term.code)
                .bind(module.name)
                .bind(json!(forms))
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
            }
            for flag in module.flags {
                flags.push(flag.code.to_owned());
                sqlx::query(sql(format!(
                    "insert into {} (code, module, summary, default_value) values ($1, $2, $3, $4)
                     on conflict (code) do update set module = excluded.module, summary = excluded.summary,
                     default_value = excluded.default_value, retired_at = null",
                    self.table("flag")
                )))
                .bind(flag.code)
                .bind(module.name)
                .bind(flag.summary)
                .bind(flag.default)
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
            }
            for kind in module.field_kinds {
                kinds.push(kind.code.to_owned());
                sqlx::query(sql(format!(
                    "insert into {} (code, module, summary) values ($1, $2, $3)
                     on conflict (code) do update set module = excluded.module, summary = excluded.summary, retired_at = null",
                    self.table("field_kind")
                )))
                .bind(kind.code)
                .bind(module.name)
                .bind(kind.summary)
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
            }
        }
        for (table, codes) in [("term", &terms), ("flag", &flags), ("field_kind", &kinds)] {
            sqlx::query(sql(format!(
                "update {} set retired_at = now() where not (code = any($1)) and retired_at is null",
                self.table(table)
            )))
            .bind(codes)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        self.sync_pages_in(&mut tx, modules).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Brings the page kinds with their grids, the widgets with their sizes and the kinds of menu the modules declare
    /// into the database.
    async fn sync_pages_in(&self, conn: &mut PgConnection, modules: &[&Module]) -> Result<()> {
        let (mut pages, mut widgets, mut menus) = (Vec::new(), Vec::new(), Vec::new());
        // A size is kept only for a page kind of the build whose grid holds it: a widget is never placed where it
        // was not declared, nor larger than the page.
        let grids: BTreeMap<&str, Grid> = modules
            .iter()
            .flat_map(|m| m.page_kinds.iter())
            .map(|p| (p.code, p.grid))
            .collect();
        for module in modules {
            for page in module.page_kinds {
                pages.push(page.code.to_owned());
                sqlx::query(sql(format!(
                    "insert into {} (code, module, summary, grid) values ($1, $2, $3, $4)
                     on conflict (code) do update set module = excluded.module, summary = excluded.summary,
                     grid = excluded.grid, retired_at = null",
                    self.table("page_kind")
                )))
                .bind(page.code)
                .bind(module.name)
                .bind(page.summary)
                .bind(json!({ "columns": page.grid.columns, "row": page.grid.row.code() }))
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
            }
            for widget in module.widgets {
                widgets.push(widget.code.to_owned());
                let settings: Vec<Value> = widget
                    .settings
                    .iter()
                    .map(|s| {
                        json!({
                            "key": s.key,
                            "kind": s.kind.stored(),
                            "default": s.kind.default_value(),
                            "required": s.required,
                            "translatable": s.translatable,
                        })
                    })
                    .collect();
                let sizes = offered_sizes(widget, &grids);
                sqlx::query(sql(format!(
                    "insert into {} (code, module, summary, icon, single, required, sizes, settings)
                     values ($1, $2, $3, $4, $5, $6, $7, $8)
                     on conflict (code) do update set module = excluded.module, summary = excluded.summary,
                     icon = excluded.icon, single = excluded.single, required = excluded.required, sizes = excluded.sizes,
                     settings = excluded.settings, retired_at = null",
                    self.table("widget")
                )))
                .bind(widget.code)
                .bind(module.name)
                .bind(widget.summary)
                .bind(widget.icon)
                .bind(widget.single)
                .bind(widget.required)
                .bind(Value::Object(sizes))
                .bind(json!(settings))
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
            }
            for menu in module.menu_kinds {
                menus.push(menu.code.to_owned());
                sqlx::query(sql(format!(
                    "insert into {} (code, module, summary) values ($1, $2, $3)
                     on conflict (code) do update set module = excluded.module, summary = excluded.summary, retired_at = null",
                    self.table("menu_kind")
                )))
                .bind(menu.code)
                .bind(module.name)
                .bind(menu.summary)
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
            }
        }
        for (table, codes) in [("page_kind", &pages), ("widget", &widgets), ("menu_kind", &menus)] {
            sqlx::query(sql(format!(
                "update {} set retired_at = now() where not (code = any($1)) and retired_at is null",
                self.table(table)
            )))
            .bind(codes)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(())
    }
}

/// The sizes of a widget by page kind, as stored: those the grid of a page kind of the build holds, the others told to
/// the operator, since the widget is not offered there.
fn offered_sizes(widget: &WidgetDeclaration, grids: &BTreeMap<&str, Grid>) -> serde_json::Map<String, Value> {
    let mut offered = serde_json::Map::new();
    for size in widget.sizes {
        let problem = match grids.get(size.page_kind) {
            Some(grid) => size.problem(*grid),
            None => Some("no module of the build declares the page kind"),
        };
        if let Some(problem) = problem {
            tracing::warn!(
                widget = widget.code,
                page_kind = size.page_kind,
                problem,
                "a widget is not offered on a kind of page"
            );
        } else {
            offered.insert(size.page_kind.to_owned(), stored_size(size));
        }
    }
    offered
}

/// The sizes of a widget on a page kind, as stored.
fn stored_size(size: &WidgetSize) -> Value {
    let cells = |c: kampus_module::Cells| json!({ "w": c.w, "h": c.h });
    json!({
        "min": cells(size.min),
        "default": cells(size.default),
        "max": cells(size.max),
        "resize": size.resize.code(),
        "grows": size.grows,
        "bands": size.bands.iter().map(|b| json!({ "widths": [b.widths.0, b.widths.1], "heights": [b.heights.0, b.heights.1] })).collect::<Vec<_>>(),
    })
}
