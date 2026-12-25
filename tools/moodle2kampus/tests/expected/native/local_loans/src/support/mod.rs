// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the functions of the plugin ask Kampus for.

use bytes::Bytes;
use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::CourseId;
use kampus_events::{Events, Publish};
use kampus_settings::Settings;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::Loans;
use crate::settings::caches::Kept;
use kampus_module::Event;

/// What an event says that something of it is, by its identifier.
pub(crate) fn carried(event: &Event, field: &str) -> Result<Uuid> {
    event
        .payload
        .get(field)
        .and_then(Value::as_str)
        .and_then(|text| Uuid::parse_str(text).ok())
        .ok_or_else(|| Error::internal("local_loans.event_incomplete").with_param("field", field))
}

/// An instant some seconds after another one, or before it when they are negative, among those a date holds.
pub(crate) fn later(instant: Timestamp, seconds: i64) -> Timestamp {
    let first = time::OffsetDateTime::UNIX_EPOCH - time::Duration::days(719_162);
    let moved = instant
        .as_offset_date_time()
        .saturating_add(time::Duration::seconds(seconds));
    Timestamp::from_offset_date_time(moved.max(first))
}

/// The account of whoever asks.
pub(crate) fn person(actor: &Actor) -> Result<Uuid> {
    match actor {
        Actor::Principal(principal) | Actor::ViewAs(principal, _) => Ok(principal.as_uuid()),
        Actor::Visitor(_) => Err(Error::unauthenticated("local_loans.sign_in")),
    }
}

/// The answer of a function nobody has written yet, with what it was in the plugin.
pub(crate) fn waiting<T>(source: &str) -> std::future::Ready<Result<T>> {
    std::future::ready(Err(
        Error::unavailable("local_loans.not_written").with_param("source", source)
    ))
}

impl Loans {
    /// The present.
    #[must_use]
    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }

    /// The scope of the whole campus of an installation: its platform.
    ///
    /// # Errors
    ///
    /// `not_found` (`local_loans.platform_missing`) before the installation has one.
    pub async fn platform(&self) -> Result<ScopeId> {
        self.access
            .platform()
            .await?
            .ok_or_else(|| Error::not_found("local_loans.platform_missing"))
    }

    /// Fails unless somebody may do something in a scope.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission.
    pub async fn require(&self, actor: &Actor, permission: &str, scope: ScopeId) -> Result<()> {
        self.access.require(actor, permission, scope).await
    }

    /// Whether somebody may do something in a scope.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn may(&self, actor: &Actor, permission: &str, scope: ScopeId) -> Result<bool> {
        Ok(self.access.check(actor, permission, scope).await?.allowed)
    }

    /// The scope of a course.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course.
    pub async fn course_scope(&self, course: Uuid) -> Result<ScopeId> {
        Ok(self.courses.course(CourseId::from_uuid(course)).await?.scope)
    }

    /// Whether somebody takes part in a course.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn takes_part(&self, course: Uuid, account: Uuid) -> Result<bool> {
        self.courses
            .takes_part(CourseId::from_uuid(course), PrincipalId::from_uuid(account))
            .await
    }

    /// Fails unless somebody is let into the course of a scope.
    ///
    /// # Errors
    ///
    /// `permission_denied` for who is not.
    pub async fn enter(&self, actor: &Actor, scope: ScopeId) -> Result<()> {
        if self.courses.enters(actor, scope).await? {
            Ok(())
        } else {
            Err(Error::permission_denied("local_loans.not_let_in"))
        }
    }

    /// Whether a setting is on in a scope.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn setting_on(&self, key: &str, scope: ScopeId) -> Result<bool> {
        Ok(self.setting(key, scope).await?.as_bool().unwrap_or_default())
    }

    /// The number of a setting in a scope.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn setting_number(&self, key: &str, scope: ScopeId) -> Result<i64> {
        Ok(self.setting(key, scope).await?.as_i64().unwrap_or_default())
    }

    /// The value of a setting in a scope, with that of what holds it when it has none.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn setting(&self, key: &str, scope: ScopeId) -> Result<Value> {
        Ok(Settings::new(self.db.clone(), self.access.clone())
            .resolve(key, scope)
            .await?
            .value)
    }

    /// Tells a person something, once for each cause.
    ///
    /// # Errors
    ///
    /// `validation` for a type the plugin does not declare.
    pub async fn tell(&self, code: &str, account: Uuid, payload: Value, cause: &str) -> Result<()> {
        self.notify
            .notify(code, PrincipalId::from_uuid(account), payload, Some(cause))
            .await
            .map(drop)
    }

    /// Publishes an event with the change it tells: with the transaction of the change, or not at all.
    ///
    /// # Errors
    ///
    /// `validation` for an event the plugin does not declare or a payload without its fields.
    pub async fn publish_in(&self, conn: &mut PgConnection, event: Publish<'_>) -> Result<()> {
        Events::new(self.db.clone())
            .publish_in(conn, event)
            .await
            .map(drop)
    }

    /// What a cache keeps under a key.
    ///
    /// # Errors
    ///
    /// `unavailable` when the cache fails.
    pub async fn kept(&self, place: Kept, key: &str) -> Result<Option<Bytes>> {
        self.cache.get(place.namespace, key).await
    }

    /// Keeps something in a cache.
    ///
    /// # Errors
    ///
    /// `unavailable` when the cache fails.
    pub async fn keep(&self, place: Kept, key: &str, value: Bytes) -> Result<()> {
        self.cache.set(place.namespace, key, value, place.lasts).await
    }

    /// Forgets what a cache keeps under a key.
    ///
    /// # Errors
    ///
    /// `unavailable` when the cache fails.
    pub async fn forget(&self, place: Kept, key: &str) -> Result<()> {
        self.cache.delete(place.namespace, key).await
    }
}
