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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Groups and group sets of a course: only participants are members, a group limited to a section takes
//! only people who see it, and a membership a module added is removed only by that module.

use std::collections::BTreeMap;

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, FieldError, Result};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::{check_version, optional, required, taken, valid};
use crate::permissions::{GROUPS_ACCESS_ALL, GROUPS_MANAGE};
use crate::{
    Course, CourseId, Courses, Entrance, Group, GroupFields, GroupId, GroupSet, GroupSetId, GroupVisibility,
    Member, MemberOrigin, SectionId, sql,
};

/// The columns of a group, as read.
const COLUMNS: &str = "id, course_id, section_id, name, code, description, visibility, version";

/// The origin of a membership added by a person.
const MANUAL: &str = "manual";

/// A group from its row.
fn group(row: &PgRow) -> Group {
    Group {
        id: GroupId::from_uuid(row.get("id")),
        course: CourseId::from_uuid(row.get("course_id")),
        section: row
            .get::<Option<uuid::Uuid>, _>("section_id")
            .map(SectionId::from_uuid),
        name: row.get("name"),
        code: row.get("code"),
        description: row.get("description"),
        visibility: GroupVisibility::read(row.get::<String, _>("visibility").as_str()),
        version: row.get("version"),
    }
}

/// Checks the fields of a group, every problem at once.
fn checked(fields: GroupFields) -> Result<GroupFields> {
    let mut problems = Vec::new();
    let name = required("name", &fields.name, &mut problems);
    valid("courses.group_invalid", problems)?;
    Ok(GroupFields {
        name,
        code: optional(fields.code),
        description: optional(fields.description),
        section: fields.section,
        visibility: fields.visibility,
    })
}

/// Checks the name of a module that owns memberships.
fn module_origin(module: &str) -> Result<&str> {
    let valid = module != MANUAL
        && module.starts_with(|c: char| c.is_ascii_lowercase())
        && module
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if valid {
        Ok(module)
    } else {
        Err(Error::validation(
            "courses.member_origin_invalid",
            vec![FieldError::new("module", "name")],
        ))
    }
}

/// A section of another course answered as a field error.
fn section_of_course(error: Error) -> Error {
    if error.code() == "db.foreign_key_violation" {
        Error::validation(
            "courses.group_section_invalid",
            vec![FieldError::new("section", "course")],
        )
    } else {
        error
    }
}

/// Something of a group that is not to be lost answered as a conflict.
fn in_use(error: Error) -> Error {
    if error.code() == "db.foreign_key_violation" {
        Error::conflict("courses.group_in_use")
    } else {
        error
    }
}

impl Courses {
    /// Creates a group in a course, limited to one of its sections when given; needs
    /// `courses.groups.manage` in the course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` for invalid fields or a section of another
    /// course, `conflict` for a name or code in use in the course, or (`customise.feature_off`) where groups
    /// are turned off.
    pub async fn create_group(&self, actor: &Actor, course: CourseId, fields: GroupFields) -> Result<Group> {
        let fields = checked(fields)?;
        let course = self.course(course).await?;
        self.access.require(actor, GROUPS_MANAGE, course.scope).await?;
        self.require_feature(crate::settings::customise::GROUPS_FEATURE, course.scope)
            .await?;
        let row = sqlx::query(sql(format!(
            "insert into {} (id, course_id, section_id, name, code, description, visibility)
             values ($1, $2, $3, $4, $5, $6, $7) returning {COLUMNS}",
            self.table("group")
        )))
        .bind(GroupId::generate().as_uuid())
        .bind(course.id.as_uuid())
        .bind(fields.section.map(|s| s.as_uuid()))
        .bind(&fields.name)
        .bind(&fields.code)
        .bind(&fields.description)
        .bind(fields.visibility.as_str())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map_err(section_of_course)
        .map_err(taken("courses.group_name_taken"))?;
        Ok(group(&row))
    }

    /// A group, as stored.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown group.
    pub async fn group(&self, id: GroupId) -> Result<Group> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.read_group_in(&mut conn, id, false).await
    }

    /// A group, as stored, read on a connection the caller holds, such as the transaction of a change.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown group.
    pub async fn group_in(&self, conn: &mut PgConnection, id: GroupId) -> Result<Group> {
        self.read_group_in(conn, id, false).await
    }

    /// The groups of a course the actor sees: every group with `courses.groups.access_all`; otherwise the
    /// groups shown to everyone, and those the actor belongs to unless they are shown to nobody.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course or one the actor does not see.
    pub async fn groups(&self, actor: &Actor, course: CourseId) -> Result<Vec<Group>> {
        let course = self.course(course).await?;
        if self.entrance(actor, course.scope).await? != Some(Entrance::Member) {
            return Err(Error::not_found("courses.course_not_found"));
        }
        let all = self
            .access
            .check(actor, GROUPS_ACCESS_ALL, course.scope)
            .await?
            .allowed;
        let me = match actor {
            Actor::Principal(p) => Some(p.as_uuid()),
            _ => None,
        };
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {groups} g where course_id = $1 and ($2 or visibility = 'everyone'
             or (visibility in ('members', 'own_only') and exists (
                 select 1 from {members} m where m.group_id = g.id and m.account_id = $3)))
             order by lower(name), id",
            groups = self.table("group"),
            members = self.table("group_member")
        )))
        .bind(course.id.as_uuid())
        .bind(all)
        .bind(me)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(group).collect())
    }

    /// Changes the fields of a group; needs `courses.groups.manage` in its course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` for invalid fields,
    /// `precondition_failed` when it changed since it was read, `conflict` for a name or code in use.
    pub async fn update_group(
        &self,
        actor: &Actor,
        id: GroupId,
        fields: GroupFields,
        expected_version: Option<i32>,
    ) -> Result<Group> {
        let fields = checked(fields)?;
        let mut tx = self.db.begin().await?;
        let stored = self.read_group_in(&mut tx, id, true).await?;
        let course = self.read_course_in(&mut tx, stored.course, false).await?;
        self.access
            .require_in(&mut tx, actor, GROUPS_MANAGE, course.scope)
            .await?;
        check_version(expected_version, stored.version, "courses.group_changed")?;
        let row = sqlx::query(sql(format!(
            "update {} set section_id = $2, name = $3, code = $4, description = $5, visibility = $6,
             version = version + 1 where id = $1 returning {COLUMNS}",
            self.table("group")
        )))
        .bind(id.as_uuid())
        .bind(fields.section.map(|s| s.as_uuid()))
        .bind(&fields.name)
        .bind(&fields.code)
        .bind(&fields.description)
        .bind(fields.visibility.as_str())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)
        .map_err(section_of_course)
        .map_err(taken("courses.group_name_taken"))?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(group(&row))
    }

    /// Deletes a group with its memberships and what other modules keep only for it, such as its exceptions or its
    /// events; needs `courses.groups.manage` in its course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `precondition_failed` when it changed since it was read,
    /// `conflict` (`courses.group_in_use`) while a module keeps something of the group that is not to be lost, such as
    /// what its members did together.
    pub async fn delete_group(
        &self,
        actor: &Actor,
        id: GroupId,
        expected_version: Option<i32>,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let stored = self.read_group_in(&mut tx, id, true).await?;
        let course = self.read_course_in(&mut tx, stored.course, false).await?;
        self.access
            .require_in(&mut tx, actor, GROUPS_MANAGE, course.scope)
            .await?;
        check_version(expected_version, stored.version, "courses.group_changed")?;
        sqlx::query(sql(format!("delete from {} where id = $1", self.table("group"))))
            .bind(id.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)
            .map_err(in_use)?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Checks that a group may be chosen for group mode: its members must be able to see it.
    ///
    /// # Errors
    ///
    /// `validation` (`courses.group_mode_group_invalid`) for a group shown to each member only or to
    /// nobody.
    pub fn check_group_mode_group(group: &Group) -> Result<()> {
        if group.visibility.allows_group_mode() {
            Ok(())
        } else {
            Err(Error::validation(
                "courses.group_mode_group_invalid",
                vec![FieldError::new("group", "visibility")],
            ))
        }
    }

    /// Adds a person to a group by hand; needs `courses.groups.manage` in its course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` (`courses.member_not_participant`) for
    /// someone who does not take part in the course or does not see the group's section.
    pub async fn add_member(&self, actor: &Actor, group: GroupId, account: PrincipalId) -> Result<()> {
        self.add_member_from(Some(actor), group, account, MANUAL).await
    }

    /// Adds a membership of an origin, when the actor, if there is one, manages the groups of the course.
    async fn add_member_from(
        &self,
        actor: Option<&Actor>,
        group: GroupId,
        account: PrincipalId,
        origin: &str,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        if let Some(actor) = actor {
            let course = self.read_group_in(&mut tx, group, false).await?.course;
            let scope = self.read_course_in(&mut tx, course, false).await?.scope;
            self.access
                .require_in(&mut tx, actor, GROUPS_MANAGE, scope)
                .await?;
        }
        self.insert_member_in(&mut tx, group, account, origin).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Removes the membership a person added by hand. One a module added, such as an enrolment, is removed where it
    /// comes from.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `courses.groups.manage`, `conflict` (`courses.member_owned`, with the `module`
    /// it comes from) when the person is in the group only through a module.
    pub async fn remove_member(&self, actor: &Actor, group: GroupId, account: PrincipalId) -> Result<()> {
        let (group, course) = self.group_and_course(group).await?;
        self.access.require(actor, GROUPS_MANAGE, course.scope).await?;
        if self.delete_member(group.id, account, MANUAL).await? {
            return Ok(());
        }
        let owner: Option<String> = sqlx::query_scalar(sql(format!(
            "select origin from {} where group_id = $1 and account_id = $2 order by origin limit 1",
            self.table("group_member")
        )))
        .bind(group.id.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        match owner {
            Some(module) => Err(Error::conflict("courses.member_owned").with_param("module", module)),
            None => Ok(()),
        }
    }

    /// Adds a membership that a module owns on behalf of an actor, such as a rule acting as its owner;
    /// needs `courses.groups.manage` in the course of the group, and only that module removes it.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` for an invalid module name or someone who
    /// does not take part in the course.
    pub async fn add_member_for(
        &self,
        actor: &Actor,
        module: &str,
        group: GroupId,
        account: PrincipalId,
    ) -> Result<()> {
        self.add_member_from(Some(actor), group, account, module_origin(module)?)
            .await
    }

    /// Adds a membership that a module owns, such as enrolment; only that module removes it.
    ///
    /// # Errors
    ///
    /// `validation` for an invalid module name or someone who does not take part in the course.
    pub async fn add_module_member(&self, module: &str, group: GroupId, account: PrincipalId) -> Result<()> {
        self.add_member_from(None, group, account, module_origin(module)?)
            .await
    }

    /// As [`Courses::add_module_member`], in the caller's transaction, so the membership comes with what gives it, such
    /// as an enrolment made in it.
    ///
    /// # Errors
    ///
    /// As [`Courses::add_module_member`].
    pub async fn add_module_member_in(
        &self,
        conn: &mut PgConnection,
        module: &str,
        group: GroupId,
        account: PrincipalId,
    ) -> Result<()> {
        self.insert_member_in(conn, group, account, module_origin(module)?)
            .await
    }

    /// Removes memberships a module owns in the caller's transaction, so they go with what gave them.
    ///
    /// # Errors
    ///
    /// `validation` for an invalid module name.
    pub async fn remove_module_members_in(
        &self,
        conn: &mut PgConnection,
        module: &str,
        members: &[(GroupId, PrincipalId)],
    ) -> Result<()> {
        let origin = module_origin(module)?;
        let groups: Vec<uuid::Uuid> = members.iter().map(|(g, _)| g.as_uuid()).collect();
        let accounts: Vec<uuid::Uuid> = members.iter().map(|(_, a)| a.as_uuid()).collect();
        sqlx::query(sql(format!(
            "delete from {} m using unnest($1::uuid[], $2::uuid[]) as gone(group_id, account_id)
             where m.group_id = gone.group_id and m.account_id = gone.account_id and m.origin = $3",
            self.table("group_member")
        )))
        .bind(&groups)
        .bind(&accounts)
        .bind(origin)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Removes a membership a module owns.
    ///
    /// # Errors
    ///
    /// `validation` for an invalid module name.
    pub async fn remove_module_member(
        &self,
        module: &str,
        group: GroupId,
        account: PrincipalId,
    ) -> Result<()> {
        let origin = module_origin(module)?;
        self.delete_member(group, account, origin).await.map(drop)
    }

    /// The members of a group the actor sees: all of them with `courses.groups.access_all`, or when the
    /// group is shown to everyone, or to its members and the actor is one; only the actor when it is shown
    /// to each member only.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown group or one of a course the actor does not see.
    pub async fn members(&self, actor: &Actor, group: GroupId) -> Result<Vec<Member>> {
        let (group, course) = self.group_and_course(group).await?;
        if self.entrance(actor, course.scope).await? != Some(Entrance::Member) {
            return Err(Error::not_found("courses.group_not_found"));
        }
        let rows = sqlx::query(sql(format!(
            "select account_id, origin from {} where group_id = $1 order by added_at, account_id, origin",
            self.table("group_member")
        )))
        .bind(group.id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let members: Vec<Member> = rows
            .iter()
            .map(|r| Member {
                account: PrincipalId::from_uuid(r.get("account_id")),
                origin: match r.get::<String, _>("origin") {
                    o if o == MANUAL => MemberOrigin::Manual,
                    module => MemberOrigin::Module(module),
                },
            })
            .collect();
        if self
            .access
            .check(actor, GROUPS_ACCESS_ALL, course.scope)
            .await?
            .allowed
        {
            return Ok(members);
        }
        let me = match actor {
            Actor::Principal(p) => Some(*p),
            _ => None,
        };
        let member = members.iter().any(|m| Some(m.account) == me);
        Ok(match group.visibility {
            GroupVisibility::Everyone => members,
            GroupVisibility::Members if member => members,
            GroupVisibility::OwnOnly => members.into_iter().filter(|m| Some(m.account) == me).collect(),
            GroupVisibility::Members | GroupVisibility::Nobody => Vec::new(),
        })
    }

    /// Creates a group set in a course; needs `courses.groups.manage` there.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` for an empty name, `conflict` for a name
    /// in use in the course.
    pub async fn create_group_set(
        &self,
        actor: &Actor,
        course: CourseId,
        name: &str,
        code: Option<String>,
    ) -> Result<GroupSet> {
        let mut problems = Vec::new();
        let name = required("name", name, &mut problems);
        valid("courses.group_set_invalid", problems)?;
        let course = self.course(course).await?;
        self.access.require(actor, GROUPS_MANAGE, course.scope).await?;
        let id = GroupSetId::generate();
        let code = optional(code);
        sqlx::query(sql(format!(
            "insert into {} (id, course_id, name, code) values ($1, $2, $3, $4)",
            self.table("group_set")
        )))
        .bind(id.as_uuid())
        .bind(course.id.as_uuid())
        .bind(&name)
        .bind(&code)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map_err(taken("courses.group_set_name_taken"))?;
        Ok(GroupSet {
            id,
            course: course.id,
            name,
            code,
            groups: Vec::new(),
        })
    }

    /// Gives a group set another name and code; needs `courses.groups.manage` in its course.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown set, `permission_denied` without the permission, `validation` for an empty
    /// name, `conflict` for a name in use in the course.
    pub async fn update_group_set(
        &self,
        actor: &Actor,
        set: GroupSetId,
        name: &str,
        code: Option<String>,
    ) -> Result<GroupSet> {
        let mut problems = Vec::new();
        let name = required("name", name, &mut problems);
        valid("courses.group_set_invalid", problems)?;
        let course = self.set_course(set).await?;
        let mut tx = self.db.begin().await?;
        self.access
            .require_in(&mut tx, actor, GROUPS_MANAGE, course.scope)
            .await?;
        sqlx::query(sql(format!(
            "update {} set name = $2, code = $3 where id = $1",
            self.table("group_set")
        )))
        .bind(set.as_uuid())
        .bind(&name)
        .bind(optional(code))
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)
        .map_err(taken("courses.group_set_name_taken"))?;
        let set = self.group_set_in(&mut tx, set).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(set)
    }

    /// Deletes a group set. Its groups stay, with their members; needs `courses.groups.manage` in its course.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown set, `permission_denied` without the permission.
    pub async fn delete_group_set(&self, actor: &Actor, set: GroupSetId) -> Result<()> {
        let course = self.set_course(set).await?;
        let mut tx = self.db.begin().await?;
        self.access
            .require_in(&mut tx, actor, GROUPS_MANAGE, course.scope)
            .await?;
        sqlx::query(sql(format!(
            "delete from {} where id = $1",
            self.table("group_set")
        )))
        .bind(set.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Puts a group of the same course in a set, once; needs `courses.groups.manage` in the course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` for a group of another course.
    pub async fn add_to_set(&self, actor: &Actor, set: GroupSetId, group: GroupId) -> Result<()> {
        let course = self.set_course(set).await?;
        self.access.require(actor, GROUPS_MANAGE, course.scope).await?;
        sqlx::query(sql(format!(
            "insert into {} (set_id, group_id, course_id) values ($1, $2, $3) on conflict do nothing",
            self.table("group_set_group")
        )))
        .bind(set.as_uuid())
        .bind(group.as_uuid())
        .bind(course.id.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map_err(|e| {
            if e.code() == "db.foreign_key_violation" {
                Error::validation(
                    "courses.group_set_group_invalid",
                    vec![FieldError::new("group", "course")],
                )
            } else {
                e
            }
        })
        .map(drop)
    }

    /// Takes a group out of a set; needs `courses.groups.manage` in the course.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission.
    pub async fn remove_from_set(&self, actor: &Actor, set: GroupSetId, group: GroupId) -> Result<()> {
        let course = self.set_course(set).await?;
        self.access.require(actor, GROUPS_MANAGE, course.scope).await?;
        sqlx::query(sql(format!(
            "delete from {} where set_id = $1 and group_id = $2",
            self.table("group_set_group")
        )))
        .bind(set.as_uuid())
        .bind(group.as_uuid())
        .execute(self.db.pool())
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// The group sets of a course with their groups; needs `courses.groups.manage` there.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `not_found` for an unknown course.
    pub async fn group_sets(&self, actor: &Actor, course: CourseId) -> Result<Vec<GroupSet>> {
        let scope = self.course(course).await?.scope;
        self.access
            .require_while_frozen(actor, GROUPS_MANAGE, scope)
            .await?;
        let rows = sqlx::query(sql(format!(
            "select s.id, s.name, s.code, coalesce(array_agg(g.group_id order by g.group_id)
             filter (where g.group_id is not null), '{{}}') as groups
             from {} s left join {} g on g.set_id = s.id where s.course_id = $1
             group by s.id order by lower(s.name), s.id",
            self.table("group_set"),
            self.table("group_set_group")
        )))
        .bind(course.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| GroupSet {
                id: GroupSetId::from_uuid(r.get("id")),
                course,
                name: r.get("name"),
                code: r.get("code"),
                groups: r
                    .get::<Vec<uuid::Uuid>, _>("groups")
                    .into_iter()
                    .map(GroupId::from_uuid)
                    .collect(),
            })
            .collect())
    }

    /// Everyone who takes part in a course now, for modules that follow each participant.
    ///
    /// # Errors
    ///
    /// `unavailable` when the participants cannot be read.
    pub async fn participants_of(&self, course: CourseId) -> Result<Vec<PrincipalId>> {
        self.participants.accounts(course).await
    }

    /// Whether two people take part in a course together now, by the enrolments the server knows.
    ///
    /// # Errors
    ///
    /// `unavailable` when the participants cannot be read.
    pub async fn share_a_course(&self, one: PrincipalId, other: PrincipalId) -> Result<bool> {
        self.participants.together(one, other).await
    }

    /// The people who take part now in a course a person takes part in, up to a limit, by the enrolments the
    /// server knows.
    ///
    /// # Errors
    ///
    /// `unavailable` when the participants cannot be read.
    pub async fn companions_of(&self, account: PrincipalId, limit: u32) -> Result<Vec<PrincipalId>> {
        self.participants.companions(account, limit).await
    }

    /// The members of a group, whoever asks; for modules that follow the membership of a group.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn group_members_of(&self, group: GroupId) -> Result<Vec<PrincipalId>> {
        let found: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct account_id from {} where group_id = $1 order by account_id",
            self.table("group_member")
        )))
        .bind(group.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// The members of some groups, once each, whoever asks; for modules where groups work apart.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn members_of_groups(&self, groups: &[GroupId]) -> Result<Vec<PrincipalId>> {
        if groups.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<uuid::Uuid> = groups.iter().map(GroupId::as_uuid).collect();
        let found: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct account_id from {} where group_id = any($1) order by account_id",
            self.table("group_member")
        )))
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// Which of some people are in which of some groups, whoever asks; for modules that resolve what applies to a page of
    /// people at once.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn memberships_among(
        &self,
        groups: &[GroupId],
        accounts: &[PrincipalId],
    ) -> Result<Vec<(GroupId, PrincipalId)>> {
        if groups.is_empty() || accounts.is_empty() {
            return Ok(Vec::new());
        }
        let groups: Vec<uuid::Uuid> = groups.iter().map(GroupId::as_uuid).collect();
        let accounts: Vec<uuid::Uuid> = accounts.iter().map(PrincipalId::as_uuid).collect();
        let found: Vec<(uuid::Uuid, uuid::Uuid)> = sqlx::query_as(sql(format!(
            "select distinct group_id, account_id from {} where group_id = any($1) and account_id = any($2)",
            self.table("group_member")
        )))
        .bind(&groups)
        .bind(&accounts)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found
            .into_iter()
            .map(|(group, account)| (GroupId::from_uuid(group), PrincipalId::from_uuid(account)))
            .collect())
    }

    /// The people, among those given, who take part in a course now, each with since when without a break when it is
    /// known; for modules that ask about a page of people at once.
    ///
    /// # Errors
    ///
    /// `unavailable` when the participants cannot be read.
    pub async fn taking_part_among(
        &self,
        course: CourseId,
        accounts: &[PrincipalId],
    ) -> Result<BTreeMap<PrincipalId, Option<kampus_common::Timestamp>>> {
        self.participants.since_among(course, accounts).await
    }

    /// Whether a person takes part in a course now, by the enrolments the server knows; for modules that
    /// keep something of a person beyond their participation.
    ///
    /// # Errors
    ///
    /// `unavailable` when the participants cannot be read.
    pub async fn takes_part(&self, course: CourseId, account: PrincipalId) -> Result<bool> {
        self.participants.takes_part(course, account).await
    }

    /// A group set with its groups, whoever asks, read on a connection the caller holds.
    ///
    /// # Errors
    ///
    /// `not_found` (`courses.group_set_not_found`) for an unknown set.
    pub async fn group_set_in(&self, conn: &mut PgConnection, id: GroupSetId) -> Result<GroupSet> {
        let row = sqlx::query(sql(format!(
            "select s.id, s.course_id, s.name, s.code, coalesce(array_agg(g.group_id order by g.group_id)
             filter (where g.group_id is not null), '{{}}') as groups
             from {} s left join {} g on g.set_id = s.id where s.id = $1 group by s.id",
            self.table("group_set"),
            self.table("group_set_group")
        )))
        .bind(id.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("courses.group_set_not_found"))?;
        Ok(GroupSet {
            id,
            course: CourseId::from_uuid(row.get("course_id")),
            name: row.get("name"),
            code: row.get("code"),
            groups: row
                .get::<Vec<uuid::Uuid>, _>("groups")
                .into_iter()
                .map(GroupId::from_uuid)
                .collect(),
        })
    }

    /// Inserts a membership of a participant; one who is a member with that origin already stays.
    async fn insert_member_in(
        &self,
        conn: &mut PgConnection,
        group: GroupId,
        account: PrincipalId,
        origin: &str,
    ) -> Result<()> {
        let not_participant = || {
            Error::validation(
                "courses.member_not_participant",
                vec![FieldError::new("account", "participant")],
            )
        };
        let group = self.read_group_in(&mut *conn, group, false).await?;
        if !self
            .participants
            .takes_part_in(&mut *conn, group.course, account)
            .await?
        {
            return Err(not_participant());
        }
        if let Some(section) = group.section {
            let section = self.read_section_in(&mut *conn, section, false).await?;
            if !self
                .enters_in(&mut *conn, &Actor::Principal(account), section.scope)
                .await?
            {
                return Err(not_participant());
            }
        }
        sqlx::query(sql(format!(
            "insert into {} (group_id, account_id, origin) values ($1, $2, $3) on conflict do nothing",
            self.table("group_member")
        )))
        .bind(group.id.as_uuid())
        .bind(account.as_uuid())
        .bind(origin)
        .execute(conn)
        .await
        .map_err(kampus_db::classify)
        .map_err(|e| {
            if e.code() == "db.foreign_key_violation" {
                Error::validation(
                    "courses.member_unknown",
                    vec![FieldError::new("account", "account")],
                )
            } else {
                e
            }
        })
        .map(drop)
    }

    /// Deletes the membership of one origin; whether there was one.
    async fn delete_member(&self, group: GroupId, account: PrincipalId, origin: &str) -> Result<bool> {
        sqlx::query(sql(format!(
            "delete from {} where group_id = $1 and account_id = $2 and origin = $3",
            self.table("group_member")
        )))
        .bind(group.as_uuid())
        .bind(account.as_uuid())
        .bind(origin)
        .execute(self.db.pool())
        .await
        .map(|done| done.rows_affected() > 0)
        .map_err(kampus_db::classify)
    }

    /// A group and its course.
    async fn group_and_course(&self, id: GroupId) -> Result<(Group, Course)> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let group = self.read_group_in(&mut conn, id, false).await?;
        let course = self.read_course_in(&mut conn, group.course, false).await?;
        Ok((group, course))
    }

    /// The course of a group set.
    pub(crate) async fn set_course(&self, set: GroupSetId) -> Result<Course> {
        let course: uuid::Uuid = sqlx::query_scalar(sql(format!(
            "select course_id from {} where id = $1",
            self.table("group_set")
        )))
        .bind(set.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("courses.group_set_not_found"))?;
        self.course(CourseId::from_uuid(course)).await
    }

    /// Reads a group, locked for a change when `lock`.
    async fn read_group_in(&self, conn: &mut PgConnection, id: GroupId, lock: bool) -> Result<Group> {
        let lock = if lock { " for update" } else { "" };
        sqlx::query(sql(format!(
            "select {COLUMNS} from {} where id = $1{lock}",
            self.table("group")
        )))
        .bind(id.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .map(|row| group(&row))
        .ok_or_else(|| Error::not_found("courses.group_not_found"))
    }
}

impl Courses {
    /// Every group a person belongs to, by any origin, with its course; for modules that resolve what applies to a
    /// person across their courses, which never show them to anyone.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn memberships_of(&self, account: PrincipalId) -> Result<Vec<(GroupId, CourseId)>> {
        let rows = sqlx::query(sql(format!(
            "select distinct g.id, g.course_id from {} m join {} g on g.id = m.group_id where m.account_id = $1",
            self.table("group_member"),
            self.table("group")
        )))
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| {
                (
                    GroupId::from_uuid(r.get("id")),
                    CourseId::from_uuid(r.get("course_id")),
                )
            })
            .collect())
    }

    /// The groups in some group sets, whoever asks.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn groups_of_sets(&self, sets: &[GroupSetId]) -> Result<Vec<(GroupSetId, GroupId)>> {
        let ids: Vec<uuid::Uuid> = sets.iter().map(GroupSetId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select set_id, group_id from {} where set_id = any($1)",
            self.table("group_set_group")
        )))
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| {
                (
                    GroupSetId::from_uuid(r.get("set_id")),
                    GroupId::from_uuid(r.get("group_id")),
                )
            })
            .collect())
    }

    /// The groups of a course a person belongs to, by any origin; for modules that resolve what applies to a
    /// person, which never show them to anyone.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn groups_of(&self, course: CourseId, account: PrincipalId) -> Result<Vec<GroupId>> {
        let rows: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct g.id from {} g join {} m on m.group_id = g.id
             where g.course_id = $1 and m.account_id = $2",
            self.table("group"),
            self.table("group_member")
        )))
        .bind(course.as_uuid())
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.into_iter().map(GroupId::from_uuid).collect())
    }
}
