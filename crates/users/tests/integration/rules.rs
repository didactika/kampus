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
// @package   kampus-users
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! One test per behaviour of users, against PostgreSQL: profiles, preferences and system groups.

use std::sync::Arc;
use std::time::Duration;

use kampus_access::{Access, Actor, PrincipalId, ScopeId, ScopeKind};
use kampus_common::{ErrorKind, PageRequest, Result, SystemClock};
use kampus_db::{ActionContext, Database, Prefix, Upgrader};
use kampus_identity::{
    AccountFilter, AccountId, AccountStatus, FixedPolicies, Identity, MemoryCourier, Notice, PasswordCost,
    SecretKey,
};
use kampus_module::{PreferenceDeclaration, ValueKind};
use kampus_users::{GroupKind, GroupRule, Member, NamedLine, Origin, ProfileFields, RuleField, Users};
use serde_json::json;

/// The preferences the tests declare, as a notification module would.
const PREFERENCES: &[PreferenceDeclaration] = &[
    PreferenceDeclaration {
        key: "notify.digest",
        summary: "How often the digest arrives",
        kind: ValueKind::Choice {
            options: &["daily", "weekly"],
            default: "weekly",
        },
    },
    PreferenceDeclaration {
        key: "notify.enabled",
        summary: "Whether notifications arrive",
        kind: ValueKind::Boolean { default: true },
    },
];

/// A campus with a category, its administrator and people.
struct World {
    /// The service.
    users: Users,
    /// Access.
    access: Access,
    /// The database.
    db: Database,
    /// The campus.
    campus: ScopeId,
    /// A category of the campus.
    category: ScopeId,
    /// The campus administrator.
    admin: Actor,
    /// Identity, to create people.
    identity: Identity,
    /// The messages identity sent.
    courier: Arc<MemoryCourier>,
}

/// The error kind and code of a result.
fn error<T: std::fmt::Debug>(result: Result<T>) -> (ErrorKind, String) {
    let error = result.expect_err("the operation fails");
    (error.kind(), error.code().to_owned())
}

/// Builds the world in an installation of its own prefix.
async fn world() -> World {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = uuid::Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("u{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    let modules = [
        &kampus_events::MODULE,
        &kampus_access::MODULE,
        &kampus_identity::MODULE,
        &kampus_files::MODULE,
        &kampus_customise::MODULE,
        &kampus_users::MODULE,
    ];
    let schemas: Vec<_> = modules.iter().map(|m| m.schema()).collect();
    Upgrader::new(&db, &schemas, "0.1.0").apply(true).await.unwrap();
    let clock = Arc::new(SystemClock);
    let access = Access::new(db.clone(), clock.clone());
    access.sync_modules(&modules).await.unwrap();
    kampus_events::Events::new(db.clone())
        .sync_declarations(&modules)
        .await
        .unwrap();
    let platform = access.create_platform().await.unwrap();
    let campus = access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    let category = access.create_scope(campus, ScopeKind::Category).await.unwrap();
    let roles = access.install_campus_roles(campus).await.unwrap();
    let admin = PrincipalId::generate();
    access.create_principal(admin, campus).await.unwrap();
    access
        .grant_for_module("setup", roles["campus_administrator"], campus, admin, None)
        .await
        .unwrap();
    let courier = Arc::new(MemoryCourier::default());
    let identity = Identity::new(
        db.clone(),
        access.clone(),
        clock,
        Arc::new(FixedPolicies::default()),
        courier.clone(),
        SecretKey::generate().unwrap(),
    )
    .with_password_cost(PasswordCost {
        memory_kib: 64,
        iterations: 1,
        parallelism: 1,
    });
    let users = Users::new(db.clone(), access.clone(), identity.clone(), PREFERENCES.to_vec());
    World {
        users,
        access,
        db,
        campus,
        category,
        admin: Actor::Principal(admin),
        identity,
        courier,
    }
}

impl World {
    /// Invites a person to the campus and accepts the invitation.
    async fn person(&self, email: &str) -> AccountId {
        let id = self
            .identity
            .invite(&self.admin, self.campus, email, None)
            .await
            .unwrap();
        let Some(Notice::Invitation { token }) = self.courier.last_to(email).map(|m| m.notice) else {
            panic!("an invitation was sent");
        };
        self.identity
            .accept_invitation(&token, "a-long-and-quiet-river")
            .await
            .unwrap();
        id
    }

    /// Drops the installation.
    async fn drop(self) {
        for module in [
            "users",
            "customise",
            "files",
            "identity",
            "access",
            "events",
            "db",
        ] {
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

/// A profile with these names and language.
fn fields(given: &str, language: &str) -> ProfileFields {
    ProfileFields {
        given_name: Some(given.to_owned()),
        language_code: Some(language.to_owned()),
        time_zone: Some("Europe/Madrid".to_owned()),
        ..ProfileFields::default()
    }
}

/// What was told of profiles, in order: who changed it and what the event says.
async fn profiles_told(w: &World) -> Vec<(Option<uuid::Uuid>, serde_json::Value)> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "select actor, payload from {}.\"event\" where type_code = 'users.profile_updated' order by occurred_at, id",
        w.db.prefix().schema("events")
    )))
    .fetch_all(w.db.pool())
    .await
    .unwrap()
    .iter()
    .map(|r| (sqlx::Row::get(r, 0), sqlx::Row::get(r, 1)))
    .collect()
}

#[tokio::test]
async fn a_changed_profile_tells_which_fields_and_not_what_they_hold() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let me = Actor::Principal(ana);
    for (actor, given) in [(&me, "Ana"), (&me, "Ana"), (&w.admin, "Ana María")] {
        w.users
            .update_profile(actor, ana, fields(given, "es"), None)
            .await
            .unwrap();
    }
    assert!(
        w.users
            .update_profile(&me, ana, fields("Stale", "es"), Some(1))
            .await
            .is_err()
    );
    let Actor::Principal(admin) = w.admin else {
        panic!("the administrator is a person");
    };
    assert_eq!(
        profiles_told(&w).await,
        [
            (
                Some(ana.as_uuid()),
                serde_json::json!({ "account": ana, "fields": ["given_name", "language_code", "time_zone"] })
            ),
            (
                Some(admin.as_uuid()),
                serde_json::json!({ "account": ana, "fields": ["given_name"] })
            ),
        ],
        "nothing for a save that changes nothing nor for one that is refused"
    );
    w.drop().await;
}

#[tokio::test]
async fn everyone_edits_their_own_profile_with_if_match() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let me = Actor::Principal(ana);
    let empty = w.users.profile(&me, ana).await.unwrap();
    assert_eq!((empty.given_name, empty.version), (None, 0));

    let saved = w
        .users
        .update_profile(&me, ana, fields("Ana", "es"), Some(0))
        .await
        .unwrap();
    assert_eq!((saved.given_name.as_deref(), saved.version), (Some("Ana"), 1));
    let again = w
        .users
        .update_profile(&me, ana, fields("Ana María", "es"), Some(1))
        .await
        .unwrap();
    assert_eq!(again.version, 2);
    assert_eq!(
        error(
            w.users
                .update_profile(&me, ana, fields("Stale", "es"), Some(1))
                .await
        )
        .0,
        ErrorKind::PreconditionFailed,
        "a profile changed since it was read is not overwritten"
    );
    assert_eq!(
        w.users.profile(&me, ana).await.unwrap().given_name.as_deref(),
        Some("Ana María")
    );
    assert_eq!(
        error(
            w.users
                .update_profile(&me, ana, fields("Ana", "Spanish"), None)
                .await
        )
        .1,
        "users.profile_invalid"
    );
    w.drop().await;
}

#[tokio::test]
async fn someone_elses_profile_needs_its_permission() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let bea = w.person("bea@example.org").await;
    let as_bea = Actor::Principal(bea);
    assert_eq!(
        error(w.users.profile(&as_bea, ana).await).0,
        ErrorKind::PermissionDenied
    );
    assert_eq!(
        error(
            w.users
                .update_profile(&as_bea, ana, fields("Ana", "es"), None)
                .await
        )
        .0,
        ErrorKind::PermissionDenied
    );
    w.users
        .update_profile(&w.admin, ana, fields("Ana", "es"), None)
        .await
        .unwrap();
    assert_eq!(
        w.users
            .profile(&w.admin, ana)
            .await
            .unwrap()
            .given_name
            .as_deref(),
        Some("Ana")
    );
    w.drop().await;
}

#[tokio::test]
async fn preferences_are_declared_typed_and_default() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let me = Actor::Principal(ana);
    assert_eq!(
        w.users.preferences(&me, ana).await.unwrap(),
        [
            ("notify.digest", json!("weekly")),
            ("notify.enabled", json!(true))
        ]
    );
    w.users
        .set_preference(&me, ana, "notify.digest", Some(json!("daily")))
        .await
        .unwrap();
    assert_eq!(w.users.preferences(&me, ana).await.unwrap()[0].1, json!("daily"));
    assert_eq!(
        error(
            w.users
                .set_preference(&me, ana, "notify.digest", Some(json!("hourly")))
                .await
        )
        .1,
        "users.preference_invalid"
    );
    assert_eq!(
        error(
            w.users
                .set_preference(&me, ana, "notify.enabled", Some(json!("yes")))
                .await
        )
        .1,
        "users.preference_invalid"
    );
    assert_eq!(
        error(
            w.users
                .set_preference(&me, ana, "theme.colour", Some(json!("red")))
                .await
        )
        .1,
        "users.preference_unknown"
    );
    w.users
        .set_preference(&me, ana, "notify.digest", None)
        .await
        .unwrap();
    assert_eq!(w.users.preferences(&me, ana).await.unwrap()[0].1, json!("weekly"));
    w.drop().await;
}

#[tokio::test]
async fn a_rule_or_a_sync_removes_only_the_memberships_it_made() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let bea = w.person("bea@example.org").await;
    let eva = w.person("eva@example.org").await;
    for (person, language) in [(ana, "es"), (bea, "es"), (eva, "en")] {
        w.users
            .update_profile(
                &Actor::Principal(person),
                person,
                fields("Someone", language),
                None,
            )
            .await
            .unwrap();
    }
    let rule = GroupKind::Rule(GroupRule {
        field: RuleField::LanguageCode,
        equals: "es".to_owned(),
    });
    assert_eq!(
        error(
            w.users
                .create_group(&Actor::Principal(ana), w.campus, "es", "Spanish", rule.clone())
                .await
        )
        .0,
        ErrorKind::PermissionDenied
    );
    let group = w
        .users
        .create_group(&w.admin, w.category, "es", "Spanish speakers", rule)
        .await
        .unwrap();
    assert_eq!(
        error(
            w.users
                .create_group(&w.admin, w.category, "es", "Again", GroupKind::Manual)
                .await
        )
        .1,
        "users.group_exists"
    );

    assert_eq!(w.users.apply_rule(&w.admin, group).await.unwrap(), 2);
    w.users.add_member(&w.admin, group, ana).await.unwrap();
    w.users
        .replace_members(group, Origin::Sync, &[eva])
        .await
        .unwrap();
    let members = w.users.members(&w.admin, group).await.unwrap();
    assert_eq!(
        members.len(),
        4,
        "ana by rule and by hand, bea by rule, eva by sync"
    );

    w.users
        .update_profile(&Actor::Principal(ana), ana, fields("Someone", "en"), None)
        .await
        .unwrap();
    assert_eq!(w.users.apply_rule(&w.admin, group).await.unwrap(), 1);
    w.users.replace_members(group, Origin::Sync, &[]).await.unwrap();
    let members = w.users.members(&w.admin, group).await.unwrap();
    let mut expected = vec![
        Member {
            account: ana,
            origin: Origin::Manual,
        },
        Member {
            account: bea,
            origin: Origin::Rule,
        },
    ];
    expected.sort_by_key(|m| m.account.as_uuid());
    assert_eq!(
        members, expected,
        "the rule left ana's own membership, the sync left the others"
    );

    w.users.remove_member(&w.admin, group, ana).await.unwrap();
    assert_eq!(
        w.users.members(&w.admin, group).await.unwrap(),
        [Member {
            account: bea,
            origin: Origin::Rule,
        }],
        "removing by hand leaves the rule's memberships"
    );
    let owned = w.users.remove_member(&w.admin, group, bea).await.unwrap_err();
    assert_eq!(owned.code(), "users.group_member_owned");
    assert_eq!(owned.params(), [("origin".to_owned(), "rule".to_owned())]);
    let nobody = AccountId::generate();
    assert_eq!(
        error(w.users.replace_members(group, Origin::Sync, &[nobody]).await).1,
        "users.group_member_unknown"
    );
    assert_eq!(
        error(w.users.replace_members(group, Origin::Manual, &[]).await).1,
        "users.origin_manual"
    );
    w.drop().await;
}

#[tokio::test]
async fn system_groups_live_in_a_campus_or_a_category() {
    let w = world().await;
    let course = w
        .access
        .create_scope(w.category, ScopeKind::Course)
        .await
        .unwrap();
    assert_eq!(
        error(
            w.users
                .create_group(&w.admin, course, "c", "Course", GroupKind::Manual)
                .await
        )
        .1,
        "users.group_invalid"
    );
    w.users
        .create_group(&w.admin, w.campus, "all", "Everyone", GroupKind::Manual)
        .await
        .unwrap();
    w.drop().await;
}

#[tokio::test]
async fn a_system_group_is_created_once_and_found_by_the_identifier_a_system_gives_it() {
    let w = world().await;
    let sis = |code: &str| kampus_db::references::ExternalReference::new("sis", code).unwrap();
    let (cohort, created) = w
        .users
        .ensure_group_by_reference(
            &w.admin,
            w.category,
            &sis("COH-2026"),
            ("c2026", "Cohort 2026"),
            GroupKind::Manual,
        )
        .await
        .unwrap();
    assert!(created);
    let (same, created) = w
        .users
        .ensure_group_by_reference(
            &w.admin,
            w.category,
            &sis("COH-2026"),
            ("other", "Other"),
            GroupKind::Manual,
        )
        .await
        .unwrap();
    assert_eq!((same, created), (cohort, false));
    assert_eq!(
        w.users
            .group_by_reference(w.campus, &sis("COH-2026"))
            .await
            .unwrap(),
        Some(cohort)
    );
    let manual = w
        .users
        .create_group(&w.admin, w.campus, "staff", "Staff", GroupKind::Manual)
        .await
        .unwrap();
    let taken = w
        .users
        .set_group_reference(&w.admin, manual, &sis("COH-2026"))
        .await
        .unwrap_err();
    assert_eq!(taken.code(), "references.taken");
    w.users
        .set_group_reference(&w.admin, manual, &sis("STAFF"))
        .await
        .unwrap();
    assert_eq!(
        w.users.group_external_references(&w.admin, manual).await.unwrap(),
        [sis("STAFF")]
    );
    w.users
        .remove_group_reference(&w.admin, manual, "sis")
        .await
        .unwrap();
    assert_eq!(
        w.users
            .remove_group_reference(&w.admin, manual, "sis")
            .await
            .unwrap_err()
            .code(),
        "references.not_found"
    );
    w.drop().await;
}

#[tokio::test]
async fn an_erasure_leaves_nothing_of_the_person_and_tells_their_groups() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let me = Actor::Principal(ana);
    w.users
        .update_profile(&me, ana, fields("Ana", "es"), None)
        .await
        .unwrap();
    w.users
        .set_preference(&me, ana, "notify.digest", Some(json!("daily")))
        .await
        .unwrap();
    let group = w
        .users
        .create_group(&w.admin, w.campus, "staff", "Staff", GroupKind::Manual)
        .await
        .unwrap();
    w.users.add_member(&w.admin, group, ana).await.unwrap();
    let data = w.users.personal_data(ana).await.unwrap();
    assert_eq!(data["profile"]["given_name"], "Ana");
    assert_eq!(data["preference"]["notify.digest"], "daily");
    assert_eq!(data["system_group"][0]["code"], "staff");

    let changes = async || -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select count(*) from {}.\"event\" where type_code = 'users.system_group_members_changed'",
            w.db.prefix().schema("events")
        )))
        .fetch_one(w.db.pool())
        .await
        .unwrap()
    };
    let before = changes().await;
    w.users.erase_personal_data(ana).await.unwrap();
    assert_eq!(changes().await, before + 1);
    let data = w.users.personal_data(ana).await.unwrap();
    assert_eq!(
        data,
        json!({ "profile": null, "profile_picture": null, "preference": {}, "system_group": [] })
    );
    w.identity.erase_account(ana).await.unwrap();
    let names = w.users.names(&[ana]).await.unwrap();
    assert!(names[&ana].starts_with("deleted-"), "{names:?}");
    w.drop().await;
}

#[tokio::test]
async fn a_list_of_people_is_read_by_name_a_page_at_a_time() {
    let w = world().await;
    let mut lines = Vec::new();
    for (email, given, family) in [
        ("d1@example.org", Some("Óscar"), Some("Núñez")),
        ("d2@example.org", Some("ana"), Some("Pérez")),
        ("d3@example.org", None, None),
        ("d4@example.org", Some("Ana"), Some("Pérez")),
        ("d5@example.org", Some("100%"), Some("Real")),
        ("d6@example.org", Some("Deleted"), Some("Soon")),
    ] {
        let person = w.person(email).await;
        if given.is_some() {
            let fields = ProfileFields {
                given_name: given.map(str::to_owned),
                family_name: family.map(str::to_owned),
                ..ProfileFields::default()
            };
            w.users
                .update_profile(&Actor::Principal(person), person, fields, None)
                .await
                .unwrap();
        }
        lines.push((uuid::Uuid::now_v7(), person));
    }
    w.identity.erase_account(lines[5].1).await.unwrap();
    let read = async |search: Option<&str>, limit: u32, after: Option<String>| {
        let page = PageRequest::new(Some(limit), after.as_deref()).unwrap();
        w.users.page_by_name(&lines, search, &page).await.unwrap()
    };
    let mut names = Vec::new();
    let mut after = None;
    loop {
        let page = read(None, 2, after).await;
        assert_eq!(page.total, 5, "a deleted account is on no list");
        names.extend(page.lines.into_iter().map(|line| line.name));
        after = page.next.map(|cursor| cursor.encode());
        if after.is_none() {
            break;
        }
    }
    assert_eq!(
        names,
        [
            "100% Real",
            "ana Pérez",
            "Ana Pérez",
            "d3@example.org",
            "Óscar Núñez"
        ],
        "two people of one name keep the order of their lines"
    );
    for (search, expected) in [
        ("nunez OSCAR", vec!["Óscar Núñez"]),
        ("0%", vec!["100% Real"]),
        ("a%z", vec![]),
        ("d3@", vec!["d3@example.org"]),
        ("  ", names.iter().map(String::as_str).collect()),
    ] {
        let page = read(Some(search), 10, None).await;
        let found: Vec<&str> = page.lines.iter().map(|line| line.name.as_str()).collect();
        assert_eq!(found, expected, "{search}");
        assert_eq!(page.total, i64::try_from(expected.len()).unwrap());
    }
    let name_of = |line: &Option<NamedLine>| line.as_ref().map_or_else(String::new, |line| line.name.clone());
    for (search, from, who, expected) in [
        (None, 0, 4, ("", "ana Pérez", Some(1), 5)),
        (None, 0, 2, ("Ana Pérez", "Óscar Núñez", Some(4), 5)),
        (None, 0, 0, ("d3@example.org", "", Some(5), 5)),
        (Some("a perez"), 0, 1, ("", "Ana Pérez", Some(1), 2)),
        (Some("a perez"), 0, 2, ("Ana Pérez", "", None, 2)),
        (None, 1, 0, ("d3@example.org", "", None, 4)),
    ] {
        let beside = w
            .users
            .beside_by_name(&lines[from..], search, lines[who])
            .await
            .unwrap();
        assert_eq!(
            (
                name_of(&beside.previous).as_str(),
                name_of(&beside.next).as_str(),
                beside.place,
                beside.total
            ),
            expected,
            "{search:?} {who}"
        );
    }
    let places = [
        (lines[4].0, "1".to_owned()),
        (lines[1].0, "2".to_owned()),
        (lines[0].0, "2".to_owned()),
    ];
    let mut shown = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = PageRequest::new(Some(2), after.as_deref()).unwrap();
        let page = w.users.page_by_place(&lines, &places, None, &page).await.unwrap();
        shown.extend(page.lines.into_iter().map(|line| line.name));
        after = page.next.map(|cursor| cursor.encode());
        if after.is_none() {
            break;
        }
    }
    assert_eq!(
        shown,
        [
            "100% Real",
            "ana Pérez",
            "Óscar Núñez",
            "Ana Pérez",
            "d3@example.org"
        ],
        "a place goes before the name, and who has none comes last"
    );
    let beside = w
        .users
        .beside_by_place(&lines, &places, None, lines[0])
        .await
        .unwrap();
    assert_eq!(
        (name_of(&beside.previous), name_of(&beside.next), beside.place),
        ("ana Pérez".to_owned(), "Ana Pérez".to_owned(), Some(3))
    );
    let empty = w
        .users
        .page_by_name(&[], None, &PageRequest::default())
        .await
        .unwrap();
    assert_eq!((empty.lines.len(), empty.next, empty.total), (0, None, 0));
    w.drop().await;
}

#[tokio::test]
async fn whoever_is_beside_somebody_is_found_at_once_among_very_many() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let mut lines: Vec<_> = (0..100_000)
        .map(|_| (uuid::Uuid::now_v7(), AccountId::generate()))
        .collect();
    let who = (uuid::Uuid::now_v7(), ana);
    for listed in [false, true] {
        if listed {
            lines.push(who);
        }
        // More times than it takes the database to settle on one plan for any list, on every connection.
        for time in 1..=12 {
            let beside = w.users.beside_by_name(&lines, None, who);
            let beside = tokio::time::timeout(Duration::from_secs(4), beside)
                .await
                .unwrap_or_else(|_| panic!("the {time}th time compares each line with all the others"))
                .unwrap();
            assert_eq!(beside.previous.map(|line| line.key), Some(lines[99_999].0));
            assert_eq!(beside.place, listed.then_some(100_001));
            assert_eq!(beside.total, 100_000 + i64::from(listed));
        }
    }
    w.drop().await;
}

#[tokio::test]
async fn the_profiles_there_were_are_found_by_name_after_the_upgrade() {
    let w = world().await;
    let person = w.person("zoe@example.org").await;
    let fields = ProfileFields {
        display_name: Some("Zoë Ibáñez".to_owned()),
        ..ProfileFields::default()
    };
    w.users
        .update_profile(&Actor::Principal(person), person, fields, None)
        .await
        .unwrap();
    let context = ActionContext {
        module: "users",
        prefix: w.db.prefix().clone(),
        release: "0.1.0".to_owned(),
    };
    let mut conn = w.db.pool().acquire().await.unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {} set search_name = ''",
        context.table("profile")
    )))
    .execute(&mut *conn)
    .await
    .unwrap();
    let steps = kampus_users::MODULE.schema().steps;
    let step = steps.iter().find(|s| s.sequence == 5).unwrap();
    (step.action.unwrap().run)(&mut conn, &context).await.unwrap();
    drop(conn);
    let page = w
        .users
        .page_by_name(
            &[(uuid::Uuid::now_v7(), person)],
            Some("zoe ibanez"),
            &PageRequest::default(),
        )
        .await
        .unwrap();
    assert_eq!(page.total, 1);
    w.drop().await;
}

#[tokio::test]
async fn a_group_has_people_of_its_campus_and_a_rule_only_when_it_was_given_one() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let group = w
        .users
        .create_group(&w.admin, w.category, "lab", "Laboratory", GroupKind::Manual)
        .await
        .unwrap();
    assert_eq!(
        error(w.users.apply_rule(&w.admin, group).await).1,
        "users.group_without_rule"
    );
    assert_eq!(
        error(
            w.users
                .replace_members(group, kampus_users::Origin::Manual, &[ana])
                .await
        )
        .1,
        "users.origin_manual"
    );
    let platform = w.access.platform().await.unwrap().unwrap();
    let elsewhere = w.access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    w.access.install_campus_roles(elsewhere).await.unwrap();
    let foreign = w
        .identity
        .install_administrator(elsewhere, "eva@example.org", "eva", "a-long-and-quiet-river")
        .await
        .unwrap();
    assert_eq!(
        error(w.users.add_member(&w.admin, group, foreign).await).1,
        "users.member_of_another_campus"
    );
    w.users.add_member(&w.admin, group, ana).await.unwrap();
    w.drop().await;
}

#[tokio::test]
async fn the_accounts_of_a_campus_are_listed_and_found_by_the_name_they_show() {
    let w = world().await;
    let (ana, leo, nameless) = (
        w.person("a1@example.org").await,
        w.person("leo@example.org").await,
        w.person("garcia@example.org").await,
    );
    for (account, given, family) in [(ana, "Ana María", "García Núñez"), (leo, "Leo", "Martín")] {
        let named = ProfileFields {
            family_name: Some(family.to_owned()),
            ..fields(given, "es")
        };
        w.users
            .update_profile(&w.admin, account, named, None)
            .await
            .unwrap();
    }
    let found = async |words: Option<&str>, status: Option<AccountStatus>, limit: u32| {
        let mut after = None;
        let mut names = Vec::new();
        loop {
            let page = PageRequest::new(Some(limit), after.as_deref()).unwrap();
            let filter = AccountFilter {
                words: words.map(str::to_owned),
                status,
                ..AccountFilter::default()
            };
            let answer = w.users.accounts(&w.admin, w.campus, filter, &page).await.unwrap();
            names.extend(answer.items.into_iter().map(|account| account.name));
            match answer.next {
                Some(next) => after = Some(next.encode()),
                None => return names,
            }
        }
    };
    let everyone = ["garcia@example.org", "Leo Martín", "Ana María García Núñez"];
    assert_eq!(found(None, None, 50).await, everyone);
    assert_eq!(found(None, None, 1).await, everyone, "a page at a time");
    assert_eq!(
        found(Some("garcia"), None, 1).await,
        ["garcia@example.org", "Ana María García Núñez"],
        "by the name shown and by the one to sign in with"
    );
    assert_eq!(
        found(Some("nunez ana"), None, 50).await,
        ["Ana María García Núñez"]
    );
    assert_eq!(found(Some("leo@"), None, 50).await, ["Leo Martín"]);
    for (words, status) in [
        ("nobody", None),
        ("%", None),
        ("ana", Some(AccountStatus::Suspended)),
    ] {
        assert_eq!(
            found(Some(words), status, 50).await,
            Vec::<String>::new(),
            "{words}"
        );
    }
    let only = AccountFilter {
        ids: Some(vec![leo, nameless]),
        words: Some("garcia".to_owned()),
        ..AccountFilter::default()
    };
    let page = PageRequest::new(None, None).unwrap();
    let among = w.users.accounts(&w.admin, w.campus, only, &page).await.unwrap();
    assert_eq!(
        among.items.iter().map(|a| a.account.id).collect::<Vec<_>>(),
        [nameless]
    );
    let refused = w
        .users
        .accounts(&Actor::Principal(ana), w.campus, AccountFilter::default(), &page)
        .await;
    assert_eq!(error(refused).0, ErrorKind::PermissionDenied);
    w.drop().await;
}
