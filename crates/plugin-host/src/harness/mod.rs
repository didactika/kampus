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

//! A campus in memory for the tests of a plugin: its tables, settings, files and courses are kept in the process, the
//! internet answers what the test says, and what the plugin did is there to be looked at.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use kampus_common::{Error, Result};
use serde_json::Value;
use uuid::Uuid;

use crate::engine::bindings::kampus::plugin::log::Level;
use crate::outbound::{Answer, Request};
use crate::platform::{Course, File, Origin, Person, Platform};
use crate::schema::{Schema, TableSpec};
use crate::storage::memory::Tables;
use crate::storage::{Change, Event, Filter, Job, Query, Row, Write};

/// A line a plugin wrote in the log.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// How much it matters.
    pub level: Level,
    /// Its text.
    pub message: String,
    /// What goes beside it.
    pub fields: Vec<(String, String)>,
}

/// What a campus in memory holds. Everything may be changed by a test before a call, and read after it.
#[derive(Debug, Default)]
pub struct Campus {
    /// The tables of the plugin.
    pub tables: Tables,
    /// The values of its settings that are not the default.
    pub settings: BTreeMap<String, Value>,
    /// Its texts, by their key.
    pub strings: BTreeMap<String, String>,
    /// The permissions each account holds, with the scope.
    pub permissions: BTreeSet<(Uuid, String, Uuid)>,
    /// The courses.
    pub courses: Vec<Course>,
    /// The people of each course.
    pub people: Vec<(Uuid, Person)>,
    /// The files of the plugin, with the scope they are in.
    pub files: Vec<(Option<Uuid>, File, Vec<u8>)>,
    /// What the internet answers, by address.
    pub internet: BTreeMap<String, Answer>,
    /// The events the plugin published.
    pub published: Vec<Event>,
    /// The jobs it left for later.
    pub enqueued: Vec<Job>,
    /// The lines it wrote in the log.
    pub lines: Vec<Line>,
}

/// A campus in memory.
#[derive(Debug, Default)]
pub struct Harness(Mutex<Campus>);

impl Harness {
    /// A campus with the tables of a plugin, empty.
    #[must_use]
    pub fn new(schema: Schema) -> Self {
        Self(Mutex::new(Campus {
            tables: Tables::new(schema),
            ..Campus::default()
        }))
    }

    /// What it holds.
    pub fn campus(&self) -> MutexGuard<'_, Campus> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Puts values in a text.
#[must_use]
pub fn filled(text: &str, values: &BTreeMap<String, String>) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let (before, after) = rest.split_at(open);
        filled.push_str(before);
        let value = after
            .find('}')
            .and_then(|close| Some((close, values.get(&after[1..close])?)));
        if let Some((close, value)) = value {
            filled.push_str(value);
            rest = &after[close + 1..];
        } else {
            filled.push('{');
            rest = &after[1..];
        }
    }
    filled.push_str(rest);
    filled
}

#[async_trait]
impl Platform for Harness {
    async fn holds(&self, origin: &Origin, permission: &str, scope: Uuid) -> Result<bool> {
        let Some(account) = origin.call.account else {
            return Ok(false);
        };
        Ok(self
            .campus()
            .permissions
            .contains(&(account, permission.to_owned(), scope)))
    }

    async fn setting(&self, origin: &Origin, name: &str) -> Result<Value> {
        let kept = self.campus().settings.get(name).cloned();
        let spec = origin.manifest.settings.iter().find(|s| s.name == name);
        kept.or_else(|| spec.map(|s| s.kind.default_value()))
            .ok_or_else(|| Error::not_found("settings.unknown"))
    }

    async fn text(&self, _: &Origin, key: &str, values: &BTreeMap<String, String>) -> String {
        let campus = self.campus();
        filled(campus.strings.get(key).map_or(key, String::as_str), values)
    }

    async fn term(&self, _: &Origin, code: &str, _: bool) -> String {
        code.to_owned()
    }

    fn log(&self, _: &Origin, level: Level, message: &str, fields: &[(String, String)]) {
        let line = Line {
            level,
            message: message.to_owned(),
            fields: fields.to_vec(),
        };
        self.campus().lines.push(line);
    }

    async fn select(&self, _: &Origin, query: &Query<'_>) -> Result<Vec<Row>> {
        self.campus().tables.select(query)
    }

    async fn count(&self, _: &Origin, table: &TableSpec, filters: &[Filter<'_>]) -> Result<u64> {
        Ok(self.campus().tables.count(table, filters))
    }

    async fn apply(&self, _: &Origin, changes: &[Change<'_>]) -> Result<Vec<u64>> {
        let mut campus = self.campus();
        let writes: Vec<&Write<'_>> = changes
            .iter()
            .filter_map(|c| {
                if let Change::Write(write) = c {
                    Some(write)
                } else {
                    None
                }
            })
            .collect();
        let mut touched = campus.tables.write(&writes)?.into_iter();
        let mut answer = Vec::with_capacity(changes.len());
        for change in changes {
            answer.push(match change {
                Change::Write(_) => touched.next().unwrap_or(0),
                Change::Publish(event) => {
                    campus.published.push(event.clone());
                    1
                }
                Change::Enqueue(job) => {
                    campus.enqueued.push(job.clone());
                    1
                }
            });
        }
        Ok(answer)
    }

    async fn files(&self, origin: &Origin, after: Option<Uuid>) -> Result<Vec<File>> {
        let campus = self.campus();
        let mut files: Vec<File> = campus
            .files
            .iter()
            .filter(|(scope, ..)| *scope == origin.call.scope)
            .map(|(_, file, _)| file.clone())
            .collect();
        files.sort_by(|a, b| (&a.name, a.id).cmp(&(&b.name, b.id)));
        Ok(after_one(files, after, |f| f.id, 200))
    }

    async fn read_file(&self, origin: &Origin, id: Uuid, limit: usize) -> Result<Vec<u8>> {
        let campus = self.campus();
        let found = campus
            .files
            .iter()
            .find(|(scope, file, _)| file.id == id && *scope == origin.call.scope);
        match found {
            Some((_, _, content)) if content.len() <= limit => Ok(content.clone()),
            Some(_) => Err(Error::new(kampus_common::ErrorKind::TooLarge, "files.too_large")),
            None => Err(Error::not_found("files.not_found")),
        }
    }

    async fn write_file(&self, origin: &Origin, name: &str, content: Vec<u8>) -> Result<File> {
        let file = File {
            id: Uuid::now_v7(),
            name: name.to_owned(),
            media_type: "application/octet-stream".to_owned(),
            size: content.len() as u64,
        };
        self.campus()
            .files
            .push((origin.call.scope, file.clone(), content));
        Ok(file)
    }

    async fn remove_file(&self, origin: &Origin, id: Uuid) -> Result<()> {
        let mut campus = self.campus();
        let before = campus.files.len();
        campus
            .files
            .retain(|(scope, file, _)| file.id != id || *scope != origin.call.scope);
        if campus.files.len() == before {
            Err(Error::not_found("files.not_found"))
        } else {
            Ok(())
        }
    }

    async fn course(&self, _: &Origin, id: Uuid) -> Result<Course> {
        let campus = self.campus();
        let found = campus.courses.iter().find(|c| c.id == id).cloned();
        found.ok_or_else(|| Error::not_found("courses.not_found"))
    }

    async fn course_of(&self, _: &Origin, scope: Uuid) -> Result<Course> {
        let campus = self.campus();
        let found = campus.courses.iter().find(|c| c.scope == scope).cloned();
        found.ok_or_else(|| Error::not_found("courses.not_found"))
    }

    async fn courses(&self, origin: &Origin, after: Option<Uuid>) -> Result<Vec<Course>> {
        let campus = self.campus();
        let takes_part = |course: &&Course| {
            campus
                .people
                .iter()
                .any(|(id, person)| *id == course.id && Some(person.account) == origin.call.account)
        };
        let mine = campus.courses.iter().filter(takes_part).cloned().collect();
        Ok(after_one(mine, after, |c| c.id, 100))
    }

    async fn names(&self, _: &Origin, accounts: &[Uuid]) -> Result<Vec<Person>> {
        let campus = self.campus();
        let people: BTreeMap<Uuid, &Person> = campus.people.iter().map(|(_, p)| (p.account, p)).collect();
        Ok(accounts
            .iter()
            .filter_map(|a| people.get(a))
            .map(|p| (*p).clone())
            .collect())
    }

    async fn people(&self, _: &Origin, course: Uuid, after: Option<Uuid>) -> Result<Vec<Person>> {
        let campus = self.campus();
        let of_course = campus
            .people
            .iter()
            .filter(|(id, _)| *id == course)
            .map(|(_, p)| p.clone())
            .collect();
        Ok(after_one(of_course, after, |p| p.account, 200))
    }

    async fn send(&self, _: &Origin, request: Request) -> Result<Answer> {
        let campus = self.campus();
        let found = campus.internet.get(request.url.as_str()).cloned();
        found.ok_or_else(|| Error::unavailable("http.unreachable"))
    }
}

/// The items that come after one of them, so many at most.
fn after_one<T>(items: Vec<T>, after: Option<Uuid>, id: impl Fn(&T) -> Uuid, limit: usize) -> Vec<T> {
    let skip = after.map_or(0, |after| {
        items
            .iter()
            .position(|i| id(i) == after)
            .map_or(items.len(), |at| at + 1)
    });
    items.into_iter().skip(skip).take(limit).collect()
}
