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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Running the component of a plugin. Every call gets an instance of its own, made from a component that was compiled
//! once, in memory taken from a pool: nothing a call leaves behind is seen by the next one, whoever it is for, and a
//! call that fails takes nothing with it.

mod beat;
pub mod bindings;
mod imports;
pub mod limits;
mod load;
mod state;

use std::collections::BTreeSet;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use kampus_common::{Error, ErrorKind, Result};
use serde_json::Value;
use time::OffsetDateTime;
use tokio::sync::Semaphore;
use uuid::Uuid;
use wasmtime::component::{HasSelf, Linker};
use wasmtime::{Config, Engine, InstanceAllocationStrategy, OptLevel, PoolingAllocationConfig, Store, Trap};

use crate::manifest::Manifest;
use crate::manifest::capability::Capability;
use crate::platform::{Origin, Platform};
use beat::Beat;
use bindings::kampus::plugin::types::{Answer as WitAnswer, Problem, ProblemKind, Toast};
use bindings::{local, widget};
pub use imports::MAX_FILE;
use limits::{Limits, MAX_MEMORY, Meter};
use state::{State, TooManyCalls};

/// How many bytes a plugin may hand over in one call to the campus.
const HANDED_OVER: usize = 8 * 1024 * 1024;

/// How long a call waits for its turn.
const TURN: Duration = Duration::from_secs(2);

/// How long the detail of a failure is, in characters.
const DETAIL: usize = 500;

/// How a host is set up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// How many calls run at once, of every plugin.
    pub at_once: u16,
    /// How many calls of one plugin run at once.
    pub of_one: u16,
    /// The limits while someone waits.
    pub page: Limits,
    /// The limits of the work nobody waits for.
    pub background: Limits,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            at_once: 64,
            of_one: 16,
            page: Limits::PAGE,
            background: Limits::BACKGROUND,
        }
    }
}

/// Who a plugin works for in a call, and when.
#[derive(Debug, Clone)]
pub struct Call {
    /// The account signed in; none for a visitor, a job or an event.
    pub account: Option<Uuid>,
    /// The view as a role the account reads through; what they may see is then what that role sees.
    pub viewing: Option<Uuid>,
    /// The campus of the request; none for a job or an event.
    pub campus: Option<Uuid>,
    /// The scope the call is about.
    pub scope: Option<Uuid>,
    /// Their language.
    pub language: String,
    /// Their time zone.
    pub time_zone: String,
    /// The instant of the call.
    pub now: OffsetDateTime,
    /// The request.
    pub request_id: String,
    /// The event the plugin learns of, so that what it publishes in turn follows from it.
    pub cause: Option<Arc<kampus_module::Event>>,
}

/// Why a call that failed did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureKind {
    /// It broke: a panic, or something its code does wrong.
    Broken,
    /// It computed more than it may.
    Computation,
    /// It took more memory than it may.
    Memory,
    /// It took too long.
    Time,
    /// It asked the campus for something too many times.
    Calls,
    /// What it answered is not what it says it answers, or is too large.
    Answer,
}

impl FailureKind {
    /// The kind as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Broken => "broken",
            Self::Computation => "computation",
            Self::Memory => "memory",
            Self::Time => "time",
            Self::Calls => "calls",
            Self::Answer => "answer",
        }
    }
}

/// A failure of a plugin: something its maker has to put right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// Why it failed.
    pub kind: FailureKind,
    /// What it was doing, such as `widget.render`.
    pub during: &'static str,
    /// What is known of it; it holds nothing of the data the plugin worked with.
    pub detail: String,
}

/// Why a call did not answer.
#[derive(Debug)]
pub enum CallError {
    /// The plugin, or the campus, said no: not a failure.
    Refused(Error),
    /// The plugin failed.
    Failed(Failure),
}

impl From<Error> for CallError {
    fn from(error: Error) -> Self {
        Self::Refused(error)
    }
}

/// What a call answers.
pub type Called<T> = std::result::Result<T, CallError>;

/// How a message is shown.
pub use bindings::kampus::plugin::types::Tone;

/// What a plugin answers to an action.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// The view that takes the place of the one shown.
    pub view: Option<Value>,
    /// A message to show, with how it is shown.
    pub toast: Option<(Tone, String)>,
    /// The page of the campus to go to.
    pub go_to: Option<String>,
}

/// An event of the campus, as a plugin learns of it.
#[derive(Debug, Clone)]
pub struct Happened {
    /// The event.
    pub id: Uuid,
    /// Its type.
    pub code: String,
    /// Who made it happen.
    pub actor: Option<Uuid>,
    /// What it is about.
    pub object: Option<Uuid>,
    /// What happened.
    pub payload: Value,
    /// When.
    pub at: OffsetDateTime,
}

/// The engine that runs the plugins of a campus.
pub struct Host {
    /// Compiles and runs components.
    engine: Engine,
    /// What a component finds of the campus.
    linker: Linker<State>,
    /// What answers the plugins.
    platform: Arc<dyn Platform>,
    /// How it is set up.
    options: Options,
    /// The turns of every plugin.
    turns: Arc<Semaphore>,
    /// Makes instances give way.
    beat: Arc<Beat>,
}

impl std::fmt::Debug for Host {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Host")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

/// The error of an engine that could not be set up.
fn unready(error: impl std::fmt::Display) -> Error {
    Error::internal("plugins.engine").with_param("reason", format!("{error:#}"))
}

/// The engine: code checked before each step that could go out of its memory, computation counted, instances that give
/// way, and memory taken from a pool that is cleared between calls.
fn engine(options: &Options) -> Result<Engine> {
    let at_once = u32::from(options.at_once.max(1));
    let mut pool = PoolingAllocationConfig::new();
    pool.total_component_instances(at_once)
        .total_core_instances(at_once * 8)
        .total_memories(at_once)
        .total_tables(at_once * 4)
        .total_stacks(at_once)
        .max_core_instances_per_component(8)
        .max_memories_per_component(1)
        .max_tables_per_component(4)
        .max_memory_size(MAX_MEMORY);
    let mut config = Config::new();
    config
        .allocation_strategy(InstanceAllocationStrategy::Pooling(pool))
        .cranelift_opt_level(OptLevel::Speed)
        .consume_fuel(true)
        .epoch_interruption(true)
        .async_stack_zeroing(true)
        .memory_reservation(MAX_MEMORY as u64)
        .memory_may_move(false)
        .wasm_component_model(true)
        .wasm_multi_memory(false)
        .wasm_memory64(false);
    Engine::new(&config).map_err(unready)
}

impl Host {
    /// A host whose plugins are answered by a platform.
    ///
    /// # Errors
    ///
    /// `internal` (`plugins.engine`) when the engine cannot be set up on this machine.
    pub fn new(platform: Arc<dyn Platform>, options: Options) -> Result<Self> {
        let engine = engine(&options)?;
        let mut linker = Linker::new(&engine);
        bindings::Plugin::add_to_linker::<_, HasSelf<State>>(&mut linker, |state| state).map_err(unready)?;
        Ok(Self {
            beat: Arc::new(Beat::start(&engine)?),
            turns: Arc::new(Semaphore::new(usize::from(options.at_once.max(1)))),
            engine,
            linker,
            platform,
            options,
        })
    }
}

/// The component of a plugin, ready to make instances of its world.
enum Ready {
    /// A widget.
    Widget(widget::WidgetPluginPre<State>),
    /// A local plugin.
    Local(local::LocalPluginPre<State>),
}

/// A plugin ready to run.
pub struct Plugin {
    /// What it says about itself.
    manifest: Arc<Manifest>,
    /// Its tables.
    schema: Arc<crate::schema::Schema>,
    /// Its name in the campus.
    component: Arc<str>,
    /// What the campus granted it.
    granted: Arc<BTreeSet<Capability>>,
    /// The hosts it may reach.
    hosts: Arc<BTreeSet<String>>,
    /// What every plugin answers.
    common: bindings::PluginPre<State>,
    /// What one of its type answers.
    ready: Ready,
    /// Its turns.
    own_turns: Semaphore,
    /// The turns of every plugin.
    turns: Arc<Semaphore>,
    /// Makes instances give way.
    beat: Arc<Beat>,
    /// What answers it.
    platform: Arc<dyn Platform>,
    /// How the host is set up.
    options: Options,
}

impl std::fmt::Debug for Plugin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Plugin")
            .field("component", &self.component)
            .field("version", &self.manifest.plugin.version)
            .finish_non_exhaustive()
    }
}

/// How the engine ended a call: with what the plugin answered, or with an error.
type Ended<T> = wasmtime::Result<std::result::Result<T, Problem>>;

impl Plugin {
    /// What it says about itself.
    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// Its name in the campus.
    #[must_use]
    pub fn component(&self) -> &str {
        &self.component
    }

    /// A store for one call, with everything a plugin may use in it.
    fn store(&self, call: Call, limits: Limits) -> Result<Store<State>> {
        let state = State {
            origin: Origin {
                manifest: Arc::clone(&self.manifest),
                schema: Arc::clone(&self.schema),
                component: Arc::clone(&self.component),
                call: Arc::new(call),
            },
            granted: Arc::clone(&self.granted),
            hosts: Arc::clone(&self.hosts),
            platform: Arc::clone(&self.platform),
            meter: Meter::new(limits.memory),
            limits,
            calls: 0,
            requests: 0,
            lines: 0,
        };
        let mut store = Store::new(self.common.engine(), state);
        store.limiter(|state| &mut state.meter);
        store.set_hostcall_fuel(HANDED_OVER);
        store.set_fuel(limits.fuel).map_err(unready)?;
        store.set_epoch_deadline(1);
        store.epoch_deadline_async_yield_and_update(1);
        Ok(store)
    }

    /// Makes a call within its limits, once it is its turn.
    async fn call<'p, T, F, R>(
        &'p self,
        during: &'static str,
        call: Call,
        limits: Limits,
        work: F,
    ) -> Called<T>
    where
        F: FnOnce(&'p Self, Store<State>) -> R,
        R: Future<Output = (Store<State>, Ended<T>)> + 'p,
    {
        let busy = || Error::unavailable("plugins.busy");
        let turns = async { (self.own_turns.acquire().await, self.turns.acquire().await) };
        let _turns = tokio::time::timeout(TURN, turns).await.map_err(|_| busy())?;
        let store = self.store(call, limits)?;
        let _running = self.beat.run();
        let failed = |kind, detail: String| CallError::Failed(Failure { kind, during, detail });
        let Ok((store, ended)) = tokio::time::timeout(limits.time, work(self, store)).await else {
            return Err(failed(
                FailureKind::Time,
                format!("no answer in {:?}", limits.time),
            ));
        };
        match ended {
            Ok(Ok(answer)) => Ok(answer),
            Ok(Err(problem)) => Err(CallError::Refused(refused(&problem))),
            Err(error) => Err(failed(kind_of(&error, &store), detail(&error))),
        }
    }

    /// Tells the plugin it was installed.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, or its failure.
    pub async fn installed(&self, call: Call) -> Called<()> {
        self.call(
            "lifecycle.installed",
            call,
            self.options.background,
            |plugin, mut store| async move {
                let ended = async {
                    let instance = plugin.common.instantiate_async(&mut store).await?;
                    instance
                        .kampus_plugin_lifecycle()
                        .call_installed(&mut store)
                        .await
                }
                .await;
                (store, ended)
            },
        )
        .await
    }

    /// Tells the plugin it was upgraded from another version.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, or its failure.
    pub async fn upgraded(&self, call: Call, from: &str) -> Called<()> {
        self.call(
            "lifecycle.upgraded",
            call,
            self.options.background,
            |plugin, mut store| async move {
                let ended = async {
                    let instance = plugin.common.instantiate_async(&mut store).await?;
                    instance
                        .kampus_plugin_lifecycle()
                        .call_upgraded(&mut store, from)
                        .await
                }
                .await;
                (store, ended)
            },
        )
        .await
    }

    /// Gives the plugin an event it listens to; one that has nothing left to do with it is done.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, or its failure: the event is to be given again.
    pub async fn handle(&self, call: Call, event: &Happened) -> Called<()> {
        let event = bindings::exports::kampus::plugin::listener::Happened {
            id: event.id.to_string(),
            code: event.code.clone(),
            actor: event.actor.map(|id| id.to_string()),
            object: event.object.map(|id| id.to_string()),
            payload: event.payload.to_string(),
            at: event
                .at
                .format(&time::format_description::well_known::Rfc3339)
                .unwrap_or_default(),
        };
        let done = self
            .call(
                "listener.handle",
                call,
                self.options.background,
                |plugin, mut store| async move {
                    let ended = async {
                        let instance = plugin.common.instantiate_async(&mut store).await?;
                        instance
                            .kampus_plugin_listener()
                            .call_handle(&mut store, &event)
                            .await
                    }
                    .await;
                    (store, ended)
                },
            )
            .await;
        match done {
            Err(CallError::Refused(error)) if error.kind() == ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    /// Runs a job of the plugin.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, or its failure: the job is to run again.
    pub async fn run(&self, call: Call, job: &str, payload: &Value) -> Called<()> {
        let payload = payload.to_string();
        self.call(
            "worker.run",
            call,
            self.options.background,
            |plugin, mut store| async move {
                let ended = async {
                    let instance = plugin.common.instantiate_async(&mut store).await?;
                    instance
                        .kampus_plugin_worker()
                        .call_run(&mut store, job, &payload)
                        .await
                }
                .await;
                (store, ended)
            },
        )
        .await
    }

    /// The view of the widget at a place.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, or its failure.
    pub async fn render_widget(&self, call: Call, place: &Place) -> Called<Value> {
        let during = "widget.render";
        let place = place.to_wit();
        let limits = self.options.page;
        let view = self
            .call(during, call, limits, |plugin, mut store| async move {
                let ended = async {
                    let instance = plugin.widget()?.instantiate_async(&mut store).await?;
                    instance
                        .kampus_plugin_widget()
                        .call_render(&mut store, &place)
                        .await
                }
                .await;
                (store, ended)
            })
            .await?;
        document(during, &view, &limits)
    }

    /// The answer of the widget at a place to an action of its view.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, or its failure.
    pub async fn act_widget(&self, call: Call, place: &Place, action: &str, input: &Value) -> Called<Answer> {
        let during = "widget.act";
        let (place, input) = (place.to_wit(), input.to_string());
        let limits = self.options.page;
        let answer = self
            .call(during, call, limits, |plugin, mut store| async move {
                let ended = async {
                    let instance = plugin.widget()?.instantiate_async(&mut store).await?;
                    let widget = instance.kampus_plugin_widget();
                    widget.call_act(&mut store, &place, action, &input).await
                }
                .await;
                (store, ended)
            })
            .await?;
        checked(during, answer, &limits)
    }

    /// The view of a page of the plugin.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, or its failure.
    pub async fn render_page(&self, call: Call, page: &Page) -> Called<Value> {
        let during = "pages.render";
        let page = page.to_wit();
        let limits = self.options.page;
        let view = self
            .call(during, call, limits, |plugin, mut store| async move {
                let ended = async {
                    let instance = plugin.local()?.instantiate_async(&mut store).await?;
                    instance
                        .kampus_plugin_pages()
                        .call_render(&mut store, &page)
                        .await
                }
                .await;
                (store, ended)
            })
            .await?;
        document(during, &view, &limits)
    }

    /// The answer of a page of the plugin to an action of its view.
    ///
    /// # Errors
    ///
    /// What the plugin refuses, or its failure.
    pub async fn act_page(&self, call: Call, page: &Page, action: &str, input: &Value) -> Called<Answer> {
        let during = "pages.act";
        let (page, input) = (page.to_wit(), input.to_string());
        let limits = self.options.page;
        let answer = self
            .call(during, call, limits, |plugin, mut store| async move {
                let ended = async {
                    let instance = plugin.local()?.instantiate_async(&mut store).await?;
                    let pages = instance.kampus_plugin_pages();
                    pages.call_act(&mut store, &page, action, &input).await
                }
                .await;
                (store, ended)
            })
            .await?;
        checked(during, answer, &limits)
    }

    /// Its component as a widget.
    fn widget(&self) -> wasmtime::Result<&widget::WidgetPluginPre<State>> {
        match &self.ready {
            Ready::Widget(ready) => Ok(ready),
            Ready::Local(_) => Err(wasmtime::Error::msg("the plugin is not a widget")),
        }
    }

    /// Its component as a local plugin.
    fn local(&self) -> wasmtime::Result<&local::LocalPluginPre<State>> {
        match &self.ready {
            Ready::Local(ready) => Ok(ready),
            Ready::Widget(_) => Err(wasmtime::Error::msg("the plugin has no pages")),
        }
    }
}

/// Where a widget is.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The kind of page.
    pub page_kind: String,
    /// How many columns it takes.
    pub width: u16,
    /// How many rows it takes.
    pub height: u16,
    /// Its settings on this page.
    pub settings: Value,
}

impl Place {
    /// The place as the plugin receives it.
    fn to_wit(&self) -> widget::exports::kampus::plugin::widget::Place {
        widget::exports::kampus::plugin::widget::Place {
            page_kind: self.page_kind.clone(),
            width: self.width,
            height: self.height,
            settings: self.settings.to_string(),
        }
    }
}

/// A page of a local plugin, as someone opens it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The page, as the plugin declares it.
    pub name: String,
    /// What follows the page in its address.
    pub path: String,
    /// The query of its address.
    pub query: Vec<(String, String)>,
}

impl Page {
    /// The page as the plugin receives it.
    fn to_wit(&self) -> local::exports::kampus::plugin::pages::Page {
        local::exports::kampus::plugin::pages::Page {
            name: self.name.clone(),
            path: self.path.clone(),
            query: self.query.clone(),
        }
    }
}

/// Why the engine ended a call.
fn kind_of(error: &wasmtime::Error, store: &Store<State>) -> FailureKind {
    if error.downcast_ref::<TooManyCalls>().is_some() {
        FailureKind::Calls
    } else if error.downcast_ref::<Trap>() == Some(&Trap::OutOfFuel) {
        FailureKind::Computation
    } else if store.data().meter.refused {
        FailureKind::Memory
    } else {
        FailureKind::Broken
    }
}

/// What is known of a failure of the engine, on a few lines.
fn detail(error: &wasmtime::Error) -> String {
    let causes: Vec<String> = error.chain().map(ToString::to_string).collect();
    causes.join(": ").chars().take(DETAIL).collect()
}

/// A problem a plugin answers, as an error of the campus.
fn refused(problem: &Problem) -> Error {
    let code = if crate::manifest::is_path(&problem.code) {
        problem.code.as_str()
    } else {
        "plugins.refused"
    };
    let fields = problem
        .fields
        .iter()
        .take(50)
        .map(|f| kampus_common::FieldError::new(clip(&f.field), clip(&f.rule)))
        .collect();
    match problem.kind {
        ProblemKind::Invalid => Error::validation(code, fields),
        ProblemKind::Denied => Error::permission_denied(code),
        ProblemKind::NotFound => Error::not_found(code),
        ProblemKind::Conflict => Error::conflict(code),
        ProblemKind::Unavailable => Error::unavailable(code),
        ProblemKind::Internal => Error::internal(code),
    }
}

/// A short text of a plugin, on one line.
fn clip(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(120).collect()
}

/// A document a plugin answers, within its size.
fn document(during: &'static str, text: &str, limits: &Limits) -> Called<Value> {
    let failed = |detail: String| {
        CallError::Failed(Failure {
            kind: FailureKind::Answer,
            during,
            detail,
        })
    };
    if text.len() > limits.answer {
        return Err(failed(format!(
            "{} bytes, and {} at most",
            text.len(),
            limits.answer
        )));
    }
    serde_json::from_str(text).map_err(|error| failed(format!("not a document: {error}")))
}

/// An answer to an action: its view is a document, its message fits on the page, and it goes to a page of the campus.
fn checked(during: &'static str, answer: WitAnswer, limits: &Limits) -> Called<Answer> {
    let failed = |detail: &str| {
        CallError::Failed(Failure {
            kind: FailureKind::Answer,
            during,
            detail: detail.to_owned(),
        })
    };
    let toast = answer.toast.map(|Toast { tone, text }| (tone, text));
    if toast
        .as_ref()
        .is_some_and(|(_, text)| text.trim().is_empty() || text.chars().count() > 300)
    {
        return Err(failed("a message that is empty, or longer than 300 characters"));
    }
    if answer
        .go_to
        .as_deref()
        .is_some_and(|path| !is_path_of_campus(path))
    {
        return Err(failed("a page that is not of the campus"));
    }
    Ok(Answer {
        view: answer
            .view
            .map(|view| document(during, &view, limits))
            .transpose()?,
        toast,
        go_to: answer.go_to,
    })
}

/// Whether an address is a path inside the campus: a browser that read it would go nowhere else.
#[must_use]
pub fn is_path_of_campus(path: &str) -> bool {
    path.len() <= 2000
        && path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && !path.chars().any(|c| c.is_control() || c.is_whitespace())
}
