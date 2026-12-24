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

//! What the interfaces do: each call is counted, checked against what the plugin was granted and against the shape it
//! must have, and then answered by the campus.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the interfaces are asynchronous, and some have nothing to wait for"
)]

use std::collections::BTreeMap;

use kampus_common::{Error, FieldError};
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use super::bindings::kampus::plugin::types::Problem;
use super::bindings::kampus::plugin::{
    context, courses, events, files, http, jobs, log, people, permissions, settings, storage, strings, types,
};
use super::state::{MAX_LINES, State};
use crate::manifest::capability::Capability;
use crate::outbound::Request;
use crate::storage as tables;

/// The largest file a plugin reads or writes, in bytes.
pub const MAX_FILE: usize = 1024 * 1024;

/// The most people asked for by name at once.
const MAX_NAMES: usize = 200;

/// The longest line of the log, in characters.
const MAX_LINE: usize = 2000;

/// What a call of an interface answers: a problem for the plugin, or the end of the call.
type Answered<T> = wasmtime::Result<Result<T, Problem>>;

/// Answers a problem to the plugin when there is one, and goes on when there is not.
macro_rules! or_answer {
    ($result:expr) => {
        match $result {
            Ok(value) => value,
            Err(problem) => return Ok(Err(problem)),
        }
    };
}

/// The error of something asked for that is not right.
fn wrong(field: &str, rule: &str) -> Error {
    Error::validation("campus.invalid", vec![FieldError::new(field, rule)])
}

/// An identifier the plugin wrote.
fn id(field: &str, text: &str) -> kampus_common::Result<Uuid> {
    Uuid::parse_str(text).map_err(|_| wrong(field, "uuid"))
}

/// An identifier the plugin may leave out.
fn optional_id(field: &str, text: Option<&String>) -> kampus_common::Result<Option<Uuid>> {
    text.map(|text| id(field, text)).transpose()
}

/// A text on one line, no longer than a line of the log.
fn line(text: &str) -> String {
    text.chars()
        .take(MAX_LINE)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

impl types::Host for State {}

impl context::Host for State {
    async fn current(&mut self) -> wasmtime::Result<context::Caller> {
        self.counted()?;
        let call = &self.origin.call;
        Ok(context::Caller {
            account: call.account.map(|id| id.to_string()),
            scope: call.scope.map(|id| id.to_string()),
            language: call.language.clone(),
            time_zone: call.time_zone.clone(),
            now: call.now.format(&Rfc3339)?,
            request_id: call.request_id.clone(),
        })
    }

    async fn new_id(&mut self) -> wasmtime::Result<String> {
        self.counted()?;
        Ok(Uuid::now_v7().to_string())
    }
}

impl permissions::Host for State {
    async fn check(&mut self, permission: String, scope: String) -> Answered<bool> {
        self.counted()?;
        let scope = or_answer!(self.answered(id("scope", &scope)));
        if !crate::manifest::is_path(&permission) {
            return Ok(self.answered(Err(wrong("permission", "name"))));
        }
        if self.origin.call.account.is_none() {
            return Ok(Ok(false));
        }
        Ok(self.answered(self.platform.holds(&self.origin, &permission, scope).await))
    }
}

impl settings::Host for State {
    async fn get(&mut self, name: String) -> Answered<String> {
        self.counted()?;
        if !self.origin.manifest.settings.iter().any(|s| s.name == name) {
            return Ok(self.answered(Err(Error::not_found("settings.unknown"))));
        }
        let value = self.platform.setting(&self.origin, &name).await;
        Ok(self.answered(value.map(|v| v.to_string())))
    }
}

impl strings::Host for State {
    async fn text(&mut self, key: String, values: Vec<(String, String)>) -> wasmtime::Result<String> {
        self.counted()?;
        let values: BTreeMap<String, String> = values.into_iter().collect();
        Ok(self.platform.text(&self.origin, &key, &values).await)
    }

    async fn term(&mut self, code: String, plural: bool) -> wasmtime::Result<String> {
        self.counted()?;
        Ok(self.platform.term(&self.origin, &code, plural).await)
    }
}

impl log::Host for State {
    async fn write(
        &mut self,
        level: log::Level,
        message: String,
        fields: Vec<(String, String)>,
    ) -> wasmtime::Result<()> {
        self.counted()?;
        self.lines += 1;
        if self.lines <= MAX_LINES {
            let fields: Vec<(String, String)> = fields
                .iter()
                .take(20)
                .map(|(name, value)| (line(name), line(value)))
                .collect();
            self.platform.log(&self.origin, level, &line(&message), &fields);
        }
        Ok(())
    }
}

impl storage::Host for State {
    async fn select(&mut self, selection: storage::Selection) -> Answered<Vec<storage::Row>> {
        self.counted()?;
        or_answer!(self.needs(&Capability::Storage));
        let query = or_answer!(self.answered(tables::selection(&self.origin.schema, &selection)));
        let rows = or_answer!(self.answered(self.platform.select(&self.origin, &query).await));
        let rows = rows
            .iter()
            .map(|row| {
                row.iter()
                    .zip(&query.columns)
                    .map(|(value, column)| storage::Cell {
                        column: column.name.clone(),
                        value: value.to_wit(),
                    })
                    .collect()
            })
            .collect();
        Ok(Ok(rows))
    }

    async fn count(&mut self, table: String, where_: Vec<storage::Condition>) -> Answered<u64> {
        self.counted()?;
        or_answer!(self.needs(&Capability::Storage));
        let (table, filters) = or_answer!(self.answered(tables::count(&self.origin.schema, &table, &where_)));
        Ok(self.answered(self.platform.count(&self.origin, table, &filters).await))
    }

    async fn apply(&mut self, changes: Vec<storage::Change>) -> Answered<Vec<u64>> {
        self.counted()?;
        or_answer!(self.changes());
        or_answer!(self.needs(&Capability::Storage));
        for change in &changes {
            match change {
                storage::Change::Publish(_) => or_answer!(self.needs(&Capability::Events)),
                storage::Change::Enqueue(_) => or_answer!(self.needs(&Capability::Jobs)),
                _ => {}
            }
        }
        let checked = tables::changes(&self.origin.manifest, &self.origin.schema, &changes);
        let changes = or_answer!(self.answered(checked));
        Ok(self.answered(self.platform.apply(&self.origin, &changes).await))
    }
}

impl events::Host for State {
    async fn publish(&mut self, event: storage::Event) -> Answered<()> {
        self.counted()?;
        or_answer!(self.changes());
        or_answer!(self.needs(&Capability::Events));
        let event = or_answer!(self.answered(tables::event(&self.origin.manifest, &event)));
        let done = self
            .platform
            .apply(&self.origin, &[tables::Change::Publish(event)])
            .await;
        Ok(self.answered(done.map(drop)))
    }
}

impl jobs::Host for State {
    async fn enqueue(&mut self, job: storage::Job) -> Answered<()> {
        self.counted()?;
        or_answer!(self.changes());
        or_answer!(self.needs(&Capability::Jobs));
        let job = or_answer!(self.answered(tables::job(&self.origin.manifest, &job)));
        let done = self
            .platform
            .apply(&self.origin, &[tables::Change::Enqueue(job)])
            .await;
        Ok(self.answered(done.map(drop)))
    }
}

/// A file as the plugin learns of it.
fn file(file: crate::platform::File) -> files::File {
    files::File {
        id: file.id.to_string(),
        name: file.name,
        media_type: file.media_type,
        size: file.size,
    }
}

impl files::Host for State {
    async fn find(&mut self, after: Option<String>) -> Answered<Vec<files::File>> {
        self.counted()?;
        or_answer!(self.needs(&Capability::Files));
        let after = or_answer!(self.answered(optional_id("after", after.as_ref())));
        let found = self.platform.files(&self.origin, after).await;
        Ok(self.answered(found.map(|files| files.into_iter().map(file).collect())))
    }

    async fn read(&mut self, id: String) -> Answered<Vec<u8>> {
        self.counted()?;
        or_answer!(self.needs(&Capability::Files));
        let id = or_answer!(self.answered(self::id("id", &id)));
        Ok(self.answered(self.platform.read_file(&self.origin, id, MAX_FILE).await))
    }

    async fn write(&mut self, name: String, content: Vec<u8>) -> Answered<files::File> {
        self.counted()?;
        or_answer!(self.changes());
        or_answer!(self.needs(&Capability::Files));
        if content.len() > MAX_FILE {
            return Ok(self.answered(Err(wrong("content", "length"))));
        }
        let named = !name.trim().is_empty()
            && name.chars().count() <= 200
            && !name.contains(['/', '\\'])
            && !name.chars().any(char::is_control);
        if !named {
            return Ok(self.answered(Err(wrong("name", "name"))));
        }
        let kept = self.platform.write_file(&self.origin, &name, content).await;
        Ok(self.answered(kept.map(file)))
    }

    async fn remove(&mut self, id: String) -> Answered<()> {
        self.counted()?;
        or_answer!(self.changes());
        or_answer!(self.needs(&Capability::Files));
        let id = or_answer!(self.answered(self::id("id", &id)));
        Ok(self.answered(self.platform.remove_file(&self.origin, id).await))
    }
}

/// A course as the plugin learns of it.
fn course(course: crate::platform::Course) -> courses::Course {
    courses::Course {
        id: course.id.to_string(),
        scope: course.scope.to_string(),
        code: course.code,
        title: course.title,
        visible: course.visible,
    }
}

impl courses::Host for State {
    async fn get(&mut self, id: String) -> Answered<courses::Course> {
        self.counted()?;
        or_answer!(self.needs(&Capability::ReadCourses));
        let id = or_answer!(self.answered(self::id("id", &id)));
        Ok(self.answered(self.platform.course(&self.origin, id).await.map(course)))
    }

    async fn of_scope(&mut self, scope: String) -> Answered<courses::Course> {
        self.counted()?;
        or_answer!(self.needs(&Capability::ReadCourses));
        let scope = or_answer!(self.answered(id("scope", &scope)));
        Ok(self.answered(self.platform.course_of(&self.origin, scope).await.map(course)))
    }

    async fn mine(&mut self, after: Option<String>) -> Answered<Vec<courses::Course>> {
        self.counted()?;
        or_answer!(self.needs(&Capability::ReadCourses));
        let after = or_answer!(self.answered(optional_id("after", after.as_ref())));
        let found = self.platform.courses(&self.origin, after).await;
        Ok(self.answered(found.map(|all| all.into_iter().map(course).collect())))
    }
}

/// People as the plugin learns of them.
fn persons(found: Vec<crate::platform::Person>) -> Vec<people::Person> {
    found
        .into_iter()
        .map(|p| people::Person {
            account: p.account.to_string(),
            name: p.name,
        })
        .collect()
}

impl people::Host for State {
    async fn names(&mut self, accounts: Vec<String>) -> Answered<Vec<people::Person>> {
        self.counted()?;
        or_answer!(self.needs(&Capability::ReadPeople));
        if accounts.len() > MAX_NAMES {
            return Ok(self.answered(Err(wrong("accounts", "length"))));
        }
        let accounts: kampus_common::Result<Vec<Uuid>> = accounts.iter().map(|a| id("accounts", a)).collect();
        let accounts = or_answer!(self.answered(accounts));
        Ok(self.answered(self.platform.names(&self.origin, &accounts).await.map(persons)))
    }

    async fn of_course(&mut self, course: String, after: Option<String>) -> Answered<Vec<people::Person>> {
        self.counted()?;
        or_answer!(self.needs(&Capability::ReadPeople));
        let course = or_answer!(self.answered(id("course", &course)));
        let after = or_answer!(self.answered(optional_id("after", after.as_ref())));
        Ok(self.answered(
            self.platform
                .people(&self.origin, course, after)
                .await
                .map(persons),
        ))
    }
}

impl http::Host for State {
    async fn send(&mut self, request: http::Request) -> Answered<http::Response> {
        self.counted()?;
        self.requests += 1;
        if self.requests > self.limits.requests {
            return Ok(self.answered(Err(Error::unavailable("http.too_many"))));
        }
        if request.method != "GET" {
            or_answer!(self.changes());
        }
        let checked = Request::check(
            &self.hosts,
            &request.method,
            &request.url,
            &request.headers,
            request.body,
        );
        let checked = or_answer!(self.answered(checked));
        let answer = or_answer!(self.answered(self.platform.send(&self.origin, checked).await));
        Ok(Ok(http::Response {
            status: answer.status,
            headers: answer.headers,
            body: answer.body,
        }))
    }
}
