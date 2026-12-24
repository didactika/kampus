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

//! What a campus gives to the plugins it runs. The engine checks the limits, the capabilities and the shape of every
//! call before it gets here, and a [`Platform`] answers it as whoever the plugin works for would be answered.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use kampus_common::Result;
use serde_json::Value;
use uuid::Uuid;

use crate::engine::Call;
use crate::engine::bindings::kampus::plugin::log::Level;
use crate::manifest::Manifest;
use crate::outbound::{Answer, Request};
use crate::schema::{Schema, TableSpec};
use crate::storage::{Change, Filter, Query, Row};

/// The plugin that asks, and the call it asks in.
#[derive(Debug, Clone)]
pub struct Origin {
    /// What the plugin says about itself.
    pub manifest: Arc<Manifest>,
    /// Its tables.
    pub schema: Arc<Schema>,
    /// Its name in the campus.
    pub component: Arc<str>,
    /// Who it works for in this call.
    pub call: Arc<Call>,
}

/// A file of a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// The file.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Its media type.
    pub media_type: String,
    /// Its size, in bytes.
    pub size: u64,
}

/// A course, as a plugin sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Course {
    /// The course.
    pub id: Uuid,
    /// Its scope.
    pub scope: Uuid,
    /// Its short name.
    pub code: String,
    /// Its name.
    pub title: String,
    /// Whether learners see it.
    pub visible: bool,
}

/// A person, as a plugin sees them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// Their account.
    pub account: Uuid,
    /// Their name.
    pub name: String,
}

/// What a campus gives to the plugins it runs.
///
/// Every answer is for the one the plugin works for in the call: what they may not see is answered as if it was not
/// there. An error is answered to the plugin with its kind, its code and its fields; one of the campus itself goes to
/// the log, and the plugin learns only that it happened.
#[async_trait]
pub trait Platform: Send + Sync {
    /// Whether they hold a permission in a scope.
    async fn holds(&self, origin: &Origin, permission: &str, scope: Uuid) -> Result<bool>;

    /// The value of a setting the plugin declares, in the scope of the call.
    async fn setting(&self, origin: &Origin, name: &str) -> Result<Value>;

    /// A text of the plugin in the language of the call, by its key without the name of the plugin, with its values in
    /// it; the key when there is none.
    async fn text(&self, origin: &Origin, key: &str, values: &BTreeMap<String, String>) -> String;

    /// A word of the campus, as the scope of the call names it.
    async fn term(&self, origin: &Origin, code: &str, plural: bool) -> String;

    /// Writes a line in the log.
    fn log(&self, origin: &Origin, level: Level, message: &str, fields: &[(String, String)]);

    /// Reads rows.
    async fn select(&self, origin: &Origin, query: &Query<'_>) -> Result<Vec<Row>>;

    /// Counts rows.
    async fn count(&self, origin: &Origin, table: &TableSpec, filters: &[Filter<'_>]) -> Result<u64>;

    /// Makes changes, all or none, with their events and jobs, and answers how many rows each touched; one for an event
    /// or a job.
    async fn apply(&self, origin: &Origin, changes: &[Change<'_>]) -> Result<Vec<u64>>;

    /// The files of the plugin in the scope of the call, oldest first: at most 200, after one of them.
    async fn files(&self, origin: &Origin, after: Option<Uuid>) -> Result<Vec<File>>;

    /// The content of a file of the plugin, of at most `limit` bytes.
    async fn read_file(&self, origin: &Origin, id: Uuid, limit: usize) -> Result<Vec<u8>>;

    /// Keeps a file.
    async fn write_file(&self, origin: &Origin, name: &str, content: Vec<u8>) -> Result<File>;

    /// Deletes a file.
    async fn remove_file(&self, origin: &Origin, id: Uuid) -> Result<()>;

    /// A course.
    async fn course(&self, origin: &Origin, id: Uuid) -> Result<Course>;

    /// The course a scope is of, or is inside of.
    async fn course_of(&self, origin: &Origin, scope: Uuid) -> Result<Course>;

    /// The courses they take part in, after one of them.
    async fn courses(&self, origin: &Origin, after: Option<Uuid>) -> Result<Vec<Course>>;

    /// The names of some people.
    async fn names(&self, origin: &Origin, accounts: &[Uuid]) -> Result<Vec<Person>>;

    /// The people of a course, after one of them.
    async fn people(&self, origin: &Origin, course: Uuid, after: Option<Uuid>) -> Result<Vec<Person>>;

    /// Sends a request to a host the plugin declares, which the engine checked.
    async fn send(&self, origin: &Origin, request: Request) -> Result<Answer>;
}
