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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The plugins of a campus, those it was built with and those installed on it, in one list.

use std::collections::BTreeMap;

use kampus_access::Actor;
use kampus_common::{Cursor, Error, FieldError, Page, PageRequest, Result, Timestamp};
use kampus_module::Module;
use kampus_plugin_host::Manifest;
use kampus_plugin_host::manifest::PluginType;
use kampus_plugin_host::package::PLUGIN_ICON;
use sqlx::Row;
use sqlx::postgres::PgRow;

use super::load::document;
use super::{hex, not_found};
use crate::{Asked, Kind, NewVersion, PluginDetail, PluginInfo, Plugins, Reason, State, sql};

/// The types plugins have, whether this campus installs them or only builds them.
const TYPES: [PluginType; 9] = [
    PluginType::Widget,
    PluginType::Local,
    PluginType::Activity,
    PluginType::Outline,
    PluginType::Enrolment,
    PluginType::Authentication,
    PluginType::Report,
    PluginType::Question,
    PluginType::Theme,
];

/// What is wrong with an installed plugin whose name a release of the campus took: it runs no more, and all that is left
/// is to remove what it keeps.
const NAME_TAKEN: &str = "plugins.name_taken";

/// The type of a module that is a plugin; none for one of the platform.
fn type_of(module: &Module) -> Option<&'static str> {
    TYPES.iter().map(|t| t.as_str()).find(|t| {
        module
            .name
            .strip_prefix(t)
            .is_some_and(|rest| rest.starts_with('_'))
    })
}

/// The icon a plugin built with the campus declares for what it adds.
fn symbol(module: &Module) -> Option<&'static str> {
    let widget = module.widgets.first().map(|w| w.icon);
    let activity = module.activity_types.first().map(|a| a.icon);
    let outline = module.outlines.first().map(|o| o.icon);
    widget.or(activity).or(outline).filter(|icon| !icon.is_empty())
}

/// A plugin built with the campus, as it is listed.
fn native(module: &Module, plugin_type: &str) -> PluginInfo {
    PluginInfo {
        component: module.name.to_owned(),
        kind: Kind::Native,
        plugin_type: plugin_type.to_owned(),
        version: module.manifest.version.to_owned(),
        state: State::Enabled,
        reason: None,
        problem: None,
        waiting: None,
        publisher: None,
        signed: false,
        name: BTreeMap::new(),
        about: BTreeMap::new(),
        icon: None,
        symbol: symbol(module).map(str::to_owned),
    }
}

/// What a manifest asks for, the riskiest first; what is in `granted` is told as such.
fn asked(manifest: &Manifest, granted: &[String]) -> Vec<Asked> {
    let mut asked: Vec<Asked> = manifest
        .requested()
        .into_iter()
        .map(|capability| {
            let name = capability.to_string();
            Asked {
                risk: capability.risk(),
                because: manifest.capabilities.get(&name).cloned().unwrap_or_default(),
                granted: granted.contains(&name),
                capability: name,
            }
        })
        .collect();
    asked.sort_by(|a, b| b.risk.cmp(&a.risk).then_with(|| a.capability.cmp(&b.capability)));
    asked
}

/// The names of the tables of a manifest.
fn tables(manifest: &Manifest) -> Vec<String> {
    manifest.schema().tables.into_keys().collect()
}

/// An instant of a row, when it has one.
fn instant(row: &PgRow, column: &str) -> Option<Timestamp> {
    row.get::<Option<time::OffsetDateTime>, _>(column)
        .map(Timestamp::from_offset_date_time)
}

impl Plugins {
    /// A plugin built with the campus, with its type.
    pub(super) fn native(&self, component: &str) -> Option<(&'static Module, &'static str)> {
        let module = self
            .0
            .modules
            .built()
            .iter()
            .copied()
            .find(|m| m.name == component)?;
        Some((module, type_of(module)?))
    }

    /// An installed plugin, as it is listed.
    fn installed(&self, row: &PgRow) -> Result<PluginInfo> {
        let component: String = row.get("component");
        let state = State::read(row.get("state")).ok_or_else(not_found)?;
        let (current, waiting): (Option<String>, Option<String>) = (row.get("version"), row.get("waiting"));
        let version = current.clone().or_else(|| waiting.clone()).unwrap_or_default();
        Ok(PluginInfo {
            kind: Kind::Installed,
            plugin_type: row.get("type"),
            version,
            state,
            reason: row.get::<Option<&str>, _>("reason").and_then(Reason::read),
            problem: self.loaded(&component).and_then(|l| l.problem.clone()),
            waiting: waiting.filter(|_| current.is_some()),
            publisher: Some(row.get("publisher")),
            signed: row.get("signed"),
            name: document(row, "names")?,
            about: document(row, "abouts")?,
            icon: document(row, "icon")?,
            symbol: None,
            component,
        })
    }

    /// Reads installed plugins as they are listed: those that meet a condition on `p`, whose values are `$1` and `$2`.
    async fn rows(&self, condition: &str, after: Option<&str>, limit: i64) -> Result<Vec<PgRow>> {
        let text = |of: &str| {
            format!(
                "(select coalesce(jsonb_object_agg(t.key, t.value -> (p.component || '.{of}')), '{{}}'::jsonb)
                  from jsonb_each(coalesce(c.texts, w.texts)) t where t.value ? (p.component || '.{of}'))"
            )
        };
        sqlx::query(sql(format!(
            "select p.id, p.component, p.type, p.publisher, p.signed, p.state, p.reason, p.installed_at,
                    c.version, w.version as waiting, {names} as names, {abouts} as abouts,
                    coalesce(coalesce(c.icons, w.icons) -> '{PLUGIN_ICON}', 'null'::jsonb) as icon
             from {plugin} p
             left join {version} c on c.plugin_id = p.id and c.state = 'current'
             left join {version} w on w.plugin_id = p.id and w.state = 'waiting'
             where p.state <> 'removed' and {condition} order by p.component collate \"C\" limit $2",
            names = text("name"),
            abouts = text("about"),
            plugin = self.table("plugin"),
            version = self.table("version")
        )))
        .bind(after)
        .bind(limit)
        .fetch_all(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// The plugins of the campus by name, those built with it and those installed.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage`, `validation` (`common.page_invalid`) for a cursor of another list.
    pub async fn plugins(&self, actor: &Actor, page: &PageRequest) -> Result<Page<PluginInfo>> {
        self.require_manager(actor).await?;
        let after = page
            .after()
            .map(|cursor| String::from_utf8(cursor.as_bytes().to_vec()))
            .transpose()
            .map_err(|_| {
                Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")])
            })?;
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let mut items: Vec<PluginInfo> = self
            .0
            .modules
            .built()
            .iter()
            .filter(|m| after.as_deref().is_none_or(|after| m.name > after))
            .filter_map(|m| Some(native(m, type_of(m)?)))
            .collect();
        let rows = self
            .rows(
                "($1::text is null or p.component collate \"C\" > $1)",
                after.as_deref(),
                i64::from(page.limit()) + 1,
            )
            .await?;
        for row in &rows {
            let plugin = self.installed(row)?;
            match items.iter_mut().find(|p| p.component == plugin.component) {
                Some(native) => native.problem = Some(NAME_TAKEN.to_owned()),
                None => items.push(plugin),
            }
        }
        items.sort_by(|a, b| a.component.cmp(&b.component));
        let more = items.len() > limit;
        items.truncate(limit);
        let next = items
            .last()
            .filter(|_| more)
            .map(|p| Cursor::from_bytes(p.component.clone().into_bytes()));
        Ok(Page { items, next })
    }

    /// A plugin of the campus with everything there is to know of it.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage`, `not_found` for an unknown plugin.
    pub async fn plugin(&self, actor: &Actor, component: &str) -> Result<PluginDetail> {
        self.require_manager(actor).await?;
        let row = self.rows("p.component = $1", Some(component), 1).await?.pop();
        if let Some((module, plugin_type)) = self.native(component) {
            let plugin = native(module, plugin_type);
            if let Some(row) = row {
                let left = self.detailed(&row).await?;
                return Ok(PluginDetail {
                    plugin: PluginInfo {
                        problem: Some(NAME_TAKEN.to_owned()),
                        ..plugin
                    },
                    next: None,
                    ..left
                });
            }
            return Ok(PluginDetail {
                plugin,
                id: None,
                license: module.manifest.license.to_owned(),
                homepage: None,
                granted: Vec::new(),
                next: None,
                tables: Vec::new(),
                bytes: 0,
                files: 0,
                failures: 0,
                settings: !module.settings.is_empty(),
                pages: Vec::new(),
                installed_at: None,
            });
        }
        self.detailed(&row.ok_or_else(not_found)?).await
    }

    /// Everything there is to know of an installed plugin.
    async fn detailed(&self, row: &PgRow) -> Result<PluginDetail> {
        let plugin = self.installed(row)?;
        let id: String = row.get("id");
        let versions = sqlx::query(sql(format!(
            "select v.state, v.version, v.key is not null as signed, v.digest, v.manifest, v.uploaded_at,
                    array(select g.capability from {} g where g.version_id = v.id) as granted
             from {} v where v.plugin_id = $1 order by v.state",
            self.table("grant"),
            self.table("version")
        )))
        .bind(&id)
        .fetch_all(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let (mut current, mut next) = (None, None);
        let mut held: Vec<String> = Vec::new();
        for row in &versions {
            let manifest: Manifest = document(row, "manifest")?;
            if row.get::<&str, _>("state") == "current" {
                held = row.get("granted");
                current = Some(manifest);
            } else {
                next = Some((
                    NewVersion {
                        version: row.get("version"),
                        digest: hex(&row.get::<Vec<u8>, _>("digest")),
                        signed: row.get("signed"),
                        asks: asked(&manifest, &held),
                        tables: tables(&manifest),
                        uploaded_at: Timestamp::from_offset_date_time(row.get("uploaded_at")),
                    },
                    manifest,
                ));
            }
        }
        let has = current.as_ref().map_or_default(tables);
        let shown = current
            .as_ref()
            .or(next.as_ref().map(|(_, manifest)| manifest))
            .ok_or_else(not_found)?;
        let (license, homepage) = (shown.plugin.license.clone(), shown.plugin.homepage.clone());
        let settings = current.as_ref().is_some_and(|m| !m.settings.is_empty());
        let next = next.map(|(mut new, _)| {
            new.tables.retain(|table| !has.contains(table));
            new
        });
        let weight = self.weight(&id, &plugin.component).await?;
        // One that was removed and waits again keeps the date of the other time.
        let installed_at = current.as_ref().and_then(|_| instant(row, "installed_at"));
        Ok(PluginDetail {
            id: Some(id),
            license,
            homepage,
            granted: current.as_ref().map_or_default(|m| asked(m, &held)),
            next,
            tables: has,
            bytes: weight.get("bytes"),
            files: weight.get("files"),
            failures: weight.get("failures"),
            settings,
            pages: current.map_or_default(|m| m.pages.into_iter().map(|p| p.name).collect()),
            installed_at,
            plugin,
        })
    }

    /// How much a plugin keeps: the bytes of its tables, its files and its failures.
    async fn weight(&self, id: &str, component: &str) -> Result<PgRow> {
        sqlx::query(sql(format!(
            "select (select coalesce(sum(pg_total_relation_size(c.oid)), 0)::bigint from pg_class c
                     join pg_namespace n on n.oid = c.relnamespace where n.nspname = $2 and c.relkind = 'r') as bytes,
                    (select count(*) from {} f where f.plugin_id = $1) as files,
                    (select count(*) from {} f where f.plugin_id = $1) as failures",
            self.table("file"),
            self.table("failure")
        )))
        .bind(id)
        .bind(self.0.db.prefix().schema_name(component))
        .fetch_one(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)
    }
}
