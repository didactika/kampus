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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The life of a role: its changes from the version someone read, its end, and what the campus allows a new one.

use kampus_access::{Allowances, RoleChange};

use super::*;

/// The version of a role.
async fn version(w: &World, role: RoleId) -> i32 {
    w.access.role(&Acting::new(w.admin), role).await.unwrap().version
}

/// A role made from the template of teachers.
async fn tutor(w: &World) -> RoleId {
    w.access
        .create_role(&w.admin, w.campus, "Tutor", "teacher", &[ScopeKind::Course])
        .await
        .unwrap()
}

#[tokio::test]
async fn a_role_changes_only_from_the_version_someone_read_and_all_at_once() {
    let w = world().await;
    let role = tutor(&w).await;
    let read = version(&w, role).await;
    let change = RoleChange {
        short_name: Some(" Practice tutor ".to_owned()),
        kinds: Some(vec![ScopeKind::Section, ScopeKind::Course, ScopeKind::Section]),
        values: BTreeMap::from([(EDIT.to_owned(), Some(Value::Deny)), (SCRIPT.to_owned(), None)]),
        ..RoleChange::default()
    };
    let next = w
        .access
        .change_role(&w.admin, role, Some(read), &change)
        .await
        .unwrap();
    assert_eq!(next, read + 1);
    let view = w.access.role(&Acting::new(w.admin), role).await.unwrap();
    assert_eq!(view.short_name, "Practice tutor");
    assert_eq!(view.kinds, [ScopeKind::Course, ScopeKind::Section]);
    assert_eq!(view.values.get(EDIT), Some(&Value::Deny));
    assert_eq!(view.values.get(SCRIPT), None);
    assert!(!view.standard);

    let stale = w
        .access
        .change_role(&w.admin, role, Some(read), &change)
        .await
        .unwrap_err();
    assert_eq!(
        (stale.kind(), stale.code()),
        (ErrorKind::PreconditionFailed, "access.role_changed")
    );
    let same = w
        .access
        .change_role(&w.admin, role, Some(next), &change)
        .await
        .unwrap();
    assert_eq!(same, next, "nothing changed, so it is the same version");

    let wrong = RoleChange {
        short_name: Some("Other".to_owned()),
        values: BTreeMap::from([("nothing.of.this".to_owned(), Some(Value::Allow))]),
        ..RoleChange::default()
    };
    let refused = w
        .access
        .change_role(&w.admin, role, Some(next), &wrong)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.permission_not_found");
    assert_eq!(version(&w, role).await, next, "all of it or nothing");
    w.drop().await;
}

#[tokio::test]
async fn the_name_and_the_kinds_of_a_role_are_checked() {
    let w = world().await;
    let role = tutor(&w).await;
    let taken = w
        .access
        .create_role(&w.admin, w.campus, "TUTOR", "teacher", &[ScopeKind::Course])
        .await
        .unwrap_err();
    assert_eq!(
        (taken.kind(), taken.code()),
        (ErrorKind::Conflict, "access.role_name_taken")
    );
    for (name, kinds) in [
        ("  ", vec![ScopeKind::Course]),
        (&*"a".repeat(101), vec![ScopeKind::Course]),
        ("Other", vec![]),
    ] {
        let wrong = w
            .access
            .create_role(&w.admin, w.campus, name, "teacher", &kinds)
            .await
            .unwrap_err();
        assert_eq!(wrong.code(), "access.role_invalid", "{name}");
    }
    let renamed = RoleChange {
        short_name: Some("Teacher".to_owned()),
        ..RoleChange::default()
    };
    let taken = w
        .access
        .change_role(&w.admin, role, None, &renamed)
        .await
        .unwrap_err();
    assert_eq!(taken.code(), "access.role_name_taken");
    w.drop().await;
}

#[tokio::test]
async fn a_new_role_may_be_given_by_who_gives_the_one_of_its_template() {
    let w = world().await;
    let role = tutor(&w).await;
    w.access
        .grant(&w.manager, role, w.course, id(w.outsider), None)
        .await
        .unwrap();
    let view = w.access.role(&Acting::new(w.admin), role).await.unwrap();
    assert!(
        view.allowances.grant.contains(&w.roles["learner"]),
        "and it acts on those the one of its template acts on"
    );
    let teachers = w
        .access
        .role(&Acting::new(w.admin), w.roles["teacher"])
        .await
        .unwrap();
    assert_eq!(view.allowances, teachers.allowances);

    let elsewhere = RoleChange {
        allowances: Some(Allowances {
            grant: BTreeSet::from([RoleId::generate()]),
            ..Allowances::default()
        }),
        ..RoleChange::default()
    };
    let refused = w
        .access
        .change_role(&w.admin, role, None, &elsewhere)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.role_of_another_campus");
    w.access
        .change_role(
            &w.admin,
            role,
            None,
            &RoleChange {
                allowances: Some(Allowances::default()),
                ..RoleChange::default()
            },
        )
        .await
        .unwrap();
    let view = w.access.role(&Acting::new(w.admin), role).await.unwrap();
    assert_eq!(view.allowances, Allowances::default());
    w.drop().await;
}

#[tokio::test]
async fn a_reset_applies_only_the_differences_someone_saw() {
    let w = world().await;
    let role = tutor(&w).await;
    w.access
        .set_role_value(&w.admin, role, EDIT, Some(Value::Deny))
        .await
        .unwrap();
    let (read, differences) = w
        .access
        .role_differences(&Acting::new(w.admin), role)
        .await
        .unwrap();
    assert_eq!(differences.len(), 1);
    w.access
        .set_role_value(&w.admin, role, UPDATE, None)
        .await
        .unwrap();
    let stale = w
        .access
        .reset_to_template(&w.admin, role, Some(read), true)
        .await
        .unwrap_err();
    assert_eq!(stale.code(), "access.role_changed");
    let read = version(&w, role).await;
    let applied = w
        .access
        .reset_to_template(&w.admin, role, Some(read), true)
        .await
        .unwrap();
    assert_eq!(applied.len(), 2);
    assert_eq!(version(&w, role).await, read + 1);
    w.drop().await;
}

#[tokio::test]
async fn a_role_made_from_a_template_never_takes_the_place_of_the_one_the_campus_has() {
    let w = world().await;
    let role = tutor(&w).await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.\"role\" set created_at = '2000-01-01' where id = $1",
        w.db.prefix().schema("access")
    )))
    .bind(role.as_uuid())
    .execute(w.db.pool())
    .await
    .unwrap();
    let mut conn = w.db.pool().acquire().await.unwrap();
    let standing = w
        .access
        .campus_role_in(&mut conn, w.campus, "teacher")
        .await
        .unwrap();
    assert_eq!(standing, w.roles["teacher"], "a clock set back changes nothing");
    drop(conn);
    w.access
        .grant(&w.admin, role, w.course, id(w.outsider), None)
        .await
        .unwrap();
    w.drop().await;
}

#[tokio::test]
async fn a_role_is_deleted_once_nobody_holds_it() {
    let w = world().await;
    let role = tutor(&w).await;
    let standard = w
        .access
        .delete_role(&w.admin, w.roles["mentor"], None)
        .await
        .unwrap_err();
    assert_eq!(
        standard.code(),
        "access.role_is_standard",
        "modules find it by its template"
    );
    let until = Timestamp::parse_rfc3339("2026-12-01T00:00:00Z").unwrap();
    w.access
        .grant(&w.admin, role, w.course, id(w.outsider), Some(until))
        .await
        .unwrap();
    let held = w.access.delete_role(&w.admin, role, None).await.unwrap_err();
    assert_eq!(
        (held.kind(), held.code()),
        (ErrorKind::Conflict, "access.role_has_grants")
    );
    w.clock.set(until);
    let read = version(&w, role).await;
    let stale = w
        .access
        .delete_role(&w.admin, role, Some(read + 1))
        .await
        .unwrap_err();
    assert_eq!(stale.code(), "access.role_changed");
    let not_theirs = w
        .access
        .delete_role(&w.teacher, role, Some(read))
        .await
        .unwrap_err();
    assert_eq!(not_theirs.kind(), ErrorKind::PermissionDenied);
    let before = how_many(&w, "event").await;
    w.access.delete_role(&w.admin, role, Some(read)).await.unwrap();
    let events = told(&w, before).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, "access.role_deleted");
    assert_eq!(events[0].2["short_name"], "Tutor");
    assert_eq!(
        w.access.campus_of_role(role).await.unwrap_err().code(),
        "access.role_not_found"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_copy_keeps_what_is_taken_away_and_gives_only_what_who_copies_could_give() {
    let w = world().await;
    let (learner, teacher) = (w.roles["learner"], w.roles["teacher"]);
    for (role, permission, value) in [
        (learner, EDIT, Value::Allow),
        (learner, SCRIPT, Value::Allow),
        (teacher, EDIT, Value::Deny),
    ] {
        w.access
            .set_override(&w.admin, w.course, role, permission, Some(value))
            .await
            .unwrap();
    }
    let copied = async |actor: &Actor| {
        let mut tx = w.db.begin().await.unwrap();
        w.access
            .copy_overrides_in(&mut tx, actor, w.course, w.other_course)
            .await
            .unwrap();
        let mut found: Vec<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select permission_code, value from {}.\"permission_override\" where scope_id = $1",
            w.db.prefix().schema("access")
        )))
        .bind(w.other_course.as_uuid())
        .fetch_all(&mut *tx)
        .await
        .unwrap();
        found.sort();
        found
    };
    let of = |permission: &str, value: &str| (permission.to_owned(), value.to_owned());
    assert_eq!(copied(&w.teacher).await, [of(EDIT, "deny")]);
    assert_eq!(copied(&w.manager).await, [of(EDIT, "allow"), of(EDIT, "deny")]);
    let mut all = vec![of(EDIT, "allow"), of(EDIT, "deny"), of(SCRIPT, "allow")];
    all.sort();
    assert_eq!(copied(&w.admin).await, all);
    w.drop().await;
}
