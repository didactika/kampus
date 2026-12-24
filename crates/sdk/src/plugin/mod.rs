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
// @package   kampus-sdk
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a plugin implements: [`Plugin`] and the trait of its type, [`Widget`] or [`Pages`].

use kampus_view::{Tone, View};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::bindings::plugin::kampus::plugin::types;
use crate::problem::{Problem, Result};

/// What every plugin answers. All of it is already answered: a plugin writes only what it needs.
pub trait Plugin {
    /// The plugin was installed, and its tables are ready.
    ///
    /// # Errors
    ///
    /// What stops the installation.
    fn installed() -> Result<()> {
        Ok(())
    }

    /// The plugin was upgraded from another version, and its tables are ready.
    ///
    /// # Errors
    ///
    /// What stops the upgrade.
    fn upgraded(_from: &str) -> Result<()> {
        Ok(())
    }

    /// Something the plugin listens to happened. It may be told twice, and is to be worked on once.
    ///
    /// # Errors
    ///
    /// Why it has to be told again later.
    fn happened(_event: &Happened) -> Result<()> {
        Ok(())
    }

    /// Runs one of its jobs. It runs again when it fails, so it does nothing twice.
    ///
    /// # Errors
    ///
    /// Why it has to run again later.
    fn run(_job: &str, _payload: &Value) -> Result<()> {
        Err(Problem::not_found("job.unknown"))
    }
}

/// An event of the campus.
#[derive(Debug, Clone, PartialEq)]
pub struct Happened {
    /// The event.
    pub id: String,
    /// Its type, such as `courses.course_created`.
    pub code: String,
    /// Who made it happen.
    pub actor: Option<String>,
    /// What it is about.
    pub object: Option<String>,
    /// What happened.
    pub payload: Value,
    /// When, in RFC 3339.
    pub at: String,
}

/// A widget: something shown on the pages arranged as a grid.
pub trait Widget: Plugin {
    /// What it shows at a place. A view with nothing in it leaves no room behind.
    ///
    /// # Errors
    ///
    /// Why it cannot show it.
    fn render(place: &Place) -> Result<View>;

    /// What an action of its view does.
    ///
    /// # Errors
    ///
    /// Why it does not do it; one with fields is shown under them.
    fn act(_place: &Place, _action: &Action) -> Result<Answer> {
        Err(Problem::not_found("action.unknown"))
    }
}

/// The pages of a local plugin.
pub trait Pages: Plugin {
    /// What a page shows.
    ///
    /// # Errors
    ///
    /// Why it cannot show it; `not_found` for an address that leads nowhere.
    fn render(page: &Page) -> Result<View>;

    /// What an action of its view does.
    ///
    /// # Errors
    ///
    /// Why it does not do it; one with fields is shown under them.
    fn act(_page: &Page, _action: &Action) -> Result<Answer> {
        Err(Problem::not_found("action.unknown"))
    }
}

/// Where a widget is.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The kind of page, such as `customise.dashboard`.
    pub page_kind: String,
    /// How many columns it takes.
    pub width: u16,
    /// How many rows it takes.
    pub height: u16,
    /// Its settings on this page.
    pub settings: Value,
}

impl Place {
    /// The value of a setting of the widget on this page.
    ///
    /// # Errors
    ///
    /// `internal` when the manifest declares none with that name, or one of another kind.
    pub fn setting<T: DeserializeOwned>(&self, name: &str) -> Result<T> {
        crate::campus::typed(self.settings.get(name).cloned())
    }
}

/// A page of a local plugin, as someone opens it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The page, as the manifest declares it.
    pub name: String,
    /// What follows the page in its address, such as `2027/january`.
    pub path: String,
    /// The query of its address.
    pub query: Vec<(String, String)>,
}

impl Page {
    /// The first value of the query with a name.
    #[must_use]
    pub fn query(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(asked, _)| asked == name)
            .map(|(_, value)| value.as_str())
    }
}

/// What a person did in a view of the plugin. It comes from their browser: whoever sends it may have changed it.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    /// Its name, as the view says it.
    pub name: String,
    /// What was sent with it.
    pub sent: Value,
}

impl Action {
    /// What the button says its action receives.
    ///
    /// # Errors
    ///
    /// `invalid` when it is something else.
    pub fn input<T: DeserializeOwned>(&self) -> Result<T> {
        read(&self.sent)
    }

    /// What the person filled in, with a value for each field of the form.
    ///
    /// # Errors
    ///
    /// `invalid` when it is something else.
    pub fn filled<T: DeserializeOwned>(&self) -> Result<T> {
        read(self.sent.get("values").unwrap_or(&Value::Null))
    }

    /// What the form says its action receives, besides what the person filled in.
    ///
    /// # Errors
    ///
    /// `invalid` when it is something else.
    pub fn form_input<T: DeserializeOwned>(&self) -> Result<T> {
        read(self.sent.get("input").unwrap_or(&Value::Null))
    }
}

/// Something sent by the browser, as the plugin expects it.
fn read<T: DeserializeOwned>(sent: &Value) -> Result<T> {
    T::deserialize(sent).map_err(|_| Problem::invalid("action.input_invalid"))
}

/// What a plugin answers to an action.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer {
    /// The view that takes the place of the one shown; the same one stays without it.
    pub view: Option<View>,
    /// A message, with how it is shown.
    pub toast: Option<(Tone, String)>,
    /// The page of the campus to go to.
    pub go_to: Option<String>,
}

impl Answer {
    /// Nothing more to show.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Another view in place of the one shown.
    #[must_use]
    pub fn view(view: View) -> Self {
        Self {
            view: Some(view),
            ..Self::default()
        }
    }

    /// Another page of the campus, such as `/local/register`.
    #[must_use]
    pub fn go_to(path: impl Into<String>) -> Self {
        Self {
            go_to: Some(path.into()),
            ..Self::default()
        }
    }

    /// The same with a message.
    #[must_use]
    pub fn toast(mut self, tone: Tone, text: impl Into<String>) -> Self {
        self.toast = Some((tone, text.into()));
        self
    }

    /// The answer as the campus receives it.
    pub(crate) fn into_wit(self) -> Result<types::Answer> {
        Ok(types::Answer {
            view: self.view.map(|view| written(&view)).transpose()?,
            toast: self.toast.map(|(tone, text)| types::Toast {
                tone: match tone {
                    Tone::Neutral | Tone::Info => types::Tone::Neutral,
                    Tone::Success => types::Tone::Success,
                    Tone::Warning => types::Tone::Warning,
                    Tone::Danger => types::Tone::Danger,
                },
                text,
            }),
            go_to: self.go_to,
        })
    }
}

/// A view as the campus receives it.
pub(crate) fn written(view: &View) -> Result<String> {
    serde_json::to_string(view).map_err(|_| Problem::new(types::ProblemKind::Internal, "view.unwritten"))
}
