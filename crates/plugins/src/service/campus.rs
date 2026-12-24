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

//! The campus as plugins see it: what they ask, answered by the modules of the campus as whoever the plugin works for
//! would be answered. Work nobody asked for, such as a job, reads what belongs to the plugin and to no person.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, PoisonError, RwLock};

use async_trait::async_trait;
use bytes::Bytes;
use kampus_access::{Access, Actor, PrincipalId, ScopeId, ScopeKind};
use kampus_common::{Error, ErrorKind, Result, Timestamp};
use kampus_courses::{CourseId, Courses};
use kampus_customise::Customise;
use kampus_db::Database;
use kampus_enrol::Enrol;
use kampus_events::{Events, Publish};
use kampus_files::support::sniff;
use kampus_files::{FileId, Files};
use kampus_identity::permissions::ACCOUNT_READ;
use kampus_module::ServiceContext;
use kampus_plugin_host::Platform;
use kampus_plugin_host::engine::Call;
use kampus_plugin_host::engine::bindings::kampus::plugin::log::Level;
use kampus_plugin_host::harness::filled;
use kampus_plugin_host::outbound::{Answer, Outbound, Request};
use kampus_plugin_host::platform::{Course, File, Origin, Person};
use kampus_plugin_host::schema::TableSpec;
use kampus_plugin_host::storage::{Change, Event, Filter, Query, Row, Write, postgres};
use kampus_settings::Settings;
use kampus_tasks::Tasks;
use kampus_users::Users;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::load::Shelf;
use crate::settings::files::{AREA, AREAS};
use crate::{module, sql};

/// How long the database may take with something a plugin asks.
const TIME: &str = "5s";

/// How many files, courses or people one answer has.
const PAGE: usize = 200;

/// The media type of a file whose content is of none that is taken by name.
const ANY: &str = "application/octet-stream";

/// The campus as plugins see it.
pub(crate) struct Campus {
    /// The database.
    db: Database,
    /// Who may do what.
    access: Access,
    /// The settings.
    settings: Settings,
    /// The events.
    events: Events,
    /// The background work.
    tasks: Tasks,
    /// The files.
    files: Files,
    /// The courses.
    courses: Courses,
    /// Who takes part in them.
    enrol: Enrol,
    /// The names of people.
    users: Users,
    /// The words of the campus.
    customise: Customise,
    /// The plugins, for their texts.
    shelf: Arc<Shelf>,
    /// The way out to the internet.
    outbound: RwLock<Arc<Outbound>>,
}

impl std::fmt::Debug for Campus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Campus").finish_non_exhaustive()
    }
}

/// Who a plugin works for; none for work nobody asked for.
fn actor(call: &Call) -> Option<Actor> {
    Actor::reading(call.account, call.viewing)
        .or_else(|| Some(Actor::Visitor(ScopeId::from_uuid(call.campus?))))
}

/// The error of a course that is not there, or that they do not see: which of both is not told.
fn no_course() -> Error {
    Error::not_found("courses.not_found")
}

/// The error of a file that is not of the plugin, or not of the scope of the call.
fn no_file() -> Error {
    Error::not_found("files.not_found")
}

/// Makes the error of something missing say only that it is.
fn missing_as(error: Error, missing: fn() -> Error) -> Error {
    if error.kind() == ErrorKind::NotFound {
        missing()
    } else {
        error
    }
}

impl Campus {
    /// The campus of some services.
    pub(crate) fn new(context: &ServiceContext, shelf: Arc<Shelf>, outbound: Outbound) -> Result<Self> {
        Ok(Self {
            db: context.service()?,
            access: context.service()?,
            settings: context.service()?,
            events: context.service()?,
            tasks: context.service()?,
            files: context.service()?,
            courses: context.service()?,
            enrol: context.service()?,
            users: context.service()?,
            customise: context.service()?,
            shelf,
            outbound: RwLock::new(Arc::new(outbound)),
        })
    }

    /// Reaches the internet another way.
    pub(crate) fn reach_by(&self, outbound: Outbound) {
        *self.outbound.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(outbound);
    }

    /// The quoted name of the table that says whose each file is.
    fn file_table(&self) -> String {
        format!("{}.\"file\"", self.db.prefix().schema(module::NAME))
    }

    /// The scope a call is about: its own, its campus, or the platform.
    async fn scope(&self, call: &Call) -> Result<ScopeId> {
        if let Some(scope) = call.scope.or(call.campus) {
            return Ok(ScopeId::from_uuid(scope));
        }
        self.access
            .platform()
            .await?
            .ok_or_else(|| Error::internal("access.platform_missing"))
    }

    /// The campus of a call: that of the request, or the one its scope is in.
    async fn campus(&self, call: &Call) -> Result<Option<Uuid>> {
        let (None, Some(scope)) = (call.campus, call.scope) else {
            return Ok(call.campus);
        };
        let path = self.access.path_of(ScopeId::from_uuid(scope)).await?;
        Ok(path
            .iter()
            .find(|s| s.kind == ScopeKind::Campus)
            .map(|s| s.id.as_uuid()))
    }

    /// Publishes an event of a plugin.
    async fn publish_in(
        &self,
        conn: &mut PgConnection,
        origin: &Origin,
        campus: Option<Uuid>,
        event: &Event,
    ) -> Result<()> {
        let code = format!("{}.{}", origin.component, event.name);
        let told = Publish {
            scope: origin.call.scope,
            campus,
            actor: origin.call.account,
            cause: origin.call.cause.as_deref(),
            ..Publish::new(&code, event.object, event.payload.clone())
        };
        self.events.publish_in(conn, told).await.map(drop)
    }

    /// The courses of some identifiers, as a plugin sees them.
    async fn shown(&self, ids: &[CourseId]) -> Result<Vec<Course>> {
        let found = self.courses.courses_among(ids).await?;
        let scopes: Vec<ScopeId> = found.iter().map(|c| c.scope).collect();
        let shown = self.courses.shown_among(&scopes).await?;
        Ok(found
            .into_iter()
            .map(|c| Course {
                id: c.id.as_uuid(),
                scope: c.scope.as_uuid(),
                code: c.short_name,
                title: c.full_name,
                visible: shown.contains(&c.scope),
            })
            .collect())
    }

    /// The name and the scope of a file, once it is of the plugin and of the scope of the call.
    async fn owned(&self, origin: &Origin, id: Uuid) -> Result<()> {
        let scope = self.scope(&origin.call).await?;
        let owned: bool = sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where file_id = $1 and plugin_id = $2 and scope_id = $3)",
            self.file_table()
        )))
        .bind(id)
        .bind(&origin.manifest.plugin.id)
        .bind(scope.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        if owned { Ok(()) } else { Err(no_file()) }
    }

    /// Which of some people the plugin may name to whoever it works for.
    async fn nameable(&self, origin: &Origin, asked: &[PrincipalId]) -> Result<Vec<PrincipalId>> {
        let Some(actor) = actor(&origin.call) else {
            return Ok(Vec::new());
        };
        let mut known: BTreeSet<PrincipalId> = asked
            .iter()
            .copied()
            .filter(|a| Some(a.as_uuid()) == origin.call.account)
            .collect();
        if let Some(campus) = self.campus(&origin.call).await? {
            let campus = ScopeId::from_uuid(campus);
            if self.access.check(&actor, ACCOUNT_READ, campus).await?.allowed {
                known.extend(self.of_campus(asked, campus).await?);
            }
        }
        if let Some(scope) = origin.call.scope.map(ScopeId::from_uuid)
            && let Some(place) = self.courses.whereabouts(&actor, &[scope]).await?.pop()
            && let Some(course) = place.course
            && self
                .courses
                .enters(&actor, self.courses.course(course).await?.scope)
                .await?
        {
            known.extend(self.courses.taking_part_among(course, asked).await?.into_keys());
        }
        Ok(asked.iter().copied().filter(|a| known.contains(a)).collect())
    }

    /// Those of some people whose account is of a campus.
    async fn of_campus(&self, asked: &[PrincipalId], campus: ScopeId) -> Result<Vec<PrincipalId>> {
        let homes = self.access.campuses_of(asked).await?;
        Ok(asked
            .iter()
            .copied()
            .filter(|a| homes.get(a) == Some(&campus))
            .collect())
    }
}

/// Gives the database little time for what follows in a transaction.
async fn hurry(conn: &mut PgConnection) -> Result<()> {
    sqlx::raw_sql(sql(format!(
        "set local statement_timeout = '{TIME}'; set local lock_timeout = '{TIME}'"
    )))
    .execute(conn)
    .await
    .map_err(kampus_db::classify)
    .map(drop)
}

#[async_trait]
impl Platform for Campus {
    async fn holds(&self, origin: &Origin, permission: &str, scope: Uuid) -> Result<bool> {
        let Some(actor) = actor(&origin.call) else {
            return Ok(false);
        };
        let decision = self
            .access
            .check(&actor, permission, ScopeId::from_uuid(scope))
            .await;
        match decision {
            Ok(decision) => Ok(decision.allowed),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    async fn setting(&self, origin: &Origin, name: &str) -> Result<Value> {
        let key = format!("{}.{name}", origin.component);
        let scope = self.scope(&origin.call).await?;
        Ok(self.settings.resolve(&key, scope).await?.value)
    }

    async fn text(&self, origin: &Origin, key: &str, values: &BTreeMap<String, String>) -> String {
        let plugin = self.shelf.get(&origin.component);
        let whole = format!("{}.{key}", origin.component);
        let text = plugin
            .as_ref()
            .and_then(|p| p.text(&origin.call.language, &whole))
            .unwrap_or(key);
        filled(text, values)
    }

    async fn term(&self, origin: &Origin, code: &str, plural: bool) -> String {
        let Ok(scope) = self.scope(&origin.call).await else {
            return code.to_owned();
        };
        match self.customise.term(code, scope, &origin.call.language).await {
            Ok(term) if plural => term.plural,
            Ok(term) => term.singular,
            Err(_) => code.to_owned(),
        }
    }

    fn log(&self, origin: &Origin, level: Level, message: &str, fields: &[(String, String)]) {
        let plugin = &*origin.component;
        let request = &origin.call.request_id;
        match level {
            Level::Debug => tracing::debug!(plugin, request, ?fields, "{message}"),
            Level::Info => tracing::info!(plugin, request, ?fields, "{message}"),
            Level::Warn => tracing::warn!(plugin, request, ?fields, "{message}"),
            Level::Error => tracing::error!(plugin, request, ?fields, "{message}"),
        }
    }

    async fn select(&self, origin: &Origin, query: &Query<'_>) -> Result<Vec<Row>> {
        let mut tx = self.db.begin().await?;
        hurry(&mut tx).await?;
        postgres::select(&mut tx, &self.db.prefix().schema(&origin.component), query).await
    }

    async fn count(&self, origin: &Origin, table: &TableSpec, filters: &[Filter<'_>]) -> Result<u64> {
        let mut tx = self.db.begin().await?;
        hurry(&mut tx).await?;
        let schema = self.db.prefix().schema(&origin.component);
        postgres::count(&mut tx, &schema, table, filters).await
    }

    async fn apply(&self, origin: &Origin, changes: &[Change<'_>]) -> Result<Vec<u64>> {
        let tells = changes.iter().any(|c| matches!(c, Change::Publish(_)));
        let campus = if tells {
            self.campus(&origin.call).await?
        } else {
            None
        };
        let writes: Vec<&Write<'_>> = changes
            .iter()
            .filter_map(|change| match change {
                Change::Write(write) => Some(write),
                Change::Publish(_) | Change::Enqueue(_) => None,
            })
            .collect();
        let mut tx = self.db.begin().await?;
        hurry(&mut tx).await?;
        let schema = self.db.prefix().schema(&origin.component);
        let mut touched = postgres::write(&mut tx, &schema, &writes).await?.into_iter();
        let mut answer = Vec::with_capacity(changes.len());
        for change in changes {
            answer.push(match change {
                Change::Write(_) => touched.next().unwrap_or(0),
                Change::Publish(event) => {
                    self.publish_in(&mut tx, origin, campus, event).await?;
                    1
                }
                Change::Enqueue(job) => {
                    let code = format!("{}.{}", origin.component, job.name);
                    let later = (!job.delay.is_zero()).then(|| {
                        Timestamp::from_offset_date_time(time::OffsetDateTime::now_utc() + job.delay)
                    });
                    self.tasks.enqueue_in(&mut tx, &code, &job.payload, later).await?;
                    1
                }
            });
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(answer)
    }

    async fn files(&self, origin: &Origin, after: Option<Uuid>) -> Result<Vec<File>> {
        let scope = self.scope(&origin.call).await?;
        let ids: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select file_id from {} where plugin_id = $1 and scope_id = $2 and ($3::uuid is null or file_id > $3)
             order by file_id limit $4",
            self.file_table()
        )))
        .bind(&origin.manifest.plugin.id)
        .bind(scope.as_uuid())
        .bind(after)
        .bind(i64::try_from(PAGE).unwrap_or(i64::MAX))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let ids: Vec<FileId> = ids.into_iter().map(FileId::from_uuid).collect();
        Ok(self
            .files
            .files_among(&ids)
            .await?
            .into_iter()
            .map(kept)
            .collect())
    }

    async fn read_file(&self, origin: &Origin, id: Uuid, limit: usize) -> Result<Vec<u8>> {
        self.owned(origin, id).await?;
        let content = self
            .files
            .read_content(FileId::from_uuid(id))
            .await
            .map_err(|e| missing_as(e, no_file))?;
        if content.len() > limit {
            return Err(Error::new(ErrorKind::TooLarge, "files.too_large"));
        }
        Ok(content.to_vec())
    }

    async fn write_file(&self, origin: &Origin, name: &str, content: Vec<u8>) -> Result<File> {
        let scope = self.scope(&origin.call).await?;
        let found = sniff::media_type(&content, None);
        let taken = AREAS.iter().any(|a| a.allowed_types.contains(&found.as_str()));
        let media_type = if taken { found.as_str() } else { ANY };
        let owner = origin.call.account.map(PrincipalId::from_uuid);
        let file = self
            .files
            .store_for(AREA, scope, owner, name, (Bytes::from(content), media_type))
            .await?;
        let linked = sqlx::query(sql(format!(
            "insert into {} (file_id, plugin_id, scope_id) values ($1, $2, $3)",
            self.file_table()
        )))
        .bind(file.id.as_uuid())
        .bind(&origin.manifest.plugin.id)
        .bind(scope.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify);
        if let Err(error) = linked {
            self.files.remove(file.id).await?;
            return Err(error);
        }
        Ok(kept(file))
    }

    async fn remove_file(&self, origin: &Origin, id: Uuid) -> Result<()> {
        self.owned(origin, id).await?;
        self.files
            .remove(FileId::from_uuid(id))
            .await
            .map_err(|e| missing_as(e, no_file))
    }

    async fn course(&self, origin: &Origin, id: Uuid) -> Result<Course> {
        let actor = actor(&origin.call).ok_or_else(no_course)?;
        let course = self
            .shown(&[CourseId::from_uuid(id)])
            .await?
            .pop()
            .ok_or_else(no_course)?;
        if self
            .courses
            .sees(&actor, ScopeId::from_uuid(course.scope))
            .await?
        {
            Ok(course)
        } else {
            Err(no_course())
        }
    }

    async fn course_of(&self, origin: &Origin, scope: Uuid) -> Result<Course> {
        let actor = actor(&origin.call).ok_or_else(no_course)?;
        let course = self
            .courses
            .whereabouts(&actor, &[ScopeId::from_uuid(scope)])
            .await?
            .pop()
            .and_then(|place| place.course)
            .ok_or_else(no_course)?;
        self.shown(&[course]).await?.pop().ok_or_else(no_course)
    }

    async fn courses(&self, origin: &Origin, after: Option<Uuid>) -> Result<Vec<Course>> {
        let Some(actor) = actor(&origin.call) else {
            return Ok(Vec::new());
        };
        let scopes: Vec<ScopeId> = self
            .access
            .taking_part(&actor)
            .await?
            .into_iter()
            .filter_map(|(scope, kind)| (kind == ScopeKind::Course).then_some(scope))
            .collect();
        let ids: BTreeSet<CourseId> = self
            .courses
            .whereabouts(&actor, &scopes)
            .await?
            .into_iter()
            .filter_map(|place| place.course)
            .collect();
        let page: Vec<CourseId> = ids
            .into_iter()
            .filter(|id| after.is_none_or(|after| id.as_uuid() > after))
            .take(PAGE / 2)
            .collect();
        self.shown(&page).await
    }

    async fn names(&self, origin: &Origin, accounts: &[Uuid]) -> Result<Vec<Person>> {
        let asked: Vec<PrincipalId> = accounts.iter().copied().map(PrincipalId::from_uuid).collect();
        let nameable = self.nameable(origin, &asked).await?;
        self.named(&nameable).await
    }

    async fn people(&self, origin: &Origin, course: Uuid, after: Option<Uuid>) -> Result<Vec<Person>> {
        let actor = actor(&origin.call).ok_or_else(no_course)?;
        let course = CourseId::from_uuid(self.course(origin, course).await?.id);
        self.enrol.require_reading(&actor, course).await?;
        let mut people = self.courses.participants_of(course).await?;
        people.sort_unstable();
        people.dedup();
        let page: Vec<PrincipalId> = people
            .into_iter()
            .filter(|p| after.is_none_or(|after| p.as_uuid() > after))
            .take(PAGE)
            .collect();
        self.named(&page).await
    }

    async fn send(&self, _: &Origin, request: Request) -> Result<Answer> {
        let outbound = self
            .outbound
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        outbound.send(request).await
    }
}

impl Campus {
    /// Some people with their names, in the order given.
    async fn named(&self, people: &[PrincipalId]) -> Result<Vec<Person>> {
        let mut names = self.users.names(people).await?;
        Ok(people
            .iter()
            .filter_map(|account| {
                Some(Person {
                    account: account.as_uuid(),
                    name: names.remove(account)?,
                })
            })
            .collect())
    }
}

/// A file as a plugin sees it.
fn kept(file: kampus_files::File) -> File {
    File {
        id: file.id.as_uuid(),
        name: file.name,
        media_type: file.media_type,
        size: u64::try_from(file.size).unwrap_or(0),
    }
}
