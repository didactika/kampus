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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Reminding those who are expected to answer and did not: whoever runs the course asks for it, and a job tells them all
//! at once.

use std::collections::HashSet;

use kampus_access::{Actor, PrincipalId, ScopeKind};
use kampus_activities::{ModuleId, Window};
use kampus_common::{Clock, Error, ErrorKind, Result, SystemClock, Timestamp};
use kampus_events::Publish;
use kampus_module::ServiceContext;
use serde_json::json;
use uuid::Uuid;

use super::{Held, ROSTER, denied, person, sql};
use crate::Surveys;
use crate::events::REMINDED;
use crate::jobs::REMIND;
use crate::module::NAME;
use crate::permissions::RESPONSES_MANAGE;
use crate::settings::notifications::REMINDER;

/// How long after a reminder another may be sent.
const BETWEEN: time::Duration = time::Duration::hours(24);

/// Whether another reminder may be sent.
pub(super) fn may_again(last: Option<Timestamp>, now: Timestamp) -> bool {
    last.is_none_or(|last| now.as_offset_date_time() - last.as_offset_date_time() >= BETWEEN)
}

impl Surveys {
    /// Asks for those who did not answer to be reminded: everybody, or in separate groups, whoever reviews them. Needs
    /// `activity_survey.responses.manage`. It is done at most once a day, and never tells who they are.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`; and `conflict` (`activity_survey.closed`) when it is not open, or
    /// (`activity_survey.reminded_already`) less than a day after the last one.
    pub async fn remind(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<()> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let scope = opened.module.scope;
        self.access.require(actor, RESPONSES_MANAGE, scope).await?;
        let by = person(actor).ok_or_else(denied)?;
        let now = SystemClock.now();
        if !matches!(opened.values.window(now), Window::Open | Window::Late) {
            return Err(Error::conflict("activity_survey.closed"));
        }
        let mut tx = self.db.begin().await?;
        let last = self.kept_in(&mut tx, id, Held::Alone).await?.reminded_at;
        if !may_again(last.map(Timestamp::from_offset_date_time), now) {
            return Err(Error::conflict("activity_survey.reminded_already"));
        }
        sqlx::query(sql(format!(
            "update {} set reminded_at = $2 where course_module_id = $1",
            self.table("survey")
        )))
        .bind(id.as_uuid())
        .bind(now.as_offset_date_time())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let payload = json!({ "module": id, "by": by, "reminder": Uuid::now_v7() });
        self.tasks.enqueue_in(&mut tx, REMIND, &payload, None).await?;
        let told = json!({ "module": id, "course": opened.course });
        let mut event = Publish::new(REMINDED, Some(id.as_uuid()), told);
        event.scope = Some(scope.as_uuid());
        event.actor = Some(by.as_uuid());
        self.events.publish_in(&mut tx, event).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Tells those who did not answer yet that the survey waits for them, once for each reminder however many times it
    /// runs; returns how many it told. A survey that is gone, or that whoever asked no longer reads, tells nobody.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn tell_missing(
        &self,
        asker: &Actor,
        id: ModuleId,
        reminder: Uuid,
        services: &ServiceContext,
    ) -> Result<u64> {
        let opened = match self.activities.opened(asker, id, NAME, services).await {
            Ok(opened) => opened,
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied) => return Ok(0),
            Err(e) => return Err(e),
        };
        let (did, _) = self.took_part(id).await?;
        let mut missing = ROSTER.missing(&opened, &did, services).await?;
        let theirs = self
            .activities
            .reviewed(asker, RESPONSES_MANAGE, (opened.course, &opened.module), None)
            .await;
        match theirs {
            Ok(None) => {}
            Ok(Some(theirs)) => {
                let theirs: HashSet<Uuid> = theirs.into_iter().collect();
                missing.retain(|person: &PrincipalId| theirs.contains(&person.as_uuid()));
            }
            Err(e) if e.kind() == ErrorKind::PermissionDenied => return Ok(0),
            Err(e) => return Err(e),
        }
        let course = self.courses.course(opened.course).await?;
        let campus = self
            .access
            .path_of(course.scope)
            .await?
            .into_iter()
            .find(|above| above.kind == ScopeKind::Campus)
            .ok_or_else(|| Error::not_found("access.scope_not_found"))?
            .id;
        let payload = json!({
            "about": opened.module.title,
            "module": id,
            "course": opened.course,
            "course_name": course.full_name,
        });
        self.notify
            .notify_people(REMINDER, (campus, &missing), &payload, &reminder.to_string())
            .await
    }
}
