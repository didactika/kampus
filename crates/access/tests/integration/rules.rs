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

//! One test per behaviour of access, against PostgreSQL, on a campus with nested
//! scopes, the default roles and a few people.

#![allow(clippy::too_many_lines, reason = "each rule reads as one story")]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use kampus_access::permissions::{self, GRANT_CREATE};
use kampus_access::{
    Access, Acting, Actor, BrowserSession, Carried, GrantFilter, Granting, PermissionDeclaration,
    PermissionKind, PrincipalId, Risk, RoleId, RoleTemplateDeclaration, ScopeId, ScopeKind, VIEW_AS_LASTS,
    Value, person_only, within_token,
};
use kampus_common::{Clock, ErrorKind, FixedClock, Timestamp};
use kampus_db::{Database, Prefix, Upgrader};
use sqlx::Row;

mod reference;
mod renewals;
mod roles;

/// Read a course and its content.
const VIEW: &str = "courses.course.view";
/// Change a course's settings; meaningful down to courses.
const UPDATE: &str = "courses.course.update";
/// Edit content; meaningful down to activities.
const EDIT: &str = "courses.content.edit";
/// Add content that runs in browsers.
const SCRIPT: &str = "courses.content.script";

/// The permissions a courses module would declare.
const COURSE_PERMISSIONS: &[PermissionDeclaration] = &[
    PermissionDeclaration {
        code: VIEW,
        kind: PermissionKind::Read,
        risks: &[],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: UPDATE,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Course,
    },
    PermissionDeclaration {
        code: EDIT,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: SCRIPT,
        kind: PermissionKind::Write,
        risks: &[Risk::ScriptInjection],
        lowest_kind: ScopeKind::Activity,
    },
];

/// The templates of the tests: the module's, with the courses permissions added.
const TEMPLATES: &[RoleTemplateDeclaration] = &[
    RoleTemplateDeclaration {
        code: "teacher",
        version: 1,
        values: &[
            (GRANT_CREATE, Value::Allow),
            (permissions::VIEW_AS, Value::Allow),
            (VIEW, Value::Allow),
            (UPDATE, Value::Allow),
            (EDIT, Value::Allow),
            (SCRIPT, Value::Allow),
        ],
    },
    RoleTemplateDeclaration {
        code: "learner",
        version: 1,
        values: &[(VIEW, Value::Allow)],
    },
    RoleTemplateDeclaration {
        code: "guest",
        version: 1,
        values: &[
            (VIEW, Value::Allow),
            (UPDATE, Value::Allow),
            (SCRIPT, Value::Allow),
        ],
    },
];

/// A campus with its scopes, roles and people.
struct World {
    /// The service.
    access: Access,
    /// The clock of the service.
    clock: Arc<FixedClock>,
    /// The database, to drop at the end.
    db: Database,
    /// The campus.
    campus: ScopeId,
    /// A category of the campus.
    category: ScopeId,
    /// A course of the category.
    course: ScopeId,
    /// Another course of the category.
    other_course: ScopeId,
    /// A section of the course.
    section: ScopeId,
    /// A section nested in the first.
    subsection: ScopeId,
    /// An activity of the nested section.
    activity: ScopeId,
    /// The default roles of the campus.
    roles: BTreeMap<&'static str, RoleId>,
    /// The campus administrator.
    admin: Actor,
    /// A manager of the campus.
    manager: Actor,
    /// A teacher of the course.
    teacher: Actor,
    /// A learner of the course.
    learner: Actor,
    /// Someone with no roles.
    outsider: Actor,
}

/// The principal of an actor.
fn id(actor: Actor) -> PrincipalId {
    match actor {
        Actor::Principal(p) | Actor::ViewAs(p, _) => p,
        Actor::Visitor(_) => unreachable!("visitors are not principals"),
    }
}

/// Builds the world in an installation of its own prefix.
async fn world() -> World {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = uuid::Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("a{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    Upgrader::new(
        &db,
        &[kampus_events::MODULE.schema(), kampus_access::MODULE.schema()],
        "0.1.0",
    )
    .apply(true)
    .await
    .unwrap();
    kampus_events::Events::new(db.clone())
        .sync_declarations(&[&kampus_access::MODULE])
        .await
        .unwrap();
    let clock = Arc::new(FixedClock::new(
        Timestamp::parse_rfc3339("2026-11-18T10:00:00Z").unwrap(),
    ));
    let access = Access::new(db.clone(), clock.clone());
    let mut templates: Vec<RoleTemplateDeclaration> = permissions::TEMPLATES
        .iter()
        .filter(|t| !TEMPLATES.iter().any(|x| x.code == t.code))
        .copied()
        .collect();
    templates.extend_from_slice(TEMPLATES);
    access
        .sync(
            &[
                ("access", permissions::PERMISSIONS),
                ("courses", COURSE_PERMISSIONS),
            ],
            &templates,
        )
        .await
        .unwrap();

    let platform = access.create_platform().await.unwrap();
    let campus = access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    let category = access.create_scope(campus, ScopeKind::Category).await.unwrap();
    let course = access.create_scope(category, ScopeKind::Course).await.unwrap();
    let other_course = access.create_scope(category, ScopeKind::Course).await.unwrap();
    let section = access.create_scope(course, ScopeKind::Section).await.unwrap();
    let subsection = access.create_scope(section, ScopeKind::Section).await.unwrap();
    let activity = access
        .create_scope(subsection, ScopeKind::Activity)
        .await
        .unwrap();
    let roles = access.install_campus_roles(campus).await.unwrap();

    let person = || async {
        let id = PrincipalId::generate();
        access.create_principal(id, campus).await.unwrap();
        Actor::Principal(id)
    };
    let (admin, manager, teacher, learner, outsider) = (
        person().await,
        person().await,
        person().await,
        person().await,
        person().await,
    );
    access
        .grant_for_module("setup", roles["campus_administrator"], campus, id(admin), None)
        .await
        .unwrap();
    access
        .grant(&admin, roles["manager"], campus, id(manager), None)
        .await
        .unwrap();
    access
        .grant(&admin, roles["teacher"], course, id(teacher), None)
        .await
        .unwrap();
    access
        .grant(&teacher, roles["learner"], course, id(learner), None)
        .await
        .unwrap();
    World {
        access,
        clock,
        db,
        campus,
        category,
        course,
        other_course,
        section,
        subsection,
        activity,
        roles,
        admin,
        manager,
        teacher,
        learner,
        outsider,
    }
}

impl World {
    /// Whether an actor may, and the rule that decided.
    async fn can(&self, actor: &Actor, permission: &str, scope: ScopeId) -> (bool, &'static str) {
        let decision = self.access.check(actor, permission, scope).await.unwrap();
        (decision.allowed, decision.rule)
    }

    /// A request of an actor from their only browser, signed in a moment ago for eight hours.
    fn browsing(&self, actor: Actor) -> Acting {
        let after = |by: time::Duration| {
            Timestamp::from_offset_date_time(self.clock.now().as_offset_date_time() + by)
        };
        Acting {
            actor,
            carried: None,
            session: Some(BrowserSession {
                id: id(actor).as_uuid(),
                proven_until: after(time::Duration::minutes(15)),
                expires_at: after(time::Duration::hours(8)),
            }),
        }
    }

    /// Moves the clock forward.
    fn advance(&self, by: time::Duration) {
        let now = self.clock.now().as_offset_date_time();
        self.clock.set(Timestamp::from_offset_date_time(now + by));
    }

    /// Where an actor holds a permission within the campus, read on a connection of its own.
    async fn granting(&self, actor: &Actor, permission: &str) -> Granting {
        let mut conn = self.db.pool().acquire().await.unwrap();
        self.access
            .granting_in(
                &mut conn,
                actor,
                permission,
                self.campus,
                &[ScopeKind::Campus, ScopeKind::Category, ScopeKind::Course],
            )
            .await
            .unwrap()
    }

    /// Drops the installation.
    async fn drop(self) {
        for module in ["events", "access", "db"] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "drop schema if exists {} cascade",
                self.db.prefix().schema(module)
            )))
            .execute(self.db.pool())
            .await
            .unwrap();
        }
        self.db.close().await;
    }
}

#[tokio::test]
async fn scopes_form_one_tree_of_allowed_kinds() {
    let w = world().await;
    let error = w
        .access
        .create_scope(w.campus, ScopeKind::Course)
        .await
        .unwrap_err();
    assert_eq!(
        error.code(),
        "access.scope_parent_invalid",
        "a course hangs from a category, not a campus"
    );
    assert!(
        w.access.create_scope(w.campus, ScopeKind::User).await.is_ok(),
        "user scopes hang from their campus"
    );
    assert!(
        w.access.create_scope(w.activity, ScopeKind::Widget).await.is_ok(),
        "a widget hangs from any scope that shows it"
    );
    assert_eq!(
        w.access.create_platform().await.unwrap_err().code(),
        "access.platform_exists",
        "there is one tree"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_section_is_a_scope() {
    let w = world().await;
    let leader = PrincipalId::generate();
    w.access.create_principal(leader, w.campus).await.unwrap();
    w.access
        .grant(&w.admin, w.roles["section_leader"], w.section, leader, None)
        .await
        .unwrap();
    w.access
        .set_role_value(&w.admin, w.roles["section_leader"], EDIT, Some(Value::Allow))
        .await
        .unwrap();
    let leader = Actor::Principal(leader);
    assert!(
        w.can(&leader, EDIT, w.activity).await.0,
        "a role granted on a section reaches its nested sections and activities"
    );
    assert!(
        !w.can(&leader, EDIT, w.course).await.0,
        "but not the course around it"
    );
    let sibling = w.access.create_scope(w.course, ScopeKind::Section).await.unwrap();
    assert!(!w.can(&leader, EDIT, sibling).await.0, "nor a sibling section");
    w.drop().await;
}

#[tokio::test]
async fn only_active_grants_count() {
    let w = world().await;
    let temporary = PrincipalId::generate();
    w.access.create_principal(temporary, w.campus).await.unwrap();
    let until = Timestamp::parse_rfc3339("2026-11-18T11:00:00Z").unwrap();
    w.access
        .grant(&w.admin, w.roles["teacher"], w.course, temporary, Some(until))
        .await
        .unwrap();
    assert!(
        w.can(&Actor::Principal(temporary), EDIT, w.activity).await.0,
        "an active grant on an ancestor counts"
    );
    w.clock
        .set(Timestamp::parse_rfc3339("2026-11-18T12:00:00Z").unwrap());
    assert!(
        !w.can(&Actor::Principal(temporary), EDIT, w.activity).await.0,
        "an expired grant does not"
    );
    w.drop().await;
}

#[tokio::test]
async fn the_nearest_override_up_to_the_campus_decides_for_each_role() {
    let w = world().await;
    let teacher = w.roles["teacher"];
    w.access
        .set_override(&w.admin, w.section, teacher, EDIT, Some(Value::Deny))
        .await
        .unwrap();
    assert!(
        !w.can(&w.teacher, EDIT, w.subsection).await.0,
        "a deny in the section applies below it"
    );
    assert!(w.can(&w.teacher, EDIT, w.course).await.0, "but not above it");
    w.access
        .set_override(&w.admin, w.activity, teacher, EDIT, Some(Value::Allow))
        .await
        .unwrap();
    assert!(
        w.can(&w.teacher, EDIT, w.activity).await.0,
        "a nearer allow wins over a deny further up"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_forbid_on_any_role_fails_the_check() {
    let w = world().await;
    w.access
        .grant(&w.teacher, w.roles["learner"], w.course, id(w.teacher), None)
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, w.course, w.roles["learner"], EDIT, Some(Value::Forbid))
        .await
        .unwrap();
    assert_eq!(
        w.can(&w.teacher, EDIT, w.activity).await,
        (false, "forbidden"),
        "the learner role's forbid beats the teacher role's allow"
    );
    w.drop().await;
}

#[tokio::test]
async fn one_allow_passes_and_none_fails() {
    let w = world().await;
    assert_eq!(w.can(&w.teacher, EDIT, w.activity).await, (true, "allowed"));
    assert_eq!(
        w.can(&w.outsider, VIEW, w.course).await,
        (false, "no_allow"),
        "no role, no allow"
    );
    assert_eq!(
        w.can(&w.learner, EDIT, w.course).await,
        (false, "no_allow"),
        "a role without a value does not allow"
    );
    w.drop().await;
}

#[tokio::test]
async fn there_is_no_bypass() {
    let w = world().await;
    assert!(
        !w.can(&w.admin, VIEW, w.course).await.0,
        "an administrator holds only what their roles allow"
    );
    assert!(w.can(&w.admin, GRANT_CREATE, w.course).await.0);
    w.drop().await;
}

#[tokio::test]
async fn a_campus_is_never_left_unmanaged() {
    let w = world().await;
    let admin_grant = w
        .access
        .check(&w.admin, GRANT_CREATE, w.campus)
        .await
        .unwrap()
        .grants
        .iter()
        .find(|g| g.role == w.roles["campus_administrator"])
        .unwrap()
        .grant
        .unwrap();
    w.access.revoke_for_module("setup", admin_grant).await.unwrap();
    let manager_role = w.roles["manager"];
    let error = w
        .access
        .set_role_value(&w.manager, manager_role, GRANT_CREATE, None)
        .await
        .unwrap_err();
    assert_eq!(
        error.kind(),
        ErrorKind::PermissionDenied,
        "the manager may not manage roles at all"
    );
    let manager_grant = w
        .access
        .check(&w.manager, GRANT_CREATE, w.campus)
        .await
        .unwrap()
        .grants[0]
        .grant
        .unwrap();
    let error = w.access.revoke(&w.manager, manager_grant).await.unwrap_err();
    assert_eq!(
        (error.kind(), error.code()),
        (ErrorKind::Conflict, "access.campus_unmanaged"),
        "the last person able to grant cannot be removed"
    );
    w.drop().await;
}

#[tokio::test]
async fn visitors_and_guests_never_write_or_take_risks() {
    let w = world().await;
    let visitor = Actor::Visitor(w.campus);
    assert!(
        w.can(&visitor, VIEW, w.course).await.0,
        "visitors read what the guest role reads"
    );
    assert_eq!(
        w.can(&visitor, UPDATE, w.course).await,
        (false, "guest_limit"),
        "the guest role's allow of a write is ignored"
    );
    assert_eq!(
        w.can(&visitor, SCRIPT, w.activity).await,
        (false, "guest_limit"),
        "and of a risky permission"
    );
    let guest = PrincipalId::generate();
    w.access.create_principal(guest, w.campus).await.unwrap();
    w.access
        .grant_for_module("enrol", w.roles["guest"], w.course, guest, None)
        .await
        .unwrap();
    assert_eq!(
        w.can(&Actor::Principal(guest), UPDATE, w.course).await,
        (false, "guest_limit"),
        "a granted guest role is limited too"
    );
    w.drop().await;
}

#[tokio::test]
async fn inactive_accounts_fail_every_check() {
    let w = world().await;
    w.access.set_principal_active(id(w.teacher), false).await.unwrap();
    assert_eq!(
        w.can(&w.teacher, VIEW, w.course).await,
        (false, "inactive_account")
    );
    w.access.set_principal_active(id(w.teacher), true).await.unwrap();
    assert!(w.can(&w.teacher, VIEW, w.course).await.0);
    w.drop().await;
}

#[tokio::test]
async fn a_frozen_scope_only_reads() {
    let w = world().await;
    w.access.set_frozen(&w.admin, w.course, true).await.unwrap();
    assert_eq!(
        w.can(&w.teacher, EDIT, w.activity).await,
        (false, "frozen_scope"),
        "nothing is written in or below a frozen scope"
    );
    assert!(w.can(&w.teacher, VIEW, w.activity).await.0, "reading goes on");
    assert_eq!(
        w.access
            .set_frozen(&w.teacher, w.course, false)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied,
        "unfreezing needs the permission"
    );
    w.access.set_frozen(&w.admin, w.course, false).await.unwrap();
    assert!(w.can(&w.teacher, EDIT, w.activity).await.0);
    w.drop().await;
}

#[tokio::test]
async fn overrides_stop_at_the_lowest_kind_of_a_permission() {
    let w = world().await;
    let error = w
        .access
        .set_override(&w.admin, w.section, w.roles["teacher"], UPDATE, Some(Value::Deny))
        .await
        .unwrap_err();
    assert_eq!(
        error.code(),
        "access.override_below_lowest_kind",
        "a course setting has no meaning in a section"
    );
    assert!(
        w.access
            .set_override(&w.admin, w.course, w.roles["teacher"], UPDATE, Some(Value::Deny))
            .await
            .is_ok()
    );
    w.drop().await;
}

#[tokio::test]
async fn granting_needs_the_permission_an_allowance_and_an_assignable_kind() {
    let w = world().await;
    let someone = PrincipalId::generate();
    w.access.create_principal(someone, w.campus).await.unwrap();
    assert!(
        w.access
            .grant(&w.teacher, w.roles["learner"], w.course, someone, None)
            .await
            .is_ok()
    );
    let no_allowance = w
        .access
        .grant(&w.teacher, w.roles["manager"], w.course, someone, None)
        .await
        .unwrap_err();
    assert_eq!(
        no_allowance.kind(),
        ErrorKind::PermissionDenied,
        "a teacher may not make managers"
    );
    let no_permission = w
        .access
        .grant(&w.learner, w.roles["learner"], w.course, someone, None)
        .await
        .unwrap_err();
    assert_eq!(no_permission.kind(), ErrorKind::PermissionDenied);
    let wrong_kind = w
        .access
        .grant(&w.admin, w.roles["teacher"], w.category, someone, None)
        .await
        .unwrap_err();
    assert_eq!(
        wrong_kind.code(),
        "access.role_not_assignable",
        "teachers are granted in courses and sections"
    );
    w.drop().await;
}

#[tokio::test]
async fn overriding_needs_the_permission_an_allowance_and_risky_rights() {
    let w = world().await;
    let denied = w
        .access
        .set_override(&w.teacher, w.course, w.roles["learner"], EDIT, Some(Value::Allow))
        .await
        .unwrap_err();
    assert_eq!(
        denied.kind(),
        ErrorKind::PermissionDenied,
        "teachers do not override"
    );
    let risky = w
        .access
        .set_override(
            &w.manager,
            w.course,
            w.roles["learner"],
            SCRIPT,
            Some(Value::Allow),
        )
        .await
        .unwrap_err();
    assert_eq!(
        risky.kind(),
        ErrorKind::PermissionDenied,
        "a risky permission needs access.override.risky"
    );
    assert!(
        w.access
            .set_override(&w.manager, w.course, w.roles["learner"], EDIT, Some(Value::Allow))
            .await
            .is_ok()
    );
    assert!(
        w.access
            .set_override(&w.admin, w.course, w.roles["learner"], SCRIPT, Some(Value::Allow))
            .await
            .is_ok()
    );
    w.drop().await;
}

#[tokio::test]
async fn inherit_deletes_the_override_and_every_change_is_recorded() {
    let w = world().await;
    let learner = w.roles["learner"];
    w.access
        .set_override(&w.admin, w.course, learner, EDIT, Some(Value::Allow))
        .await
        .unwrap();
    assert!(w.can(&w.learner, EDIT, w.course).await.0);
    w.access
        .set_override(&w.admin, w.course, learner, EDIT, None)
        .await
        .unwrap();
    assert!(
        !w.can(&w.learner, EDIT, w.course).await.0,
        "inherit removes the override"
    );
    let changes: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {}.change where entity = 'permission_override' and actor = $1",
        w.db.prefix().schema("access")
    )))
    .bind(id(w.admin).as_uuid())
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(changes, 2, "both changes are recorded with their actor");
    w.drop().await;
}

#[tokio::test]
async fn a_module_owns_the_grants_it_makes() {
    let w = world().await;
    let someone = PrincipalId::generate();
    w.access.create_principal(someone, w.campus).await.unwrap();
    let grant = w
        .access
        .grant_for_module("enrol", w.roles["learner"], w.course, someone, None)
        .await
        .unwrap();
    assert_eq!(
        w.access.revoke(&w.admin, grant).await.unwrap_err().code(),
        "access.grant_owned_by_module"
    );
    assert_eq!(
        w.access
            .revoke_for_module("groups", grant)
            .await
            .unwrap_err()
            .code(),
        "access.grant_not_owned"
    );
    let by_hand = w
        .access
        .grant(&w.admin, w.roles["teacher"], w.course, someone, None)
        .await
        .unwrap();
    for (asked, told) in [
        (Some(true), vec![by_hand]),
        (Some(false), vec![grant]),
        (None, vec![by_hand, grant]),
    ] {
        let filter = GrantFilter {
            by_hand: asked,
            ..GrantFilter::default()
        };
        let listed = w
            .access
            .grants_in(&Acting::new(w.admin), w.course, &filter)
            .await
            .unwrap();
        let listed: Vec<_> = listed
            .into_iter()
            .filter(|g| g.principal == someone)
            .map(|g| g.id)
            .collect();
        assert_eq!(listed, told, "{asked:?}");
    }
    assert!(w.access.revoke_for_module("enrol", grant).await.is_ok());
    w.drop().await;
}

#[tokio::test]
async fn roles_come_from_templates_and_reset_only_when_confirmed() {
    let w = world().await;
    let unknown = w
        .access
        .create_role(
            &w.admin,
            w.campus,
            "tutor",
            "no-such-template",
            &[ScopeKind::Course],
        )
        .await
        .unwrap_err();
    assert_eq!(
        unknown.code(),
        "access.template_not_found",
        "an unknown template is an error, never an empty role"
    );
    let tutor = w
        .access
        .create_role(&w.admin, w.campus, "Tutor", "teacher", &[ScopeKind::Course])
        .await
        .unwrap();
    assert_eq!(w.access.template_differences(tutor).await.unwrap().len(), 0);
    w.access
        .set_role_value(&w.admin, tutor, EDIT, Some(Value::Deny))
        .await
        .unwrap();
    let preview = w
        .access
        .reset_to_template(&w.admin, tutor, None, false)
        .await
        .unwrap();
    assert_eq!(preview.len(), 1);
    assert_eq!(
        (preview[0].role, preview[0].template),
        (Some(Value::Deny), Some(Value::Allow))
    );
    assert_eq!(
        w.access.template_differences(tutor).await.unwrap().len(),
        1,
        "a preview changes nothing"
    );
    w.access
        .reset_to_template(&w.admin, tutor, None, true)
        .await
        .unwrap();
    assert_eq!(w.access.template_differences(tutor).await.unwrap().len(), 0);
    w.drop().await;
}

#[tokio::test]
async fn view_as_is_read_only_scoped_and_ends() {
    let w = world().await;
    let session = w
        .access
        .start_view_as(&w.browsing(w.teacher), w.course, w.roles["learner"])
        .await
        .unwrap();
    let viewing = Actor::ViewAs(id(w.teacher), session.id);
    assert!(
        w.can(&viewing, VIEW, w.activity).await.0,
        "reads as the learner role"
    );
    assert_eq!(
        w.can(&viewing, EDIT, w.activity).await,
        (false, "view_as_limit"),
        "never writes"
    );
    assert_eq!(
        w.can(&viewing, VIEW, w.other_course).await,
        (false, "view_as_limit"),
        "stays in its scope"
    );
    let manager = w
        .access
        .start_view_as(&w.browsing(w.teacher), w.course, w.roles["manager"])
        .await
        .unwrap_err();
    assert_eq!(
        manager.kind(),
        ErrorKind::PermissionDenied,
        "only roles the actor may view as"
    );
    w.access
        .end_view_as(&w.browsing(w.teacher), w.course)
        .await
        .unwrap();
    assert!(
        !w.can(&viewing, VIEW, w.activity).await.0,
        "an ended session reads nothing"
    );
    w.drop().await;
}

#[tokio::test]
async fn view_as_belongs_to_one_browser_and_lasts_an_hour_at_most() {
    let w = world().await;
    let teacher = id(w.teacher);
    let learner = w.roles["learner"];
    let browser = w.browsing(w.teacher);
    let session = browser.session.unwrap();
    let open = w.access.start_view_as(&browser, w.course, learner).await.unwrap();
    assert_eq!(
        (open.scope, open.kind, open.role.id, open.role.template.as_str()),
        (w.course, ScopeKind::Course, learner, "learner")
    );
    assert_eq!(
        open.expires_at.as_offset_date_time() - open.started_at.as_offset_date_time(),
        VIEW_AS_LASTS
    );
    assert_eq!(w.access.view_as(&browser).await.unwrap(), open);
    assert_eq!(
        w.access.viewing(teacher, session.id).await.unwrap(),
        Some(open.id)
    );
    assert_eq!(
        w.access.viewing(teacher, uuid::Uuid::now_v7()).await.unwrap(),
        None,
        "another browser of the same person goes on as themselves"
    );
    assert_eq!(
        w.access
            .end_view_as(&browser, w.section)
            .await
            .unwrap_err()
            .code(),
        "access.view_as_not_found",
        "only the scope seen is left"
    );
    let viewing = Acting {
        actor: Actor::ViewAs(teacher, open.id),
        ..browser.clone()
    };
    assert_eq!(
        w.access
            .start_view_as(&viewing, w.course, w.roles["non_editing_teacher"])
            .await
            .unwrap_err()
            .code(),
        "access.view_as_open",
        "one role never leads to another"
    );
    let section = w
        .access
        .start_view_as(&browser, w.section, learner)
        .await
        .unwrap();
    assert!(
        !w.can(&viewing.actor, VIEW, w.course).await.0,
        "a browser sees one thing as another role at a time"
    );
    w.advance(VIEW_AS_LASTS);
    let late = Actor::ViewAs(teacher, section.id);
    assert_eq!(w.access.viewing(teacher, session.id).await.unwrap(), None);
    assert_eq!(w.can(&late, VIEW, w.activity).await, (false, "view_as_limit"));
    assert_eq!(w.access.abilities(&late, w.activity).await.unwrap(), []);
    assert_eq!(w.access.allowed_scopes(&late, VIEW).await.unwrap(), []);
    assert!(w.granting(&late, VIEW).await.allowed.is_empty());
    assert_eq!(
        w.access.view_as(&browser).await.unwrap_err().code(),
        "access.view_as_not_found"
    );

    let mut short = w.browsing(w.teacher);
    let ends = w.clock.now().as_offset_date_time() + time::Duration::minutes(5);
    let ends = Timestamp::from_offset_date_time(ends);
    short.session = short.session.map(|s| BrowserSession {
        expires_at: ends,
        ..s
    });
    let open = w.access.start_view_as(&short, w.course, learner).await.unwrap();
    assert_eq!(
        open.expires_at, ends,
        "it never outlives the session of the browser"
    );
    w.drop().await;
}

#[tokio::test]
async fn view_as_starts_only_from_a_browser_signed_in_a_moment_ago() {
    let w = world().await;
    let learner = w.roles["learner"];
    let refused = async |acting: &Acting| {
        w.access
            .start_view_as(acting, w.course, learner)
            .await
            .unwrap_err()
            .code()
            .to_owned()
    };
    let token = Acting {
        carried: Some(vec![Carried {
            permission: permissions::VIEW_AS.to_owned(),
            scope: w.course,
        }]),
        session: None,
        ..w.browsing(w.teacher)
    };
    assert_eq!(refused(&token).await, "access.token_personal");
    assert_eq!(
        refused(&Acting::new(Actor::Visitor(w.campus))).await,
        "access.sign_in_required"
    );
    let old = w.browsing(w.teacher);
    w.advance(time::Duration::minutes(16));
    assert_eq!(refused(&old).await, "access.step_up_required");
    assert_eq!(refused(&w.browsing(w.learner)).await, "access.denied");
    let offered = async |actor: Actor, scope: ScopeId| {
        let roles = w.access.view_as_roles(&actor, scope).await.unwrap();
        roles.into_iter().map(|r| r.template).collect::<Vec<_>>()
    };
    assert_eq!(
        offered(w.teacher, w.course).await,
        ["learner", "non_editing_teacher"]
    );
    assert_eq!(offered(w.teacher, w.other_course).await, [] as [String; 0]);
    assert_eq!(offered(w.learner, w.course).await, [] as [String; 0]);
    w.drop().await;
}

#[tokio::test]
async fn whoever_holds_a_risky_permission_somewhere_holds_more_than_one_who_does_not() {
    let w = world().await;
    let more = async |person: Actor, actor: Actor| {
        let mut conn = w.db.pool().acquire().await.unwrap();
        w.access
            .holds_more_in(&mut conn, id(person), &actor)
            .await
            .unwrap()
    };
    assert_eq!(more(w.learner, w.outsider).await, None, "reading is no power");
    assert_eq!(more(w.manager, w.admin).await, None);
    assert!(more(w.admin, w.manager).await.is_some());
    assert_eq!(more(w.admin, w.admin).await, None);
    assert_eq!(
        more(w.teacher, w.outsider).await.as_deref(),
        Some(GRANT_CREATE),
        "a power over one course is one"
    );
    w.access.set_frozen(&w.admin, w.course, true).await.unwrap();
    assert_eq!(
        more(w.teacher, w.outsider).await.as_deref(),
        Some(GRANT_CREATE),
        "and so is the one a frozen course gives back when it opens again"
    );
    w.access.set_frozen(&w.admin, w.course, false).await.unwrap();
    w.access
        .set_override(
            &w.admin,
            w.section,
            w.roles["learner"],
            SCRIPT,
            Some(Value::Allow),
        )
        .await
        .unwrap();
    assert_eq!(
        more(w.learner, w.outsider).await.as_deref(),
        Some(SCRIPT),
        "and so is one an override gives below"
    );
    assert_eq!(more(w.learner, w.teacher).await, None);
    w.drop().await;
}

#[tokio::test]
async fn every_check_explains_itself() {
    let w = world().await;
    w.access
        .set_override(&w.admin, w.section, w.roles["teacher"], EDIT, Some(Value::Deny))
        .await
        .unwrap();
    let decision = w.access.check(&w.teacher, EDIT, w.activity).await.unwrap();
    assert!(!decision.allowed);
    assert_eq!(decision.grants.len(), 1);
    let evaluation = &decision.grants[0];
    assert_eq!(
        (
            evaluation.role,
            evaluation.scope,
            evaluation.value,
            evaluation.set_at
        ),
        (w.roles["teacher"], w.course, Some(Value::Deny), Some(w.section))
    );
    let json = serde_json::to_value(&decision).unwrap();
    assert_eq!(json["rule"], "no_allow");
    w.drop().await;
}

#[tokio::test]
async fn lists_filter_by_the_scopes_where_a_permission_is_allowed() {
    let w = world().await;
    w.access
        .set_override(
            &w.admin,
            w.subsection,
            w.roles["teacher"],
            VIEW,
            Some(Value::Deny),
        )
        .await
        .unwrap();
    let scopes = w.access.allowed_scopes(&w.teacher, VIEW).await.unwrap();
    assert!(scopes.contains(&w.course) && scopes.contains(&w.section));
    assert!(
        !scopes.contains(&w.subsection) && !scopes.contains(&w.activity),
        "a deny lower down removes its subtree"
    );
    assert!(
        !scopes.contains(&w.other_course),
        "nothing outside the actor's grants"
    );
    w.drop().await;
}

#[tokio::test]
async fn many_checks_at_once_answer_what_each_check_answers() {
    let w = world().await;
    for (scope, role, permission, value) in [
        (w.subsection, "teacher", VIEW, Value::Deny),
        (w.category, "manager", UPDATE, Value::Allow),
        (w.course, "manager", UPDATE, Value::Forbid),
        (w.activity, "learner", EDIT, Value::Allow),
        (w.section, "guest", VIEW, Value::Deny),
        (w.activity, "guest", VIEW, Value::Allow),
    ] {
        w.access
            .set_override(&w.admin, scope, w.roles[role], permission, Some(value))
            .await
            .unwrap();
    }
    w.access.set_frozen(&w.admin, w.other_course, true).await.unwrap();
    w.access
        .set_principal_active(id(w.outsider), false)
        .await
        .unwrap();
    let session = w
        .access
        .start_view_as(&w.browsing(w.teacher), w.section, w.roles["learner"])
        .await
        .unwrap();
    let scopes = [
        w.campus,
        w.category,
        w.course,
        w.other_course,
        w.section,
        w.subsection,
        w.activity,
    ];
    let people = [w.admin, w.manager, w.teacher, w.learner, w.outsider];
    let mut actors = people.to_vec();
    actors.push(Actor::Visitor(w.campus));
    actors.push(Actor::ViewAs(id(w.teacher), session.id));
    for permission in [VIEW, UPDATE, EDIT, SCRIPT, "courses.unknown"] {
        for actor in &actors {
            let mut one_by_one = BTreeSet::new();
            for scope in scopes {
                if w.can(actor, permission, scope).await.0 {
                    one_by_one.insert(scope);
                }
            }
            let at_once = w.access.allowed_among(actor, permission, &scopes).await.unwrap();
            assert_eq!(at_once, one_by_one, "{permission} for {actor:?}");
        }
        for scope in scopes {
            let mut one_by_one = BTreeSet::new();
            for person in people {
                if w.can(&person, permission, scope).await.0 {
                    one_by_one.insert(id(person));
                }
            }
            let at_once = w
                .access
                .holding_among(&people.map(id), permission, scope)
                .await
                .unwrap();
            assert_eq!(at_once, one_by_one, "{permission} in {scope}");
        }
    }
    w.drop().await;
}

#[tokio::test]
async fn granting_takes_only_the_grants_whose_role_allows_or_forbids() {
    let w = world().await;
    let teacher = w.granting(&w.teacher, UPDATE).await;
    assert_eq!(
        (teacher.allowed.clone(), teacher.denied.clone()),
        (BTreeSet::from([w.course]), BTreeSet::new()),
        "the course of the teacher's grant"
    );
    assert!(teacher.holds_along(&[w.category, w.course]));
    assert!(
        !teacher.holds_along(&[w.category, w.other_course]) && !teacher.holds_along(&[w.category]),
        "nothing outside it"
    );
    let learner = w.granting(&w.learner, UPDATE).await;
    assert!(
        learner.allowed.is_empty() && learner.denied.is_empty(),
        "a learner's grant gives no role that allows or forbids it: {learner:?}"
    );
    assert!(!learner.holds_along(&[w.category, w.course]));
    w.drop().await;
}

#[tokio::test]
async fn granting_takes_the_overrides_below_for_the_roles_the_actor_holds() {
    let w = world().await;
    let other = w
        .access
        .create_scope(w.campus, ScopeKind::Category)
        .await
        .unwrap();
    let manager = w.roles["manager"];
    assert!(
        w.granting(&w.manager, UPDATE).await.allowed.is_empty(),
        "managers do not change courses in these tests"
    );
    w.access
        .set_override(&w.admin, w.category, manager, UPDATE, Some(Value::Allow))
        .await
        .unwrap();
    let granting = w.granting(&w.manager, UPDATE).await;
    assert_eq!(
        granting.allowed,
        BTreeSet::from([w.category]),
        "an allow set below for a role held above"
    );
    assert!(granting.holds_along(&[w.category, w.course]));
    assert!(!granting.holds_along(&[other]), "and only there");

    let visitor = Actor::Visitor(w.campus);
    let guest = w.roles["guest"];
    w.access
        .set_override(&w.admin, w.campus, guest, VIEW, Some(Value::Deny))
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, w.category, guest, VIEW, Some(Value::Allow))
        .await
        .unwrap();
    let granting = w.granting(&visitor, VIEW).await;
    assert_eq!(
        granting.allowed,
        BTreeSet::from([w.category]),
        "the same for the guest role of a visitor"
    );
    assert!(granting.holds_along(&[w.category, w.course]) && !granting.holds_along(&[other]));
    w.drop().await;
}

#[tokio::test]
async fn granting_names_where_a_permission_allowed_above_is_refused_below() {
    let w = world().await;
    let forbidden = w
        .access
        .create_scope(w.campus, ScopeKind::Category)
        .await
        .unwrap();
    let denied = w
        .access
        .create_scope(w.campus, ScopeKind::Category)
        .await
        .unwrap();
    let manager = w.roles["manager"];
    w.access
        .set_role_value(&w.admin, manager, UPDATE, Some(Value::Allow))
        .await
        .unwrap();
    let everywhere = w.granting(&w.manager, UPDATE).await;
    assert_eq!(
        (everywhere.allowed.clone(), everywhere.denied.clone()),
        (BTreeSet::from([w.campus]), BTreeSet::new()),
        "the campus holds for everything below it"
    );
    assert!(everywhere.holds_along(&[w.category, w.course]));

    w.access
        .set_override(&w.admin, forbidden, manager, UPDATE, Some(Value::Forbid))
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, denied, manager, UPDATE, Some(Value::Deny))
        .await
        .unwrap();
    w.access
        .grant(&w.admin, w.roles["learner"], w.other_course, id(w.manager), None)
        .await
        .unwrap();
    w.access
        .set_role_value(&w.admin, w.roles["learner"], UPDATE, Some(Value::Forbid))
        .await
        .unwrap();
    let granting = w.granting(&w.manager, UPDATE).await;
    assert_eq!(
        granting.denied,
        BTreeSet::from([forbidden, denied, w.other_course]),
        "a forbid or a deny of the role, and a grant of a role that forbids"
    );
    assert!(!granting.holds_along(&[forbidden]) && !granting.holds_along(&[denied]));
    assert!(!granting.holds_along(&[w.category, w.other_course]));
    assert!(
        granting.holds_along(&[w.category, w.course]),
        "the rest still allows"
    );
    w.drop().await;
}

#[tokio::test]
async fn granting_reads_the_scopes_that_turn_an_answer_back_below_one_that_turned_it() {
    let w = world().await;
    let manager = w.roles["manager"];
    let below = w
        .access
        .create_scope(w.category, ScopeKind::Category)
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, w.campus, manager, UPDATE, Some(Value::Deny))
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, w.category, manager, UPDATE, Some(Value::Allow))
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, below, manager, UPDATE, Some(Value::Forbid))
        .await
        .unwrap();
    let granting = w.granting(&w.manager, UPDATE).await;
    assert_eq!(
        (granting.allowed.clone(), granting.denied.clone()),
        (BTreeSet::from([w.category]), BTreeSet::from([below])),
        "refused in the campus, allowed in a category and refused again in one of its own"
    );
    assert!(granting.holds_along(&[w.category]) && granting.holds_along(&[w.category, w.course]));
    assert!(!granting.holds_along(&[w.category, below]));

    w.access
        .set_override(&w.admin, w.campus, manager, UPDATE, Some(Value::Allow))
        .await
        .unwrap();
    let closed = w
        .access
        .create_scope(w.campus, ScopeKind::Category)
        .await
        .unwrap();
    let opened = w.access.create_scope(closed, ScopeKind::Course).await.unwrap();
    w.access
        .set_override(&w.admin, closed, manager, UPDATE, Some(Value::Deny))
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, opened, manager, UPDATE, Some(Value::Allow))
        .await
        .unwrap();
    let granting = w.granting(&w.manager, UPDATE).await;
    assert!(
        granting.denied.contains(&closed) && granting.allowed.contains(&opened),
        "allowed in the campus, refused in a category and allowed again in a course of it: {granting:?}"
    );
    assert!(!granting.holds_along(&[closed]) && granting.holds_along(&[closed, opened]));
    w.drop().await;
}

#[tokio::test]
async fn undeclared_and_retired_permissions_fail() {
    let w = world().await;
    assert_eq!(
        w.can(&w.teacher, "courses.course.teleport", w.course).await,
        (false, "unknown_permission")
    );
    w.access
        .sync(
            &[
                ("access", permissions::PERMISSIONS),
                ("courses", &COURSE_PERMISSIONS[..3]),
            ],
            &[],
        )
        .await
        .unwrap();
    assert_eq!(
        w.can(&w.teacher, SCRIPT, w.activity).await,
        (false, "unknown_permission"),
        "a permission no module declares any more is retired"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_permission_of_a_module_installed_later_reaches_the_existing_roles() {
    const AWARD: &str = "badges.badge.award";
    const BADGES: &[PermissionDeclaration] = &[PermissionDeclaration {
        code: AWARD,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Course,
    }];
    const BADGE_TEMPLATES: &[RoleTemplateDeclaration] = &[RoleTemplateDeclaration {
        code: "teacher",
        version: 1,
        values: &[(AWARD, Value::Allow)],
    }];
    let w = world().await;
    w.access
        .set_role_value(&w.admin, w.roles["teacher"], UPDATE, Some(Value::Deny))
        .await
        .unwrap();
    let mut templates: Vec<RoleTemplateDeclaration> = permissions::TEMPLATES
        .iter()
        .filter(|t| !TEMPLATES.iter().any(|x| x.code == t.code))
        .copied()
        .collect();
    templates.extend_from_slice(TEMPLATES);
    templates.extend_from_slice(BADGE_TEMPLATES);
    w.access
        .sync(
            &[
                ("access", permissions::PERMISSIONS),
                ("courses", COURSE_PERMISSIONS),
                ("badges", BADGES),
            ],
            &templates,
        )
        .await
        .unwrap();
    assert_eq!(
        w.can(&w.teacher, AWARD, w.course).await,
        (true, "allowed"),
        "the teacher role of the campus got the new permission from its template"
    );
    assert!(!w.can(&w.learner, AWARD, w.course).await.0);
    assert!(
        !w.can(&w.teacher, UPDATE, w.course).await.0,
        "a value the administrator changed stays as it is"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_forbid_cannot_be_allowed_again_below_where_it_is_set() {
    let w = world().await;
    let teacher = w.roles["teacher"];
    w.access
        .set_override(&w.admin, w.category, teacher, EDIT, Some(Value::Forbid))
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, w.course, teacher, EDIT, Some(Value::Allow))
        .await
        .unwrap();
    let decision = w.access.check(&w.teacher, EDIT, w.activity).await.unwrap();
    assert_eq!((decision.allowed, decision.rule), (false, "forbidden"));
    assert_eq!(
        decision.grants[0].set_at,
        Some(w.category),
        "the explanation names the scope that forbids"
    );

    w.access
        .set_override(&w.admin, w.category, teacher, EDIT, Some(Value::Deny))
        .await
        .unwrap();
    assert_eq!(
        w.can(&w.teacher, EDIT, w.activity).await,
        (true, "allowed"),
        "a deny can be allowed again"
    );

    w.access
        .set_role_value(&w.admin, teacher, EDIT, Some(Value::Forbid))
        .await
        .unwrap();
    assert_eq!(
        w.can(&w.teacher, EDIT, w.activity).await,
        (false, "forbidden"),
        "nor can the forbid of the role itself"
    );
    w.drop().await;
}

#[tokio::test]
async fn an_account_that_alone_manages_a_campus_stays_active() {
    let w = world().await;
    w.access.set_principal_active(id(w.manager), false).await.unwrap();
    let error = w
        .access
        .set_principal_active(id(w.admin), false)
        .await
        .unwrap_err();
    assert_eq!(
        (error.kind(), error.code()),
        (ErrorKind::Conflict, "access.campus_unmanaged")
    );
    assert!(
        w.can(&w.admin, GRANT_CREATE, w.campus).await.0,
        "the change is undone"
    );
    w.drop().await;
}

#[tokio::test]
async fn two_managers_removed_at_the_same_time_never_leave_a_campus_unmanaged() {
    let w = world().await;
    let mut first = w.db.begin().await.unwrap();
    w.access
        .set_principal_active_in(&mut first, id(w.manager), false)
        .await
        .unwrap();
    let (access, admin) = (w.access.clone(), id(w.admin));
    let second = tokio::spawn(async move { access.set_principal_active(admin, false).await });
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert!(!second.is_finished(), "the second change waits for the first");
    first.commit().await.unwrap();
    assert_eq!(
        second.await.unwrap().unwrap_err().code(),
        "access.campus_unmanaged",
        "and sees what it left"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_scope_created_while_its_branch_moves_gets_the_ancestors_of_the_new_place() {
    let w = world().await;
    let target = w
        .access
        .create_scope(w.campus, ScopeKind::Category)
        .await
        .unwrap();
    let mut moving = w.db.begin().await.unwrap();
    w.access
        .move_scope_in(&mut moving, w.category, target)
        .await
        .unwrap();
    let (access, section) = (w.access.clone(), w.section);
    let created = tokio::spawn(async move { access.create_scope(section, ScopeKind::Activity).await });
    let (access, db, category) = (w.access.clone(), w.db.clone(), w.category);
    let crossed = tokio::spawn(async move {
        let mut tx = db.begin().await.unwrap();
        let moved = access.move_scope_in(&mut tx, target, category).await;
        tx.commit().await.unwrap();
        moved
    });
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    moving.commit().await.unwrap();
    let activity = created.await.unwrap().unwrap();
    let path = w.access.path_of(activity).await.unwrap();
    assert!(
        path.iter().any(|s| s.id == target),
        "the new scope hangs from where its branch went: {path:?}"
    );
    assert_eq!(
        crossed.await.unwrap().unwrap_err().code(),
        "access.scope_parent_invalid",
        "a move that crosses the first would make a cycle"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_request_with_a_token_does_only_what_the_token_carries() {
    let w = world().await;
    let acting = Acting {
        actor: w.teacher,
        carried: Some(vec![Carried {
            permission: EDIT.to_owned(),
            scope: w.section,
        }]),
        session: None,
    };
    within_token(acting, async {
        assert_eq!(w.can(&w.teacher, EDIT, w.activity).await, (true, "allowed"));
        assert_eq!(
            w.can(&w.teacher, EDIT, w.course).await,
            (false, "token_scope"),
            "nothing above where the token carries it"
        );
        let error = w.access.require(&w.teacher, UPDATE, w.course).await.unwrap_err();
        assert_eq!(error.code(), "access.token_scope", "nor another permission");
        let scopes = w.access.allowed_scopes(&w.teacher, EDIT).await.unwrap();
        assert!(scopes.contains(&w.section) && !scopes.contains(&w.course));
        assert_eq!(w.access.allowed_scopes(&w.teacher, VIEW).await.unwrap(), []);
        let mut conn = w.db.pool().acquire().await.unwrap();
        let granting = w
            .access
            .granting_in(&mut conn, &w.teacher, EDIT, w.campus, &[ScopeKind::Section])
            .await
            .unwrap();
        assert_eq!(granting.allowed, BTreeSet::from([w.section]));
        assert!(
            w.can(&w.learner, VIEW, w.course).await.0,
            "a question about someone else is not limited"
        );
    })
    .await;
    assert!(w.can(&w.teacher, EDIT, w.course).await.0);
    w.drop().await;
}

#[tokio::test]
async fn what_a_person_has_as_themselves_is_refused_to_a_token() {
    let w = world().await;
    let teacher = w.roles["teacher"];
    let person = Acting {
        actor: w.teacher,
        carried: None,
        session: None,
    };
    let token = Acting {
        actor: w.teacher,
        carried: Some(vec![Carried {
            permission: EDIT.to_owned(),
            scope: w.course,
        }]),
        session: None,
    };
    assert!(person_only().is_ok(), "outside a request");
    within_token(person, async {
        assert!(person_only().is_ok(), "with a session");
        assert!(
            w.access
                .holds_role(id(w.teacher), teacher, w.course)
                .await
                .unwrap()
        );
    })
    .await;
    within_token(token, async {
        assert_eq!(person_only().unwrap_err().code(), "access.token_personal");
        assert!(
            !w.access
                .holds_role(id(w.teacher), teacher, w.course)
                .await
                .unwrap(),
            "a token acts by what it carries, not by the roles of its account"
        );
    })
    .await;
    w.drop().await;
}

#[tokio::test]
async fn a_check_of_a_scope_that_does_not_exist_is_not_found() {
    let w = world().await;
    let gone = ScopeId::generate();
    assert_eq!(
        w.access.check(&w.admin, VIEW, gone).await.unwrap_err().code(),
        "access.scope_not_found"
    );
    let mut conn = w.db.pool().acquire().await.unwrap();
    assert_eq!(
        w.access
            .granting_in(&mut conn, &w.admin, VIEW, gone, &[ScopeKind::Course])
            .await
            .unwrap_err()
            .code(),
        "access.scope_not_found"
    );
    drop(conn);
    w.drop().await;
}

#[tokio::test]
async fn the_abilities_of_an_actor_are_what_every_check_there_would_allow() {
    let w = world().await;
    let teacher = w.roles["teacher"];
    w.access
        .set_override(&w.admin, w.category, teacher, EDIT, Some(Value::Forbid))
        .await
        .unwrap();
    w.access
        .set_override(&w.admin, w.course, w.roles["learner"], UPDATE, Some(Value::Allow))
        .await
        .unwrap();
    let session = w
        .access
        .start_view_as(&w.browsing(w.teacher), w.course, w.roles["learner"])
        .await
        .unwrap();
    let declared: Vec<String> = COURSE_PERMISSIONS
        .iter()
        .chain(permissions::PERMISSIONS)
        .map(|p| p.code.to_owned())
        .collect();
    let agree = async |actor: Actor| {
        for scope in [
            w.campus,
            w.category,
            w.course,
            w.section,
            w.activity,
            w.other_course,
        ] {
            let mut checked = Vec::new();
            for code in &declared {
                if w.access.check(&actor, code, scope).await.unwrap().allowed {
                    checked.push(code.clone());
                }
            }
            checked.sort();
            checked.dedup();
            let mut able: Vec<String> = w
                .access
                .abilities(&actor, scope)
                .await
                .unwrap()
                .into_iter()
                .map(|p| p.code)
                .collect();
            able.sort();
            assert_eq!(able, checked, "{actor:?} in {scope}");
        }
    };
    for actor in [
        w.admin,
        w.teacher,
        w.learner,
        Actor::Visitor(w.campus),
        Actor::ViewAs(id(w.teacher), session.id),
    ] {
        agree(actor).await;
    }
    w.access.set_frozen(&w.admin, w.course, true).await.unwrap();
    agree(w.admin).await;
    let acting = Acting {
        actor: w.admin,
        carried: Some(vec![Carried {
            permission: VIEW.to_owned(),
            scope: w.course,
        }]),
        session: None,
    };
    within_token(acting, agree(w.admin)).await;
    let error = w
        .access
        .abilities(&w.admin, ScopeId::generate())
        .await
        .unwrap_err();
    assert_eq!(error.code(), "access.scope_not_found");
    w.drop().await;
}

/// The events told since the one with this many before it, as their code, who made them and what they say: in the order
/// they were written, whatever the clock of the database says of different objects.
async fn told(w: &World, after: i64) -> Vec<(String, Option<uuid::Uuid>, serde_json::Value)> {
    let events = w.db.prefix().schema("events");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "select type_code, actor, payload from {events}.\"event\"
         order by xmin::text::bigint, cmin::text::bigint, id offset $1"
    )))
    .bind(after)
    .fetch_all(w.db.pool())
    .await
    .unwrap()
    .iter()
    .map(|r| (r.get(0), r.get(1), r.get(2)))
    .collect()
}

/// How many rows a table of events holds.
async fn how_many(w: &World, table: &str) -> i64 {
    let events = w.db.prefix().schema("events");
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {events}.\"{table}\""
    )))
    .fetch_one(w.db.pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn every_change_of_who_may_do_what_is_told_and_audited_with_it() {
    let w = world().await;
    let (before, audited) = (how_many(&w, "event").await, how_many(&w, "audit_entry").await);
    let (learner, teacher) = (w.roles["learner"], w.roles["teacher"]);
    let outsider = id(w.outsider);
    let grant = w
        .access
        .grant(&w.manager, learner, w.other_course, outsider, None)
        .await
        .unwrap();
    w.access.revoke(&w.manager, grant).await.unwrap();
    w.access
        .set_override(&w.admin, w.course, learner, EDIT, Some(Value::Allow))
        .await
        .unwrap();
    let role = w
        .access
        .create_role(&w.admin, w.campus, "tutor", "teacher", &[ScopeKind::Course])
        .await
        .unwrap();
    w.access.set_role_value(&w.admin, role, EDIT, None).await.unwrap();
    w.access
        .change_role(
            &w.admin,
            role,
            None,
            &kampus_access::RoleChange {
                allowances: Some(kampus_access::Allowances {
                    grant: BTreeSet::from([learner]),
                    ..kampus_access::Allowances::default()
                }),
                ..kampus_access::RoleChange::default()
            },
        )
        .await
        .unwrap();
    w.access
        .set_role_second_factor(&w.admin, role, true)
        .await
        .unwrap();
    w.access
        .reset_to_template(&w.admin, role, None, true)
        .await
        .unwrap();
    let browser = w.browsing(w.admin);
    w.access.start_view_as(&browser, w.course, teacher).await.unwrap();
    w.access.end_view_as(&browser, w.course).await.unwrap();
    w.access.set_frozen(&w.admin, w.other_course, true).await.unwrap();
    w.access.set_frozen(&w.admin, w.other_course, true).await.unwrap();

    let events = told(&w, before).await;
    let codes: Vec<&str> = events.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(
        codes,
        [
            "access.grant_created",
            "access.grant_removed",
            "access.override_changed",
            "access.role_created",
            "access.role_updated",
            "access.role_updated",
            "access.role_updated",
            "access.role_updated",
            "access.view_as_started",
            "access.view_as_ended",
            "access.scope_frozen",
        ],
        "one each, and none for a change that changes nothing"
    );
    assert_eq!(
        how_many(&w, "audit_entry").await - audited,
        11,
        "all of them audited"
    );
    assert_eq!(events[0].1, Some(id(w.manager).as_uuid()));
    assert_eq!(events[0].2["principal"], outsider.to_string());
    assert_eq!(events[1].2["role"], learner.to_string());
    assert_eq!(
        (&events[2].2["before"], &events[2].2["value"]),
        (&serde_json::Value::Null, &serde_json::json!("allow"))
    );
    let whats: Vec<_> = events[4..8].iter().map(|e| e.2["what"].clone()).collect();
    assert_eq!(whats, ["permissions", "allowances", "second_factor", "template"]);
    w.drop().await;
}

#[tokio::test]
async fn grants_given_and_taken_together_are_told_one_by_one() {
    let w = world().await;
    let (before, audited) = (how_many(&w, "event").await, how_many(&w, "audit_entry").await);
    let learner = w.roles["learner"];
    let from = kampus_common::Timestamp::parse_rfc3339("2027-01-10T09:00:00Z").unwrap();
    let people = [(id(w.outsider), from, None), (id(w.manager), from, None)];
    let mut tx = w.db.begin().await.unwrap();
    let grants = w
        .access
        .grant_many_for_module_in(&mut tx, "enrol", learner, w.course, &people)
        .await
        .unwrap();
    w.access
        .revoke_many_for_module_in(&mut tx, "enrol", &grants)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let events = told(&w, before).await;
    assert_eq!(events.len(), 4);
    assert_eq!(
        how_many(&w, "audit_entry").await - audited,
        4,
        "all of them audited"
    );
    for (code, moment) in [
        ("access.grant_created", &events[..2]),
        ("access.grant_removed", &events[2..]),
    ] {
        assert!(moment.iter().all(|e| e.0 == code));
        for (grant, (person, _, _)) in grants.iter().zip(&people) {
            let of = moment.iter().find(|e| e.2["grant"] == grant.to_string()).unwrap();
            assert_eq!(of.2["principal"], person.to_string());
            assert_eq!(of.2["scope"], w.course.to_string());
            assert_eq!(of.2["role"], learner.to_string());
            assert_eq!(of.2["module"], "enrol");
        }
    }
    assert_eq!(
        events[0].2["valid_from"].as_str().unwrap()[..19],
        *"2027-01-10T09:00:00"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_change_that_does_not_happen_tells_nothing() {
    let w = world().await;
    let before = how_many(&w, "event").await;
    let learner = w.roles["learner"];
    assert!(
        w.access
            .grant(&w.outsider, learner, w.course, id(w.outsider), None)
            .await
            .is_err()
    );
    let mut tx = w.db.begin().await.unwrap();
    w.access
        .grant_for_module_in(&mut tx, "enrol", learner, w.course, id(w.outsider), None)
        .await
        .unwrap();
    let extra = w
        .access
        .create_scope_in(&mut tx, w.course, ScopeKind::Section)
        .await
        .unwrap();
    w.access.move_scope_in(&mut tx, extra, w.section).await.unwrap();
    w.access.delete_scope_in(&mut tx, extra).await.unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(how_many(&w, "event").await, before);

    let mut tx = w.db.begin().await.unwrap();
    let extra = w
        .access
        .create_scope_in(&mut tx, w.course, ScopeKind::Section)
        .await
        .unwrap();
    w.access.move_scope_in(&mut tx, extra, w.section).await.unwrap();
    w.access.delete_scope_in(&mut tx, extra).await.unwrap();
    tx.commit().await.unwrap();
    let events = told(&w, before).await;
    let codes: Vec<&str> = events.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(
        codes,
        [
            "access.scope_created",
            "access.scope_moved",
            "access.scope_deleted"
        ]
    );
    assert_eq!(events[1].2["from"], w.course.to_string());
    assert_eq!(events[1].2["parent"], w.section.to_string());
    w.drop().await;
}

#[tokio::test]
async fn a_role_is_granted_only_in_the_campus_it_belongs_to() {
    let w = world().await;
    let someone = PrincipalId::generate();
    w.access.create_principal(someone, w.campus).await.unwrap();
    let platform = w.access.platform().await.unwrap().unwrap();
    let elsewhere = w.access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    let foreign = w.access.install_campus_roles(elsewhere).await.unwrap();
    let refused = w
        .access
        .grant_for_module("setup", foreign["learner"], w.course, someone, None)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.role_of_another_campus");
    assert_eq!(refused.fields()[0].field, "role");
    assert!(
        w.access
            .grant_for_module("setup", w.roles["learner"], w.course, someone, None)
            .await
            .is_ok()
    );
    w.drop().await;
}
