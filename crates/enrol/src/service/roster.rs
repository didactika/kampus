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

use std::collections::{HashMap, HashSet};

use kampus_access::Actor;
use kampus_common::{PageRequest, Result};
use kampus_courses::CourseId;
use kampus_identity::AccountId;
use sqlx::Row;

use super::enrolment::{COLUMNS, enrolment};
use crate::permissions::ENROLMENT_READ;
use crate::{CountedInstance, Enrol, Enrolment, EnrolmentId, InstanceId, Participant, People, Status, sql};

/// The most enrolments one read of the participants gives.
pub const ROSTER_LIMIT: u32 = 500;

/// An enrolment as a course counts and lists it.
struct Enrolled {
    /// The enrolment.
    id: uuid::Uuid,
    /// Its instance.
    instance: InstanceId,
    /// Its account.
    account: AccountId,
    /// Its status.
    status: Status,
}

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

    /// The enrolments of a course in the order they were made, every one or only the active ones, at most `limit` after
    /// one of them; needs `enrol.enrolment.read`.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission.
    pub async fn participants(
        &self,
        actor: &Actor,
        course: CourseId,
        active_only: bool,
        limit: u32,
        after: Option<EnrolmentId>,
    ) -> Result<Vec<Enrolment>> {
        self.require_reading(actor, course).await?;
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {e} e join {} i on i.id = e.instance_id
             where i.course_id = $1 and ($2::timestamptz is null or {})
               and ($3::uuid is null or (e.created_at, e.id) > (select l.created_at, l.id from {e} l where l.id = $3))
             order by e.created_at, e.id limit $4",
            self.table("instance"),
            super::participation::active("$2"),
            e = self.table("enrolment")
        )))
        .bind(course.as_uuid())
        .bind(active_only.then(|| self.now().as_offset_date_time()))
        .bind(after.map(|e| e.as_uuid()))
        .bind(i64::from(limit.clamp(1, ROSTER_LIMIT)))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(enrolment).collect())
    }

    /// As [`Enrol::participants`], with the names their people show and without deleted accounts, and with the enrolment
    /// the next read starts after when there are more.
    ///
    /// # Errors
    ///
    /// As [`Enrol::participants`].
    pub async fn named_participants(
        &self,
        actor: &Actor,
        course: CourseId,
        active_only: bool,
        limit: u32,
        after: Option<EnrolmentId>,
    ) -> Result<(Vec<Participant>, Option<EnrolmentId>)> {
        let limit = limit.clamp(1, ROSTER_LIMIT);
        let enrolments = self
            .participants(actor, course, active_only, limit, after)
            .await?;
        let full = u32::try_from(enrolments.len()).is_ok_and(|found| found == limit);
        let next = enrolments.last().map(|e| e.id).filter(|_| full);
        let ids: Vec<AccountId> = enrolments.iter().map(|e| e.account).collect();
        let deleted = self.users.deleted_among(&ids).await?;
        let names = self.users.names(&ids).await?;
        let people = enrolments
            .into_iter()
            .filter(|enrolment| !deleted.contains(&enrolment.account))
            .map(|enrolment| Participant {
                name: names.get(&enrolment.account).cloned().unwrap_or_default(),
                enrolment,
            })
            .collect();
        Ok((people, next))
    }

    /// The instances of a course, oldest first, each with how many people are enrolled through it; needs
    /// `enrol.instance.manage`.
    ///
    /// # Errors
    ///
    /// As [`Enrol::instances`].
    pub async fn counted_instances(&self, actor: &Actor, course: CourseId) -> Result<Vec<CountedInstance>> {
        let instances = self.instances(actor, course).await?;
        let enrolled = self.enrolled(course).await?;
        let mut counts: HashMap<InstanceId, usize> = HashMap::new();
        for line in &enrolled {
            *counts.entry(line.instance).or_default() += 1;
        }
        Ok(instances
            .into_iter()
            .map(|instance| CountedInstance {
                enrolments: counts.get(&instance.id).copied().unwrap_or_default(),
                instance,
            })
            .collect())
    }

    /// Every enrolment of a course without those of deleted accounts, with what counting and listing them needs.
    async fn enrolled(&self, course: CourseId) -> Result<Vec<Enrolled>> {
        let lines: Vec<Enrolled> = sqlx::query(sql(format!(
            "select e.id, e.instance_id, e.account_id, e.status from {} e join {} i on i.id = e.instance_id
             where i.course_id = $1",
            self.table("enrolment"),
            self.table("instance")
        )))
        .bind(course.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| Enrolled {
            id: r.get("id"),
            instance: InstanceId::from_uuid(r.get("instance_id")),
            account: AccountId::from_uuid(r.get("account_id")),
            status: Status::read(r.get("status")),
        })
        .collect();
        let accounts: Vec<AccountId> = lines.iter().map(|line| line.account).collect();
        let deleted = self.users.deleted_among(&accounts).await?;
        Ok(lines
            .into_iter()
            .filter(|line| !deleted.contains(&line.account))
            .collect())
    }

    /// A page of the enrolments of a course ordered by the names their people show: those of a status when one is given,
    /// whose name has every word of a search when there is one, ignoring case and accents, with how many there are in
    /// all and how many people the course has. Deleted accounts are left out.
    ///
    /// # Errors
    ///
    /// As [`Enrol::participants`], and `validation` for a cursor of another list.
    pub async fn participants_page(
        &self,
        actor: &Actor,
        course: CourseId,
        status: Option<Status>,
        search: Option<&str>,
        page: &PageRequest,
    ) -> Result<People> {
        self.require_reading(actor, course).await?;
        let enrolled = self.enrolled(course).await?;
        let people: HashSet<AccountId> = enrolled.iter().map(|line| line.account).collect();
        let lines: Vec<(uuid::Uuid, AccountId)> = enrolled
            .iter()
            .filter(|line| status.is_none_or(|status| line.status == status))
            .map(|line| (line.id, line.account))
            .collect();
        let found = self.users.page_by_name(&lines, search, page).await?;
        let mut enrolments = self
            .enrolments_by_id(found.lines.iter().map(|line| line.key).collect())
            .await?;
        Ok(People {
            items: found
                .lines
                .into_iter()
                .filter_map(|line| {
                    enrolments.remove(&line.key).map(|enrolment| Participant {
                        name: line.name,
                        enrolment,
                    })
                })
                .collect(),
            next: found.next,
            total: found.total,
            people: people.len(),
        })
    }

    /// Some enrolments, by their identifiers.
    async fn enrolments_by_id(&self, ids: Vec<uuid::Uuid>) -> Result<HashMap<uuid::Uuid, Enrolment>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} e join {} i on i.id = e.instance_id where e.id = any($1)",
            self.table("enrolment"),
            self.table("instance")
        )))
        .bind(ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(enrolment)
            .map(|enrolment| (enrolment.id.as_uuid(), enrolment))
            .collect())
    }
}
