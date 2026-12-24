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

//! The ways into a course a person may take by themselves, with what each asks of them, and the requests of theirs
//! that wait for a decision.

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::CourseId;
use kampus_courses::permissions::GUEST_VIEW;
use serde::Serialize;
use sqlx::Row;

use super::instant;
use super::participation::active;
use crate::permissions::{ENROLMENT_READ, SELF};
use crate::{Enrol, InstanceId, RequestId, sql};

/// Whether a way in can be taken now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WayState {
    /// It can.
    Open,
    /// It opens later.
    NotYet,
    /// It has no places left.
    Full,
}

/// A way into a course a person may take by themselves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct WayIn {
    /// The enrolment instance to enrol through.
    pub instance: InstanceId,
    /// Its name.
    pub name: String,
    /// Whether it asks for a key.
    pub needs_key: bool,
    /// Whether someone decides before the person is in.
    pub needs_approval: bool,
    /// Whether it can be taken now.
    pub state: WayState,
    /// When it opens, when that is still to come.
    pub opens_at: Option<Timestamp>,
    /// When it closes.
    pub closes_at: Option<Timestamp>,
    /// How many days the enrolment lasts, when it ends.
    pub days: Option<i32>,
}

/// The way into a course for guests, who read its content without enrolling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct GuestWay {
    /// Its name.
    pub name: String,
    /// Whether it can be taken now.
    pub state: WayState,
    /// When it opens, when that is still to come.
    pub opens_at: Option<Timestamp>,
    /// When it closes.
    pub closes_at: Option<Timestamp>,
    /// Whether the caller has to sign in first: the campus lets in as guests only people with an account.
    pub needs_account: bool,
}

/// A course a person must complete before joining another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Missing {
    /// The course.
    pub course: CourseId,
    /// Its full name.
    pub name: String,
}

/// What a person finds at the door of a course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Door {
    /// Whether they take part in it now.
    pub enrolled: bool,
    /// Their request that waits for a decision, if any.
    pub request: Option<RequestId>,
    /// The courses they must complete first.
    pub missing: Vec<Missing>,
    /// The ways in they may take by themselves; none for someone who takes part, who runs the course or may not enrol
    /// themselves.
    pub ways: Vec<WayIn>,
    /// The way in for guests, when the course has one the caller may use; none for someone who takes part or runs the course.
    pub guest: Option<GuestWay>,
}

/// A request of a person that waits for a decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct OwnRequest {
    /// The request.
    pub id: RequestId,
    /// The course.
    pub course: CourseId,
    /// The full name of the course.
    pub course_name: String,
    /// What the person wrote.
    pub message: Option<String>,
    /// When they asked.
    pub created_at: Option<Timestamp>,
}

/// The person behind an actor. Whoever sees a scope as another role has no door nor requests there: those are of a
/// person, not of a role.
fn person(actor: &Actor) -> Result<PrincipalId> {
    match actor {
        Actor::Principal(p) => Ok(*p),
        Actor::ViewAs(..) => Err(Error::permission_denied("access.view_as_limit")),
        Actor::Visitor(_) => Err(Error::permission_denied("enrol.sign_in_required")),
    }
}

impl Enrol {
    /// What the actor finds at the door of a course: whether they are in, what they must do first and the ways in
    /// they may take. Whoever sees its participants runs it, and is offered none.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not see.
    pub async fn door(&self, actor: &Actor, course: CourseId) -> Result<Door> {
        let scope = self.courses.course(course).await?.scope;
        if !self.courses.sees(actor, scope).await? {
            return Err(Error::not_found("courses.course_not_found"));
        }
        let Ok(account) = person(actor) else {
            return Ok(Door {
                enrolled: false,
                request: None,
                missing: Vec::new(),
                ways: Vec::new(),
                guest: self.guest_way(actor, course, scope).await?,
            });
        };
        let found = sqlx::query(sql(format!(
            "select exists (select 1 from {enrolment} e join {instance} i on i.id = e.instance_id
                 where i.course_id = $1 and e.account_id = $2 and {active}) as enrolled,
             (select r.id from {request} r join {instance} i on i.id = r.instance_id
                 where i.course_id = $1 and r.account_id = $2 and r.state = 'pending'
                 order by r.created_at limit 1) as request",
            enrolment = self.table("enrolment"),
            instance = self.table("instance"),
            request = self.table("request"),
            active = active("$3")
        )))
        .bind(course.as_uuid())
        .bind(account.as_uuid())
        .bind(self.now().as_offset_date_time())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let enrolled: bool = found.get("enrolled");
        let request = found
            .get::<Option<uuid::Uuid>, _>("request")
            .map(RequestId::from_uuid);
        let settled = enrolled || self.access.check(actor, ENROLMENT_READ, scope).await?.allowed;
        let guest = if settled {
            None
        } else {
            self.guest_way(actor, course, scope).await?
        };
        if settled || !self.access.check(actor, SELF, scope).await?.allowed {
            return Ok(Door {
                enrolled,
                request,
                missing: Vec::new(),
                ways: Vec::new(),
                guest,
            });
        }
        let mut missing = Vec::new();
        if let Some(gate) = &self.gate {
            for id in gate.missing(course, account).await? {
                missing.push(Missing {
                    course: id,
                    name: self.courses.course(id).await?.full_name,
                });
            }
        }
        Ok(Door {
            enrolled,
            request,
            missing,
            ways: self.ways_into(course).await?,
            guest,
        })
    }

    /// The way in for guests of a course, as it is now: one that is open before one still to open; none when the course
    /// has none or the actor may not come in as a guest, signed in or not.
    async fn guest_way(&self, actor: &Actor, course: CourseId, scope: ScopeId) -> Result<Option<GuestWay>> {
        let row = sqlx::query(sql(format!(
            "select i.name, i.open_from, i.open_until, (i.open_from is not null and i.open_from > $2) as early
             from {} i where i.course_id = $1 and i.method_code = $3 and i.enabled
                 and (i.open_until is null or $2 < i.open_until)
             order by early, i.open_from nulls first, i.name limit 1",
            self.table("instance")
        )))
        .bind(course.as_uuid())
        .bind(self.now().as_offset_date_time())
        .bind(crate::Method::Guest.as_str())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let admitted = self.access.check(actor, GUEST_VIEW, scope).await?.allowed;
        let visitor = matches!(actor, Actor::Visitor(_));
        if !admitted && !visitor {
            return Ok(None);
        }
        let early: bool = row.get("early");
        Ok(Some(GuestWay {
            name: row.get("name"),
            state: if early { WayState::NotYet } else { WayState::Open },
            opens_at: instant(&row, "open_from").filter(|_| early),
            closes_at: instant(&row, "open_until"),
            needs_account: !admitted,
        }))
    }

    /// The ways into a course people take by themselves, each as it is now; one that closed is left out.
    async fn ways_into(&self, course: CourseId) -> Result<Vec<WayIn>> {
        let rows = sqlx::query(sql(format!(
            "select i.id, i.name, i.requires_approval, i.open_from, i.open_until, i.default_days,
                 exists (select 1 from {} k where k.instance_id = i.id) as needs_key,
                 (i.open_from is not null and i.open_from > $2) as early,
                 (i.capacity is not null and
                     (select count(*) from {} e where e.instance_id = i.id) >= i.capacity) as taken
             from {} i where i.course_id = $1 and i.method_code = $3 and i.enabled
                 and (i.open_until is null or $2 < i.open_until)
             order by i.name, i.id",
            self.table("self_key"),
            self.table("enrolment"),
            self.table("instance")
        )))
        .bind(course.as_uuid())
        .bind(self.now().as_offset_date_time())
        .bind(crate::Method::SelfEnrol.as_str())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| {
                let early: bool = r.get("early");
                WayIn {
                    instance: InstanceId::from_uuid(r.get("id")),
                    name: r.get("name"),
                    needs_key: r.get("needs_key"),
                    needs_approval: r.get("requires_approval"),
                    state: if early {
                        WayState::NotYet
                    } else if r.get("taken") {
                        WayState::Full
                    } else {
                        WayState::Open
                    },
                    opens_at: instant(r, "open_from").filter(|_| early),
                    closes_at: instant(r, "open_until"),
                    days: r.get("default_days"),
                }
            })
            .collect())
    }

    /// The requests of the actor that wait for a decision, the oldest first.
    ///
    /// # Errors
    ///
    /// `permission_denied` for a visitor.
    pub async fn own_requests(&self, actor: &Actor) -> Result<Vec<OwnRequest>> {
        let account = person(actor)?;
        let rows = sqlx::query(sql(format!(
            "select r.id, i.course_id, r.message, r.created_at from {} r join {} i on i.id = r.instance_id
             where r.account_id = $1 and r.state = 'pending' order by r.created_at, r.id",
            self.table("request"),
            self.table("instance")
        )))
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let courses: Vec<CourseId> = rows
            .iter()
            .map(|r| CourseId::from_uuid(r.get("course_id")))
            .collect();
        let names = self.courses.names_of(&courses).await?;
        Ok(rows
            .iter()
            .zip(courses)
            .filter_map(|(r, course)| {
                Some(OwnRequest {
                    id: RequestId::from_uuid(r.get("id")),
                    course,
                    course_name: names.get(&course)?.clone(),
                    message: r.get("message"),
                    created_at: instant(r, "created_at"),
                })
            })
            .collect())
    }
}
