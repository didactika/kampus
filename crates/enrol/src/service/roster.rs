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
// @package   kampus-enrol
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The people of a course: every enrolment, and a page of them by name for lists of any size.

use kampus_access::Actor;
use kampus_common::{Cursor, Error, FieldError, Page, PageRequest, Result};
use kampus_courses::CourseId;
use kampus_courses::support::fold::{fold, words};

use super::enrolment::{COLUMNS, enrolment};
use crate::permissions::ENROLMENT_READ;
use crate::{Enrol, Enrolment, Participant, sql};

impl Enrol {
    /// Fails unless the actor may read the enrolments of a course.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course, `permission_denied` without `enrol.enrolment.read` there.
    pub async fn require_reading(&self, actor: &Actor, course: CourseId) -> Result<()> {
        let scope = self.courses.course(course).await?.scope;
        self.access.require(actor, ENROLMENT_READ, scope).await
    }

    /// The enrolments of a course, every one or only the active ones; needs `enrol.enrolment.read`.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission.
    pub async fn participants(
        &self,
        actor: &Actor,
        course: CourseId,
        active_only: bool,
    ) -> Result<Vec<Enrolment>> {
        self.require_reading(actor, course).await?;
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} e join {} i on i.id = e.instance_id
             where i.course_id = $1 and ($2::timestamptz is null or {})
             order by e.created_at, e.id",
            self.table("enrolment"),
            self.table("instance"),
            super::participation::active("$2")
        )))
        .bind(course.as_uuid())
        .bind(active_only.then(|| self.now().as_offset_date_time()))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(enrolment).collect())
    }

    /// The enrolments of a course with the names their people show, for the lists of participants.
    ///
    /// # Errors
    ///
    /// As [`Enrol::participants`].
    pub async fn named_participants(
        &self,
        actor: &Actor,
        course: CourseId,
        active_only: bool,
    ) -> Result<Vec<crate::Participant>> {
        let enrolments = self.participants(actor, course, active_only).await?;
        let ids: Vec<_> = enrolments.iter().map(|e| e.account).collect();
        let names = self.users.names(&ids).await?;
        Ok(enrolments
            .into_iter()
            .map(|enrolment| crate::Participant {
                name: names.get(&enrolment.account).cloned().unwrap_or_default(),
                enrolment,
            })
            .collect())
    }

    /// A page of the enrolments of a course ordered by the names their people show, those whose name has every word of a
    /// search when there is one, ignoring case and accents.
    ///
    /// # Errors
    ///
    /// As [`Enrol::participants`], and `validation` for a cursor of another list.
    pub async fn participants_page(
        &self,
        actor: &Actor,
        course: CourseId,
        active_only: bool,
        search: Option<&str>,
        page: &PageRequest,
    ) -> Result<Page<Participant>> {
        let after = page
            .after()
            .map(|cursor| serde_json::from_slice::<Place>(cursor.as_bytes()))
            .transpose()
            .map_err(|_| {
                Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")])
            })?;
        let words = words(search.unwrap_or_default());
        let mut found: Vec<(Place, Participant)> = self
            .named_participants(actor, course, active_only)
            .await?
            .into_iter()
            .map(|p| ((fold(&p.name), p.enrolment.id.as_uuid()), p))
            .filter(|((name, _), _)| words.iter().all(|w| name.contains(w.as_str())))
            .filter(|(place, _)| after.as_ref().is_none_or(|after| place > after))
            .collect();
        found.sort_by(|(one, _), (other, _)| one.cmp(other));
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let more = found.len() > limit;
        found.truncate(limit);
        let next = match found.last().filter(|_| more) {
            Some((place, _)) => {
                Some(Cursor::from_bytes(serde_json::to_vec(place).map_err(|e| {
                    Error::internal("enrol.cursor_unwritable").with_source(e)
                })?))
            }
            None => None,
        };
        Ok(Page {
            items: found.into_iter().map(|(_, participant)| participant).collect(),
            next,
        })
    }
}

/// The place of an enrolment in the list by name: the name, folded, and the enrolment.
type Place = (String, uuid::Uuid);
