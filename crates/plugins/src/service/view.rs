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

//! What installed plugins show and what their actions do, for whoever looks: the widget at a place of a page and the
//! pages of a local plugin. The plugin is told who looks and where; what it answers is a view the engine already
//! checked, to which the links to its images are added here.

use std::collections::BTreeMap;
use std::sync::Arc;

use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, FieldError, Result};
use kampus_files::FileId;
use kampus_plugin_host::engine::{Answer, Call, Page, Place, Plugin, Tone};
use kampus_plugin_host::package::PLUGIN_ICON;
use kampus_view::View;
use serde_json::{Map, Value};
use time::OffsetDateTime;
use uuid::Uuid;

use super::load::Loaded;
use super::not_found;
use crate::model::{Acted, Message, MessageTone, Names, Shown};
use crate::{Plugins, sql};

/// The most a person may send with an action, in bytes.
const MAX_INPUT: usize = 256 * 1024;

/// The longest path and query of a page of a plugin.
const MAX_ADDRESS: usize = 2000;

/// Who looks at something of a plugin, and how they read it.
#[derive(Debug, Clone)]
pub struct Reader {
    /// Who.
    pub actor: Actor,
    /// The campus they are in.
    pub campus: ScopeId,
    /// The language of the page.
    pub language: String,
    /// Their time zone.
    pub time_zone: String,
}

/// The place of a widget: a page, and the cell of its grid where it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct At {
    /// The kind of page, such as `customise.dashboard`.
    pub page: String,
    /// What the page is of.
    pub scope: ScopeId,
    /// Its column.
    pub x: u16,
    /// Its row.
    pub y: u16,
}

/// The address of a page of a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    /// The page, by its name.
    pub page: String,
    /// What follows it.
    pub path: String,
    /// Its query.
    pub query: Vec<(String, String)>,
}

/// An action of a view, with what goes with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Pressed {
    /// The action, by the name the view gives it.
    pub action: String,
    /// What it receives.
    pub input: Value,
}

impl Reader {
    /// The call of a plugin on their behalf.
    fn call(&self, scope: ScopeId) -> Result<Call> {
        let language = self.language.as_str();
        let time_zone = self.time_zone.as_str();
        let of = |text: &str, more: &[u8]| {
            (1..=64).contains(&text.len())
                && text
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || more.contains(&b))
        };
        if !of(language, b"-") {
            return Err(invalid("language", "language"));
        }
        if !of(time_zone, b"/_+-") {
            return Err(invalid("time_zone", "time_zone"));
        }
        let (account, viewing) = match self.actor {
            Actor::Principal(account) => (Some(account.as_uuid()), None),
            Actor::ViewAs(account, view) => (Some(account.as_uuid()), Some(view.as_uuid())),
            Actor::Visitor(_) => (None, None),
        };
        Ok(Call {
            account,
            viewing,
            campus: Some(self.campus.as_uuid()),
            scope: Some(scope.as_uuid()),
            language: language.to_owned(),
            time_zone: time_zone.to_owned(),
            now: OffsetDateTime::now_utc(),
            request_id: kampus_module::http::REQUEST_ID
                .try_with(Clone::clone)
                .unwrap_or_default(),
            cause: None,
        })
    }
}

/// The error of something sent that is not right.
fn invalid(field: &str, rule: &str) -> Error {
    Error::validation("plugins.request_invalid", vec![FieldError::new(field, rule)])
}

/// Checks an action before the plugin hears of it.
fn sound(pressed: &Pressed) -> Result<()> {
    if pressed.action.is_empty() || pressed.action.len() > 64 {
        return Err(invalid("action", "length"));
    }
    if pressed.input.to_string().len() > MAX_INPUT {
        return Err(invalid("input", "length"));
    }
    Ok(())
}

/// A text written per language, in the one that is asked for: that language, its main one, or the first there is.
fn in_language(texts: &Map<String, Value>, language: &str) -> Value {
    let main = language.split('-').next().unwrap_or(language);
    let written = |text: &&Value| text.as_str().is_some_and(|t| !t.trim().is_empty());
    [language, main]
        .iter()
        .filter_map(|l| texts.get(*l))
        .chain(texts.values())
        .find(written)
        .cloned()
        .unwrap_or_else(|| Value::from(""))
}

/// A plugin that runs in this process.
fn running(loaded: &Loaded) -> Result<&Plugin> {
    loaded.plugin.as_ref().ok_or_else(not_found)
}

impl Plugins {
    /// The view of a widget at a place of a page, as a person sees it. Its settings are those the page keeps, whatever
    /// the browser says.
    ///
    /// # Errors
    ///
    /// `not_found` for a widget that is not at that place or a page the person does not see, `unavailable`
    /// (`plugins.plugin_failed`, `plugins.busy`) when the plugin fails or has no turn left, or what the plugin refuses.
    pub async fn widget_view(&self, reader: &Reader, widget: &str, at: &At) -> Result<Shown> {
        let loaded = self.loaded(widget).ok_or_else(not_found)?;
        let place = self.place(reader, &loaded, at).await?;
        let called = running(&loaded)?
            .render_widget(reader.call(at.scope)?, &place)
            .await;
        let view = self.judged(&loaded, called).await?;
        self.shown(reader, &loaded, at.scope, view).await
    }

    /// What a widget at a place of a page answers to an action of its view.
    ///
    /// # Errors
    ///
    /// As [`Plugins::widget_view`], and `validation` for an action that carries too much.
    pub async fn widget_act(
        &self,
        reader: &Reader,
        widget: &str,
        at: &At,
        pressed: &Pressed,
    ) -> Result<Acted> {
        sound(pressed)?;
        let loaded = self.loaded(widget).ok_or_else(not_found)?;
        let place = self.place(reader, &loaded, at).await?;
        let called = running(&loaded)?
            .act_widget(reader.call(at.scope)?, &place, &pressed.action, &pressed.input)
            .await;
        let answer = self.judged(&loaded, called).await?;
        self.acted(reader, &loaded, at.scope, answer).await
    }

    /// The view of a page of a local plugin, for whoever holds the permission the plugin asks for it.
    ///
    /// # Errors
    ///
    /// `not_found` for a page the plugin does not have, `unauthenticated` (`identity.sign_in_required`) for a visitor,
    /// `permission_denied` without its permission, `unavailable` (`plugins.plugin_failed`, `plugins.busy`) when the
    /// plugin fails or has no turn left, or what the plugin refuses.
    pub async fn page_view(&self, reader: &Reader, component: &str, address: &Address) -> Result<Shown> {
        let (loaded, page) = self.page(reader, component, address).await?;
        let called = running(&loaded)?
            .render_page(reader.call(reader.campus)?, &page)
            .await;
        let view = self.judged(&loaded, called).await?;
        self.shown(reader, &loaded, reader.campus, view).await
    }

    /// What a page of a local plugin answers to an action of its view.
    ///
    /// # Errors
    ///
    /// As [`Plugins::page_view`], and `validation` for an action that carries too much.
    pub async fn page_act(
        &self,
        reader: &Reader,
        component: &str,
        address: &Address,
        pressed: &Pressed,
    ) -> Result<Acted> {
        sound(pressed)?;
        let (loaded, page) = self.page(reader, component, address).await?;
        let called = running(&loaded)?
            .act_page(
                reader.call(reader.campus)?,
                &page,
                &pressed.action,
                &pressed.input,
            )
            .await;
        let answer = self.judged(&loaded, called).await?;
        self.acted(reader, &loaded, reader.campus, answer).await
    }

    /// The texts of the plugins the pages of the campus write themselves, in a language or else in English, with the
    /// icons of the plugins. The other texts stay here: a plugin puts them in its views.
    #[must_use]
    pub fn names(&self, language: &str) -> Names {
        let mut names = Names::default();
        for loaded in self.all_loaded() {
            let keys = loaded.texts.get("en").into_iter().flat_map(BTreeMap::keys);
            for key in keys.filter(|key| is_told_by_campus(&loaded.component, key)) {
                if let Some(text) = loaded.text(language, key) {
                    names.texts.insert(key.clone(), text.to_owned());
                }
            }
            if let Some(icon) = loaded.icons.get(PLUGIN_ICON) {
                names.icons.insert(loaded.component.clone(), icon.clone());
            }
        }
        names
    }

    /// The place of a widget as the plugin receives it, once the page the person sees has it there.
    async fn place(&self, reader: &Reader, loaded: &Loaded, at: &At) -> Result<Place> {
        let layout = self.0.customise.layout(&reader.actor, &at.page, at.scope).await?;
        let placement = layout
            .placements
            .into_iter()
            .find(|p| p.widget == loaded.component && (p.x, p.y) == (at.x, at.y))
            .ok_or_else(not_found)?;
        let translatable = |key: &str| {
            let widget = loaded.manifest.widget.as_ref();
            widget.is_some_and(|w| w.settings.iter().any(|s| s.name == key && s.translatable))
        };
        let settings = placement
            .settings
            .into_iter()
            .map(|(key, value)| match value {
                Value::Object(texts) if translatable(&key) => {
                    let text = in_language(&texts, &reader.language);
                    (key, text)
                }
                value => (key, value),
            })
            .collect();
        Ok(Place {
            page_kind: at.page.clone(),
            width: placement.w,
            height: placement.h,
            settings: Value::Object(settings),
        })
    }

    /// A page of a plugin as it receives it, once the person may open it.
    async fn page(&self, reader: &Reader, component: &str, address: &Address) -> Result<(Arc<Loaded>, Page)> {
        let long = |text: &str| text.len() > MAX_ADDRESS;
        if long(&address.path) || address.query.iter().any(|(k, v)| long(k) || long(v)) {
            return Err(invalid("path", "length"));
        }
        let loaded = self.loaded(component).ok_or_else(not_found)?;
        running(&loaded)?;
        let declared = loaded
            .manifest
            .pages
            .iter()
            .find(|p| p.name == address.page)
            .ok_or_else(not_found)?;
        if matches!(reader.actor, Actor::Visitor(_)) {
            return Err(Error::unauthenticated("identity.sign_in_required"));
        }
        if let Some(permission) = &declared.permission {
            self.0
                .access
                .require(&reader.actor, &format!("{component}.{permission}"), reader.campus)
                .await?;
        }
        let page = Page {
            name: address.page.clone(),
            path: address.path.clone(),
            query: address.query.clone(),
        };
        Ok((loaded, page))
    }

    /// A view with the name of its plugin and the links to its images: those of the files the plugin keeps in the scope
    /// of the call. The others are left out, and what they show is told instead.
    async fn shown(&self, reader: &Reader, loaded: &Loaded, scope: ScopeId, view: View) -> Result<Shown> {
        let asked: Vec<Uuid> = view.images().iter().filter_map(|id| id.parse().ok()).collect();
        let mut images = BTreeMap::new();
        if !asked.is_empty() {
            let owned: Vec<Uuid> = sqlx::query_scalar(sql(format!(
                "select file_id from {} where file_id = any($1) and plugin_id = $2 and scope_id = $3",
                self.table("file")
            )))
            .bind(&asked)
            .bind(&loaded.id)
            .bind(scope.as_uuid())
            .fetch_all(self.0.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            let owned: Vec<FileId> = owned.into_iter().map(FileId::from_uuid).collect();
            images = self
                .0
                .files
                .files_among(&owned)
                .await?
                .iter()
                .filter(|file| file.media_type.starts_with("image/"))
                .map(|file| (file.id.to_string(), self.0.files.own_link(file.id)))
                .collect();
        }
        let name = format!("{}.name", loaded.component);
        Ok(Shown {
            plugin: loaded
                .text(&reader.language, &name)
                .unwrap_or(&loaded.component)
                .to_owned(),
            view,
            images,
        })
    }

    /// What an action ended in, for whoever pressed it.
    async fn acted(&self, reader: &Reader, loaded: &Loaded, scope: ScopeId, answer: Answer) -> Result<Acted> {
        let shown = match answer.view {
            Some(view) => Some(self.shown(reader, loaded, scope, view).await?),
            None => None,
        };
        Ok(Acted {
            shown,
            message: answer.toast.map(|(tone, text)| Message {
                tone: match tone {
                    Tone::Neutral => MessageTone::Neutral,
                    Tone::Success => MessageTone::Success,
                    Tone::Warning => MessageTone::Warning,
                    Tone::Danger => MessageTone::Danger,
                },
                text,
            }),
            go_to: answer.go_to,
        })
    }
}

/// Whether the pages of the campus write a text of a plugin themselves, by its key.
fn is_told_by_campus(component: &str, key: &str) -> bool {
    let Some(key) = key.strip_prefix(component).and_then(|k| k.strip_prefix('.')) else {
        return false;
    };
    ["name", "about"].contains(&key)
        || ["setting.", "choice.", "group.", "page."]
            .iter()
            .any(|p| key.starts_with(p))
        || [".permission", ".event", ".job"].iter().any(|s| key.ends_with(s))
}
