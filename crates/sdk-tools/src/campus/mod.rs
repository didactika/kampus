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
// @package   kampus-sdk-tools
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A campus kept in memory for the tests of a plugin. What runs is the package itself, in the engine of the campus: it
//! is refused what it does not ask for in its manifest, and stopped at the same limits.
//!
//! ```ignore
//! let campus = Campus::here();
//! let ana = campus.person("Ana");
//! campus.seat(ana).fill("add", json!({ "text": "Bring the book" })).unwrap();
//! assert!(format!("{:?}", campus.seat(ana).widget().unwrap()).contains("Bring the book"));
//! ```

use std::fmt;
use std::path::Path;
use std::sync::{Arc, MutexGuard, OnceLock};

use kampus_common::ErrorKind;
use kampus_plugin_host::engine::{Answer, Happened, Options, Page, Place};
use kampus_plugin_host::harness::{self, Harness};
use kampus_plugin_host::outbound;
use kampus_plugin_host::package::{Package, Texts};
use kampus_plugin_host::platform::{Course, Person};
use kampus_plugin_host::storage::Cell;
use kampus_plugin_host::wit::storage as wit;
use kampus_plugin_host::{Call, CallError, Host, Plugin};
use kampus_view::View;
use serde_json::{Map, Value, json};
use time::OffsetDateTime;
use tokio::runtime::Runtime;
use uuid::Uuid;

use crate::build::{self, Unbuilt};

/// A campus with one plugin, installed and granted everything it asks for.
#[derive(Debug)]
pub struct Campus {
    /// What it holds.
    harness: Arc<Harness>,
    /// The plugin.
    plugin: Plugin,
    /// The texts of the plugin, by language.
    texts: Texts,
    /// The scope of the campus.
    scope: Uuid,
    /// Waits for the plugin.
    runtime: Runtime,
}

/// What the plugin said no to, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// What went wrong.
    pub kind: ErrorKind,
    /// The code of the plugin or of the campus.
    pub code: String,
    /// What is wrong with what was sent: each field with the rule it breaks.
    pub fields: Vec<(String, String)>,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.code, self.kind.as_str())
    }
}

impl std::error::Error for Refused {}

impl Refused {
    /// A refusal of the campus itself.
    fn by_campus(kind: ErrorKind, code: &str) -> Self {
        Self {
            kind,
            code: code.to_owned(),
            fields: Vec::new(),
        }
    }
}

impl Campus {
    /// A campus with the plugin whose tests are running: the one of the folder cargo runs them in, built once for all of
    /// them.
    ///
    /// # Panics
    ///
    /// When the plugin cannot be built or installed, saying why.
    #[must_use]
    pub fn here() -> Self {
        static BUILT: OnceLock<Result<Package, String>> = OnceLock::new();
        let built = BUILT.get_or_init(|| {
            let folder = std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_else(|| ".".into());
            build::read(Path::new(&folder)).map_err(|error| error.to_string())
        });
        let campus = built
            .clone()
            .and_then(|package| Self::with(package).map_err(|error| error.to_string()));
        match campus {
            Ok(campus) => campus,
            Err(error) => panic!("{error}"),
        }
    }

    /// A campus with the plugin of a folder.
    ///
    /// # Errors
    ///
    /// Why it cannot be built, or why the campus refuses it.
    pub fn of(folder: &Path) -> Result<Self, Unbuilt> {
        Self::with(build::read(folder)?)
    }

    /// A campus with the plugin of a package.
    ///
    /// # Errors
    ///
    /// Why the campus refuses it.
    pub fn with(package: Package) -> Result<Self, Unbuilt> {
        let stopped = |error: std::io::Error| Unbuilt::Compiler(error.to_string());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(stopped)?;
        let harness = Arc::new(Harness::new(package.manifest.schema()));
        let host = Host::new(harness.clone(), Options::default()).map_err(Unbuilt::Refused)?;
        let granted = package.manifest.requested().into_iter().collect();
        let plugin = runtime
            .block_on(host.load(package.manifest, package.component, granted))
            .map_err(Unbuilt::Refused)?;
        let campus = Self {
            harness,
            plugin,
            texts: package.texts,
            scope: Uuid::now_v7(),
            runtime,
        };
        campus
            .waited(campus.plugin.installed(campus.background()))
            .map_err(|refused| Unbuilt::Component(format!("it refuses to be installed: {refused}")))?;
        Ok(campus)
    }

    /// Everything it holds, to be changed before a call and looked at after it: tables, settings, files, permissions,
    /// what the plugin published and left for later.
    pub fn inside(&self) -> MutexGuard<'_, harness::Campus> {
        self.harness.campus()
    }

    /// The scope of the campus, which is the one of a call that says no other.
    #[must_use]
    pub fn scope(&self) -> Uuid {
        self.scope
    }

    /// Somebody of the campus.
    #[must_use]
    pub fn person(&self, name: &str) -> Uuid {
        let account = Uuid::now_v7();
        let person = Person {
            account,
            name: name.to_owned(),
        };
        self.inside().people.push((self.scope, person));
        account
    }

    /// A course some people take part in.
    #[must_use]
    pub fn course(&self, title: &str, people: &[Uuid]) -> Course {
        let course = Course {
            id: Uuid::now_v7(),
            scope: Uuid::now_v7(),
            code: title.to_uppercase(),
            title: title.to_owned(),
            visible: true,
        };
        let mut inside = self.inside();
        let known: Vec<Person> = inside
            .people
            .iter()
            .filter(|(of, person)| *of == self.scope && people.contains(&person.account))
            .map(|(_, person)| person.clone())
            .collect();
        inside
            .people
            .extend(known.into_iter().map(|person| (course.id, person)));
        inside.courses.push(course.clone());
        course
    }

    /// The rows of a table of the plugin, each with its columns.
    #[must_use]
    pub fn table(&self, name: &str) -> Vec<Value> {
        let inside = self.inside();
        let rows = inside.tables.rows(name).iter();
        rows.map(|row| {
            row.iter()
                .map(|(column, cell)| (column.clone(), told(cell)))
                .collect()
        })
        .collect()
    }

    /// Deletes somebody, as the campus does: the rows of theirs go, and those that may be without them stay so.
    pub fn forget(&self, account: Uuid) {
        let mut inside = self.inside();
        inside.tables.forget(account);
        inside.people.retain(|(_, person)| person.account != account);
    }

    /// Lets somebody do something in the whole campus: a permission of the plugin, by its name in the manifest, or one
    /// of the campus, written whole.
    pub fn allow(&self, account: Uuid, permission: &str) {
        self.allow_in(self.scope, account, permission);
    }

    /// Lets somebody do something in a scope, such as a course.
    pub fn allow_in(&self, scope: Uuid, account: Uuid, permission: &str) {
        let manifest = self.plugin.manifest();
        let own = manifest.permissions.iter().any(|p| p.name == permission);
        let whole = if own {
            format!("{}.{permission}", self.plugin.component())
        } else {
            permission.to_owned()
        };
        self.inside().permissions.insert((account, whole, scope));
    }

    /// Gives a value to a setting of the plugin.
    pub fn set(&self, setting: &str, value: impl Into<Value>) {
        self.inside().settings.insert(setting.to_owned(), value.into());
    }

    /// What an address of the internet answers; every other one is out of reach.
    pub fn answers(&self, url: &str, status: u16, body: impl Into<Vec<u8>>) {
        let answer = outbound::Answer {
            status,
            headers: Vec::new(),
            body: body.into(),
        };
        self.inside().internet.insert(url.to_owned(), answer);
    }

    /// Somebody looking at what the plugin shows, in English.
    #[must_use]
    pub fn seat(&self, account: Uuid) -> Seat<'_> {
        Seat {
            campus: self,
            account: Some(account),
            scope: self.scope,
            language: "en".to_owned(),
            settings: Map::new(),
        }
    }

    /// Somebody who has not signed in.
    #[must_use]
    pub fn visitor(&self) -> Seat<'_> {
        Seat {
            account: None,
            ..self.seat(Uuid::nil())
        }
    }

    /// Tells the plugin it was upgraded from another version.
    ///
    /// # Errors
    ///
    /// What it refuses.
    pub fn upgraded(&self, from: &str) -> Result<(), Refused> {
        self.waited(self.plugin.upgraded(self.background(), from))
    }

    /// Tells the plugin of an event of the campus.
    ///
    /// # Errors
    ///
    /// What it refuses; the campus would tell it again later.
    ///
    /// # Panics
    ///
    /// For an event the manifest does not say the plugin listens to: a campus would never tell it.
    pub fn happens(
        &self,
        code: &str,
        actor: Option<Uuid>,
        object: Option<Uuid>,
        payload: Value,
    ) -> Result<(), Refused> {
        let manifest = self.plugin.manifest();
        assert!(
            manifest.listeners.iter().any(|l| l.event == code),
            "the plugin does not listen to {code}"
        );
        let event = Happened {
            id: Uuid::now_v7(),
            code: code.to_owned(),
            actor,
            object,
            payload,
            at: OffsetDateTime::now_utc(),
        };
        self.waited(self.plugin.handle(self.background(), &event))
    }

    /// Runs a job of the plugin.
    ///
    /// # Errors
    ///
    /// What it refuses; the campus would run it again later.
    pub fn run(&self, job: &str, payload: &Value) -> Result<(), Refused> {
        self.waited(self.plugin.run(self.background(), job, payload))
    }

    /// A call of nobody, as those of jobs and events.
    fn background(&self) -> Call {
        self.told_in("en");
        Call {
            account: None,
            viewing: None,
            campus: None,
            scope: None,
            language: "en".to_owned(),
            time_zone: "UTC".to_owned(),
            now: OffsetDateTime::now_utc(),
            request_id: "test".to_owned(),
            cause: None,
        }
    }

    /// Makes the texts of a call those of a language, and the English ones where it has none.
    fn told_in(&self, language: &str) {
        let own = format!("{}.", self.plugin.component());
        let main = language.split('-').next().unwrap_or(language);
        let mut inside = self.inside();
        inside.strings.clear();
        for texts in ["en", main, language].iter().filter_map(|l| self.texts.get(*l)) {
            for (key, text) in texts {
                let key = key.strip_prefix(&own).unwrap_or(key);
                inside.strings.insert(key.to_owned(), text.clone());
            }
        }
    }

    /// Waits for what the plugin answers. A plugin that breaks or goes over a limit fails the test there.
    #[allow(clippy::panic, reason = "a plugin that fails is a test that fails")]
    fn waited<T>(&self, call: impl Future<Output = Result<T, CallError>>) -> Result<T, Refused> {
        match self.runtime.block_on(call) {
            Ok(answer) => Ok(answer),
            Err(CallError::Refused(error)) => Err(Refused {
                kind: error.kind(),
                code: error.code().to_owned(),
                fields: error
                    .fields()
                    .iter()
                    .map(|f| (f.field.clone(), f.rule.clone()))
                    .collect(),
            }),
            Err(CallError::Failed(failure)) => panic!(
                "the plugin failed in {} ({}): {}",
                failure.during,
                failure.kind.as_str(),
                failure.detail
            ),
        }
    }
}

/// The value of a column, as a document writes it.
fn told(cell: &Cell) -> Value {
    match cell.to_wit() {
        wit::Value::Null => Value::Null,
        wit::Value::Text(text) => Value::from(text),
        wit::Value::Integer(value) => Value::from(value),
        wit::Value::Boolean(value) => Value::from(value),
        wit::Value::Json(text) => serde_json::from_str(&text).unwrap_or_default(),
    }
}

/// A view as the campus sends it, where a test looks for what it says.
#[must_use]
pub fn written(view: &View) -> String {
    serde_json::to_string(view).unwrap_or_default()
}

/// Somebody looking at what the plugin shows: what they see and what they do.
#[derive(Debug, Clone)]
pub struct Seat<'c> {
    /// Where.
    campus: &'c Campus,
    /// Who; none for a visitor.
    account: Option<Uuid>,
    /// The scope of the page.
    scope: Uuid,
    /// Their language.
    language: String,
    /// The settings of the widget on that page.
    settings: Map<String, Value>,
}

impl Seat<'_> {
    /// The same person, reading another language.
    #[must_use]
    pub fn reading(mut self, language: &str) -> Self {
        language.clone_into(&mut self.language);
        self
    }

    /// The same person, on a page of another scope, such as that of a course.
    #[must_use]
    pub fn at(mut self, scope: Uuid) -> Self {
        self.scope = scope;
        self
    }

    /// The same page, with another value for a setting of the widget.
    #[must_use]
    pub fn with(mut self, setting: &str, value: impl Into<Value>) -> Self {
        self.settings.insert(setting.to_owned(), value.into());
        self
    }

    /// The view of the widget.
    ///
    /// # Errors
    ///
    /// What the plugin refuses.
    pub fn widget(&self) -> Result<View, Refused> {
        let (call, place) = (self.call(), self.place());
        self.campus.waited(self.campus.plugin.render_widget(call, &place))
    }

    /// Presses a button of the widget.
    ///
    /// # Errors
    ///
    /// What the plugin refuses.
    pub fn press(&self, action: &str, input: &Value) -> Result<Answer, Refused> {
        let (call, place) = (self.call(), self.place());
        self.campus
            .waited(self.campus.plugin.act_widget(call, &place, action, input))
    }

    /// Fills in and sends a form of the widget.
    ///
    /// # Errors
    ///
    /// What the plugin refuses.
    pub fn fill(&self, action: &str, values: &Value) -> Result<Answer, Refused> {
        self.press(action, &json!({ "values": values, "input": null }))
    }

    /// The view of a page, at its address without `/local/<name>/`: `index`, `all`, `day/2027-01-31`, `all?page=2`.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, and what the campus does: a page the manifest does not have, a visitor, and somebody
    /// without its permission.
    pub fn page(&self, address: &str) -> Result<View, Refused> {
        let page = self.opened(address)?;
        let call = self.call();
        self.campus.waited(self.campus.plugin.render_page(call, &page))
    }

    /// Presses a button of a page.
    ///
    /// # Errors
    ///
    /// As [`Seat::page`].
    pub fn press_on(&self, address: &str, action: &str, input: &Value) -> Result<Answer, Refused> {
        let page = self.opened(address)?;
        let call = self.call();
        self.campus
            .waited(self.campus.plugin.act_page(call, &page, action, input))
    }

    /// Fills in and sends a form of a page.
    ///
    /// # Errors
    ///
    /// As [`Seat::page`].
    pub fn fill_on(&self, address: &str, action: &str, values: &Value) -> Result<Answer, Refused> {
        self.press_on(address, action, &json!({ "values": values, "input": null }))
    }

    /// The page at an address, once they may open it.
    fn opened(&self, address: &str) -> Result<Page, Refused> {
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let (name, path) = path.split_once('/').unwrap_or((path, ""));
        let name = if name.is_empty() { "index" } else { name };
        let manifest = self.campus.plugin.manifest();
        let declared = manifest
            .pages
            .iter()
            .find(|p| p.name == name)
            .ok_or_else(|| Refused::by_campus(ErrorKind::NotFound, "plugins.not_found"))?;
        let account = self
            .account
            .ok_or_else(|| Refused::by_campus(ErrorKind::Unauthenticated, "identity.sign_in_required"))?;
        if let Some(permission) = &declared.permission {
            let whole = format!("{}.{permission}", self.campus.plugin.component());
            let held = (account, whole, self.scope);
            if !self.campus.inside().permissions.contains(&held) {
                return Err(Refused::by_campus(
                    ErrorKind::PermissionDenied,
                    "access.permission_denied",
                ));
            }
        }
        Ok(Page {
            name: name.to_owned(),
            path: path.to_owned(),
            query: query
                .split('&')
                .filter(|pair| !pair.is_empty())
                .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect(),
        })
    }

    /// Where the widget is: the first kind of page of its manifest, with its starting size and settings.
    fn place(&self) -> Place {
        let widget = self.campus.plugin.manifest().widget.as_ref();
        let size = widget.and_then(|w| w.sizes.first());
        let mut settings: Map<String, Value> = widget
            .into_iter()
            .flat_map(|w| &w.settings)
            .map(|s| (s.name.clone(), s.kind.default_value()))
            .collect();
        settings.extend(self.settings.clone());
        Place {
            page_kind: size.map_or_default(|s| s.page.clone()),
            width: size.map_or(4, |s| u16::from(s.default[0])),
            height: size.map_or(4, |s| u16::from(s.default[1])),
            settings: Value::Object(settings),
        }
    }

    /// The call of the plugin on their behalf.
    fn call(&self) -> Call {
        self.campus.told_in(&self.language);
        Call {
            account: self.account,
            viewing: None,
            campus: Some(self.campus.scope),
            scope: Some(self.scope),
            language: self.language.clone(),
            time_zone: "UTC".to_owned(),
            now: OffsetDateTime::now_utc(),
            request_id: "test".to_owned(),
            cause: None,
        }
    }
}
