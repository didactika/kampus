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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! One test per behaviour of identity, against PostgreSQL, on a campus with its default roles, an administrator and a manager.

#![allow(clippy::too_many_lines, reason = "each rule reads as one story")]

use std::collections::BTreeMap;
use std::sync::Arc;

use kampus_access::{Access, Actor, PrincipalId, RoleId, ScopeId, ScopeKind};
use kampus_common::{ErrorKind, FixedClock, Result, Timestamp};
use kampus_db::references::ExternalReference;
use kampus_db::{Database, Prefix, Upgrader};
use kampus_identity::permissions::{ACCOUNT_DELETE, ACCOUNT_READ, TOKEN_MANAGE_ANY, TOKEN_MANAGE_OWN};
use kampus_identity::service::account::SignUp;
use kampus_identity::service::api_token::{TokenRequest, TokenScope};
use kampus_identity::service::oidc::{OidcOutcome, ProviderConfig};
use kampus_identity::service::second_factor::Proof;
use kampus_identity::service::session::Client;
use kampus_identity::service::sign_in::{Credential, SignIn, SignInOutcome};
use kampus_identity::support::totp;
use kampus_identity::{
    AccountId, AccountKind, AccountStatus, CampusPolicy, FactorKind, FixedPolicies, Identity, LinkingPolicy,
    MemoryCourier, MfaLevel, Notice, PasswordCost, ProviderId, SecretKey, Session,
};
use openidconnect::reqwest;
use openidconnect::url::Url;
use sqlx::Row;

/// A password that passes the default policy.
const PASSWORD: &str = "a-long-and-quiet-river";

/// A campus with its roles and people.
struct World {
    /// The service.
    identity: Identity,
    /// Access, on the same database.
    access: Access,
    /// The clock of both services.
    clock: Arc<FixedClock>,
    /// The messages identity sent.
    courier: Arc<MemoryCourier>,
    /// The database.
    db: Database,
    /// The campus.
    campus: ScopeId,
    /// Another campus.
    other_campus: ScopeId,
    /// The default roles of the campus.
    roles: BTreeMap<&'static str, RoleId>,
    /// The campus administrator, a principal set up by hand.
    admin: Actor,
    /// The administrator of the other campus.
    other_admin: Actor,
    /// A manager with an account.
    manager: AccountId,
}

/// The policy of the tests: self sign-up open, otherwise the defaults.
fn policy() -> CampusPolicy {
    CampusPolicy {
        self_sign_up: true,
        ..CampusPolicy::default()
    }
}

/// The error kind and code of a result.
fn error<T: std::fmt::Debug>(result: Result<T>) -> (ErrorKind, String) {
    let error = result.expect_err("the operation fails");
    (error.kind(), error.code().to_owned())
}

/// Builds the world in an installation of its own prefix.
async fn world() -> World {
    world_with(policy()).await
}

/// Builds the world with a policy.
async fn world_with(policy: CampusPolicy) -> World {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = uuid::Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("i{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    Upgrader::new(
        &db,
        &[
            kampus_events::MODULE.schema(),
            kampus_access::MODULE.schema(),
            kampus_identity::MODULE.schema(),
        ],
        "0.1.0",
    )
    .apply(true)
    .await
    .unwrap();
    kampus_events::Events::new(db.clone())
        .sync_declarations(&[&kampus_access::MODULE, &kampus_identity::MODULE])
        .await
        .unwrap();
    let clock = Arc::new(FixedClock::new(
        Timestamp::parse_rfc3339("2026-11-18T10:00:00Z").unwrap(),
    ));
    let access = Access::new(db.clone(), clock.clone());
    access
        .sync_modules(&[&kampus_access::MODULE, &kampus_identity::MODULE])
        .await
        .unwrap();
    let platform = access.create_platform().await.unwrap();
    let campus = access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    let other_campus = access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    let roles = access.install_campus_roles(campus).await.unwrap();
    let other_roles = access.install_campus_roles(other_campus).await.unwrap();
    let administrator = |campus: ScopeId, role: RoleId| {
        let access = access.clone();
        async move {
            let admin = PrincipalId::generate();
            access.create_principal(admin, campus).await.unwrap();
            access
                .grant_for_module("setup", role, campus, admin, None)
                .await
                .unwrap();
            Actor::Principal(admin)
        }
    };
    let admin = administrator(campus, roles["campus_administrator"]).await;
    let other_admin = administrator(other_campus, other_roles["campus_administrator"]).await;
    let courier = Arc::new(MemoryCourier::default());
    let identity = Identity::new(
        db.clone(),
        access.clone(),
        clock.clone(),
        Arc::new(FixedPolicies(policy)),
        courier.clone(),
        SecretKey::generate().unwrap(),
    )
    .with_password_cost(PasswordCost {
        memory_kib: 64,
        iterations: 1,
        parallelism: 1,
    });
    let mut world = World {
        identity,
        access,
        clock,
        courier,
        db,
        campus,
        other_campus,
        roles,
        admin,
        other_admin,
        manager: AccountId::generate(),
    };
    world.manager = world.person("manager@example.org").await;
    world
        .access
        .grant(&world.admin, world.roles["manager"], campus, world.manager, None)
        .await
        .unwrap();
    world
}

impl World {
    /// Drops the installation.
    async fn drop(self) {
        for module in ["identity", "access", "events", "db"] {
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

    /// Invites a person to the campus and accepts the invitation with [`PASSWORD`].
    async fn person(&self, email: &str) -> AccountId {
        let id = self
            .identity
            .invite(&self.admin, self.campus, email, None)
            .await
            .unwrap();
        self.identity
            .accept_invitation(&self.token_sent_to(email), PASSWORD)
            .await
            .unwrap();
        id
    }

    /// The token of the last link sent to an email.
    fn token_sent_to(&self, email: &str) -> String {
        match self.courier.last_to(email).map(|m| m.notice) {
            Some(Notice::ConfirmEmail { token } | Notice::Invitation { token }) => token,
            other => panic!("no link was sent to {email}: {other:?}"),
        }
    }

    /// Signs in with a password, expecting a session.
    async fn session(&self, name: &str) -> (Session, String) {
        match self.sign_in(name, PASSWORD, None).await.unwrap() {
            SignInOutcome::SignedIn(new) => (new.session, new.token),
            SignInOutcome::SecondFactorRequired { .. } => panic!("no second factor was expected"),
        }
    }

    /// Signs in with a password from an address.
    async fn sign_in(&self, name: &str, password: &str, address: Option<&str>) -> Result<SignInOutcome> {
        self.identity
            .sign_in(
                self.campus,
                SignIn {
                    name: name.to_owned(),
                    credential: Credential::Password(password.to_owned()),
                    client: Client {
                        name: Some("tests".to_owned()),
                        address: address.map(str::to_owned),
                    },
                },
            )
            .await
    }

    /// Moves the clock forward.
    fn advance(&self, by: time::Duration) {
        let now = self.identity_now();
        self.clock.set(Timestamp::from_offset_date_time(now + by));
    }

    /// The instant of the clock.
    fn identity_now(&self) -> time::OffsetDateTime {
        use kampus_common::Clock;
        self.clock.now().as_offset_date_time()
    }

    /// The account as an administrator reads it.
    async fn account(&self, id: AccountId) -> kampus_identity::Account {
        self.identity.account(&self.admin, id).await.unwrap()
    }

    /// The quoted name of a table of identity.
    fn table(&self, name: &str) -> String {
        format!("{}.\"{name}\"", self.db.prefix().schema("identity"))
    }

    /// Counts the rows of a table of identity for an account.
    async fn count(&self, table: &str, account: AccountId) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select count(*) from {} where account_id = $1",
            self.table(table)
        )))
        .bind(account.as_uuid())
        .fetch_one(self.db.pool())
        .await
        .unwrap()
    }
}

#[tokio::test]
async fn usernames_and_emails_are_unique_in_a_campus() {
    let w = world().await;
    w.identity
        .invite(&w.admin, w.campus, "Ana@Example.org", Some("Ana"))
        .await
        .unwrap();
    assert_eq!(
        error(
            w.identity
                .invite(&w.admin, w.campus, "ana@example.ORG", None)
                .await
        ),
        (ErrorKind::Conflict, "identity.account_exists".to_owned())
    );
    assert_eq!(
        error(
            w.identity
                .invite(&w.admin, w.campus, "other@example.org", Some("ANA"))
                .await
        ),
        (ErrorKind::Conflict, "identity.account_exists".to_owned())
    );
    let id = w
        .identity
        .invite(&w.other_admin, w.other_campus, "ana@example.org", Some("ana"))
        .await
        .unwrap();
    let account = w.identity.account(&w.other_admin, id).await.unwrap();
    assert_eq!(account.email.as_deref(), Some("ana@example.org"));
    assert_eq!(account.username.as_deref(), Some("ana"));
    w.drop().await;
}

#[tokio::test]
async fn the_lifecycle_is_a_recorded_state_machine() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let account = w.account(ana).await;
    assert_eq!(account.status, AccountStatus::Active);
    assert!(account.email_verified_at.is_some());
    let ana_actor = Actor::Principal(ana);
    assert!(
        w.access
            .check(&ana_actor, TOKEN_MANAGE_OWN, w.campus)
            .await
            .unwrap()
            .allowed
    );

    assert_eq!(
        error(w.identity.suspend(&ana_actor, w.manager, "no reason", None).await).0,
        ErrorKind::PermissionDenied
    );
    let manager = Actor::Principal(w.manager);
    assert_eq!(
        error(
            w.identity
                .suspend(&manager, ana, "late", Some(account.version - 1))
                .await
        )
        .0,
        ErrorKind::PreconditionFailed
    );
    w.identity
        .suspend(&manager, ana, "unpaid fees", Some(account.version))
        .await
        .unwrap();
    let suspended = w.account(ana).await;
    assert_eq!(suspended.status, AccountStatus::Suspended);
    assert_eq!(suspended.status_reason.as_deref(), Some("unpaid fees"));
    assert!(
        !w.access
            .check(&ana_actor, TOKEN_MANAGE_OWN, w.campus)
            .await
            .unwrap()
            .allowed
    );
    assert_eq!(
        error(w.identity.suspend(&manager, ana, "again", None).await),
        (ErrorKind::Conflict, "identity.transition_not_allowed".to_owned())
    );
    assert_eq!(
        error(w.identity.suspend(&manager, w.manager, "myself", None).await),
        (ErrorKind::Conflict, "identity.own_account".to_owned())
    );
    w.identity.reactivate(&manager, ana, "paid", None).await.unwrap();
    assert!(
        w.access
            .check(&ana_actor, TOKEN_MANAGE_OWN, w.campus)
            .await
            .unwrap()
            .allowed
    );

    let history: Vec<(Option<String>, String, Option<String>)> = sqlx::query(sqlx::AssertSqlSafe(format!(
        "select from_status, to_status, reason from {} where account_id = $1 order by at, id",
        w.table("account_transition")
    )))
    .bind(ana.as_uuid())
    .fetch_all(w.db.pool())
    .await
    .unwrap()
    .iter()
    .map(|r| (r.get(0), r.get(1), r.get(2)))
    .collect();
    let steps: Vec<(Option<&str>, &str)> = history
        .iter()
        .map(|(from, to, _)| (from.as_deref(), to.as_str()))
        .collect();
    assert_eq!(
        steps,
        vec![
            (None, "invited"),
            (Some("invited"), "active"),
            (Some("active"), "suspended"),
            (Some("suspended"), "active"),
        ]
    );
    assert_eq!(history[2].2.as_deref(), Some("unpaid fees"));
    w.drop().await;
}

#[tokio::test]
async fn every_sign_in_runs_the_same_pipeline() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, _) = w.session("ANA@example.org ").await;
    assert_eq!(session.account, ana);
    assert!(w.account(ana).await.last_sign_in_at.is_some());
    let failed = (ErrorKind::Unauthenticated, "identity.sign_in_failed".to_owned());
    assert_eq!(
        error(w.sign_in("ana@example.org", "a wrong password", None).await),
        failed
    );

    w.identity
        .suspend(&Actor::Principal(w.manager), ana, "paused", None)
        .await
        .unwrap();
    assert_eq!(error(w.sign_in("ana@example.org", PASSWORD, None).await), failed);

    let service = w
        .identity
        .create_service_account(&w.admin, w.campus, "grades-sync")
        .await
        .unwrap();
    assert_eq!(w.account(service).await.kind, AccountKind::Service);
    assert_eq!(error(w.sign_in("grades-sync", PASSWORD, None).await), failed);

    let strict = world_with(CampusPolicy {
        second_factor_required: true,
        ..policy()
    })
    .await;
    strict.person("bea@example.org").await;
    match strict.sign_in("bea@example.org", PASSWORD, None).await.unwrap() {
        SignInOutcome::SecondFactorRequired { challenge, .. } => assert_eq!(challenge.len(), 43),
        SignInOutcome::SignedIn(_) => panic!("the campus requires a second factor"),
    }
    strict.drop().await;
    w.drop().await;
}

#[tokio::test]
async fn passwords_follow_the_policy_and_are_hashed() {
    let w = world().await;
    w.identity
        .invite(&w.admin, w.campus, "carla.ruiz@example.org", Some("carla"))
        .await
        .unwrap();
    let token = w.token_sent_to("carla.ruiz@example.org");
    let rejected = w.identity.accept_invitation(&token, "short").await.unwrap_err();
    assert_eq!(rejected.code(), "identity.password_rejected");
    assert!(rejected.fields().iter().any(|f| f.rule == "min_length"));
    let rejected = w
        .identity
        .accept_invitation(&token, "my-name-is-carla.ruiz-indeed")
        .await
        .unwrap_err();
    assert!(rejected.fields().iter().any(|f| f.rule == "contains_name"));
    for blank in [
        "a long and quiet river",
        "a-long-and-quiet	river",
        " a-long-and-quiet-river",
    ] {
        let rejected = w.identity.accept_invitation(&token, blank).await.unwrap_err();
        assert_eq!(rejected.code(), "identity.password_rejected");
        assert!(
            rejected.fields().iter().any(|f| f.rule == "whitespace"),
            "a password never holds blank characters"
        );
    }
    let carla = w.identity.accept_invitation(&token, PASSWORD).await.unwrap();

    let (hash, params): (String, String) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select hash, algorithm_params from {} where account_id = $1",
        w.table("password")
    )))
    .bind(carla.as_uuid())
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert!(hash.starts_with("$argon2id$v=19$m=64,t=1,p=1$"));
    assert!(!hash.contains(PASSWORD));
    assert_eq!(params, "m=64,t=1,p=1");
    assert!(
        w.courier
            .sent()
            .iter()
            .all(|m| !format!("{:?}", m.notice).contains(PASSWORD)),
        "a password is never sent"
    );
    w.drop().await;
}

#[tokio::test]
async fn one_time_tokens_are_hashed_expire_and_work_once() {
    let w = world().await;
    w.identity
        .sign_up(
            w.campus,
            SignUp {
                email: "dani@example.org".to_owned(),
                accepted_terms: true,
            },
        )
        .await
        .unwrap();
    let first = w.token_sent_to("dani@example.org");
    let stored: Vec<Vec<u8>> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select hash from {}",
        w.table("one_time_token")
    )))
    .fetch_all(w.db.pool())
    .await
    .unwrap();
    assert!(
        stored
            .iter()
            .all(|h| h.len() == 32 && h.as_slice() != first.as_bytes())
    );

    w.advance(time::Duration::hours(25));
    let invalid = (ErrorKind::Validation, "identity.token_invalid".to_owned());
    assert_eq!(error(w.identity.confirm(&first, PASSWORD).await), invalid);

    w.identity
        .sign_up(
            w.campus,
            SignUp {
                email: "dani@example.org".to_owned(),
                accepted_terms: true,
            },
        )
        .await
        .unwrap();
    let second = w.token_sent_to("dani@example.org");
    assert_ne!(first, second);
    let dani = w.identity.confirm(&second, PASSWORD).await.unwrap();
    assert_eq!(w.account(dani).await.status, AccountStatus::Active);
    assert_eq!(error(w.identity.confirm(&second, PASSWORD).await), invalid);
    w.drop().await;
}

#[tokio::test]
async fn answers_never_reveal_accounts_and_sign_in_is_throttled() {
    let w = world().await;
    let request = || SignUp {
        email: "eva@example.org".to_owned(),
        accepted_terms: true,
    };
    w.identity.sign_up(w.campus, request()).await.unwrap();
    let eva = w
        .identity
        .confirm(&w.token_sent_to("eva@example.org"), PASSWORD)
        .await
        .unwrap();
    w.identity.sign_up(w.campus, request()).await.unwrap();
    assert_eq!(
        w.courier.last_to("eva@example.org").map(|m| m.notice),
        Some(Notice::AlreadyRegistered)
    );
    assert_eq!(
        error(w.sign_in("nobody@example.org", PASSWORD, None).await),
        error(w.sign_in("eva@example.org", "a wrong password", None).await)
    );

    let throttle = CampusPolicy::default().throttle;
    for name in ["eva@example.org", "nobody@example.org"] {
        for _ in 1..throttle.slow_after {
            assert_eq!(
                error(w.sign_in(name, "a wrong password", None).await).0,
                ErrorKind::Unauthenticated
            );
        }
        let throttled = w.sign_in(name, PASSWORD, None).await.unwrap_err();
        assert_eq!(throttled.kind(), ErrorKind::RateLimited, "{name}");
        assert!(throttled.params().iter().any(|(k, _)| k == "retry_after"));
    }
    let mut failures = throttle.slow_after;
    while failures < throttle.lock_after {
        match w.sign_in("eva@example.org", "a wrong password", None).await {
            Err(e) if e.kind() == ErrorKind::RateLimited => {
                let (_, seconds) = e.params().iter().find(|(k, _)| k == "retry_after").unwrap();
                w.advance(time::Duration::seconds(seconds.parse().unwrap()));
            }
            Err(_) => failures += 1,
            Ok(_) => panic!("a wrong password never signs in"),
        }
    }
    w.advance(time::Duration::minutes(5));
    assert_eq!(
        error(w.sign_in("eva@example.org", PASSWORD, None).await).0,
        ErrorKind::RateLimited,
        "locked for a while after too many failures"
    );
    w.advance(throttle.lock_for);
    let (session, _) = w.session("eva@example.org").await;
    assert_eq!(session.account, eva);
    assert_eq!(
        error(w.sign_in("eva@example.org", "a wrong password", None).await).0,
        ErrorKind::Unauthenticated,
        "a success starts the count again"
    );

    let address = Some("203.0.113.7");
    for i in 0..throttle.address_lock_after {
        drop(
            w.sign_in(&format!("guess{i}@example.org"), "a wrong password", address)
                .await,
        );
    }
    assert_eq!(
        error(w.sign_in("eva@example.org", PASSWORD, address).await).0,
        ErrorKind::RateLimited,
        "an address with too many failures is locked for every name"
    );
    w.drop().await;
}

#[tokio::test]
async fn sessions_are_checked_on_every_request_and_revoked_centrally() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, token) = w.session("ana@example.org").await;
    assert_eq!(w.identity.authenticate(&token).await.unwrap().id, session.id);
    let (_, other_token) = w.session("ana@example.org").await;
    assert_eq!(w.identity.sessions(&session).await.unwrap().len(), 2);
    let api = w
        .identity
        .create_own_token(
            &session,
            TokenRequest {
                name: "calendar".to_owned(),
                scopes: vec![TokenScope {
                    permission: TOKEN_MANAGE_OWN.to_owned(),
                    scope: w.campus,
                }],
                expires_at: None,
            },
        )
        .await
        .unwrap();

    w.identity
        .suspend(&Actor::Principal(w.manager), ana, "investigation", None)
        .await
        .unwrap();
    let invalid = (ErrorKind::Unauthenticated, "identity.session_invalid".to_owned());
    assert_eq!(error(w.identity.authenticate(&token).await), invalid);
    assert_eq!(error(w.identity.authenticate(&other_token).await), invalid);
    assert_eq!(w.count("session", ana).await, 0);
    assert_eq!(
        error(w.identity.authenticate_token(&api.token).await).0,
        ErrorKind::Unauthenticated
    );

    w.identity
        .reactivate(&Actor::Principal(w.manager), ana, "cleared", None)
        .await
        .unwrap();
    let (session, token) = w.session("ana@example.org").await;
    w.identity
        .change_password(&session, PASSWORD, "an-even-longer-and-quieter-river")
        .await
        .unwrap();
    assert_eq!(error(w.identity.authenticate(&token).await), invalid);
    assert_eq!(
        w.courier.last_to("ana@example.org").map(|m| m.notice),
        Some(Notice::PasswordChanged)
    );

    let (_, token) = match w
        .sign_in("ana@example.org", "an-even-longer-and-quieter-river", None)
        .await
        .unwrap()
    {
        SignInOutcome::SignedIn(new) => (new.session, new.token),
        SignInOutcome::SecondFactorRequired { .. } => unreachable!(),
    };
    w.advance(time::Duration::hours(9));
    assert_eq!(
        error(w.identity.authenticate(&token).await),
        invalid,
        "idle too long"
    );
    w.identity.sign_out("not a token").await.unwrap();
    w.drop().await;
}

#[tokio::test]
async fn when_an_account_was_last_in_is_written_every_few_minutes_at_most() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    assert_eq!(w.account(ana).await.last_seen_at, None);
    let (_, token) = w.session("ana@example.org").await;
    let entered = w.account(ana).await.last_seen_at.expect("signing in is being in");

    w.advance(time::Duration::minutes(3));
    w.identity.authenticate(&token).await.unwrap();
    assert_eq!(
        w.account(ana).await.last_seen_at,
        Some(entered),
        "too soon to write it again"
    );
    w.advance(time::Duration::minutes(3));
    w.identity.authenticate(&token).await.unwrap();
    let later = w.account(ana).await.last_seen_at.unwrap();
    assert_eq!(
        later.as_offset_date_time() - entered.as_offset_date_time(),
        time::Duration::minutes(6)
    );
    w.drop().await;
}

#[tokio::test]
async fn sensitive_operations_need_a_recent_strong_authentication() {
    let w = world().await;
    w.person("ana@example.org").await;
    let (session, token) = w.session("ana@example.org").await;
    w.advance(time::Duration::minutes(16));
    let session = w.identity.authenticate(&token).await.unwrap_or(session);
    assert_eq!(
        error(
            w.identity
                .change_password(&session, PASSWORD, "a-brand-new-long-river")
                .await
        ),
        (
            ErrorKind::PermissionDenied,
            "identity.step_up_required".to_owned()
        )
    );
    assert_eq!(
        error(w.identity.step_up(&session, "a wrong password").await).0,
        ErrorKind::Unauthenticated
    );
    let session = w.identity.step_up(&session, PASSWORD).await.unwrap();
    w.identity
        .change_password(&session, PASSWORD, "a-brand-new-long-river")
        .await
        .unwrap();
    w.drop().await;
}

#[tokio::test]
async fn api_tokens_are_scoped_expiring_and_hashed() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    let request = |permission: &str, expires_at: Option<Timestamp>| TokenRequest {
        name: "calendar".to_owned(),
        scopes: vec![TokenScope {
            permission: permission.to_owned(),
            scope: w.campus,
        }],
        expires_at,
    };
    let not_held = w
        .identity
        .create_own_token(&session, request(ACCOUNT_READ, None))
        .await
        .unwrap_err();
    assert!(not_held.fields().iter().any(|f| f.rule == "not_held"));
    let too_long = Timestamp::from_offset_date_time(w.identity_now() + time::Duration::days(400));
    let out_of_range = w
        .identity
        .create_own_token(&session, request(TOKEN_MANAGE_OWN, Some(too_long)))
        .await
        .unwrap_err();
    assert!(out_of_range.fields().iter().any(|f| f.field == "expires_at"));

    let token = w
        .identity
        .create_own_token(&session, request(TOKEN_MANAGE_OWN, None))
        .await
        .unwrap();
    assert!(token.token.starts_with(&format!("kmp_{}_", token.prefix)));
    assert_eq!(
        token.expires_at.as_offset_date_time() - w.identity_now(),
        time::Duration::days(90)
    );
    let stored: Vec<u8> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select hash from {} where id = $1",
        w.table("api_token")
    )))
    .bind(token.id.as_uuid())
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_ne!(stored.as_slice(), token.token.as_bytes());

    let auth = w.identity.authenticate_token(&token.token).await.unwrap();
    assert_eq!(auth.account, ana);
    assert!(
        w.identity
            .token_may(&auth, TOKEN_MANAGE_OWN, w.campus)
            .await
            .unwrap()
    );
    assert!(!w.identity.token_may(&auth, ACCOUNT_READ, w.campus).await.unwrap());
    let listed = w.identity.tokens(&session).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].prefix, token.prefix);

    let forged = format!("kmp_{}_{}", token.prefix, "x".repeat(43));
    assert_eq!(
        error(w.identity.authenticate_token(&forged).await).0,
        ErrorKind::Unauthenticated
    );
    w.identity.revoke_own_token(&session, token.id).await.unwrap();
    assert_eq!(
        error(w.identity.authenticate_token(&token.token).await).0,
        ErrorKind::Unauthenticated
    );

    let short = w
        .identity
        .create_own_token(
            &session,
            request(
                TOKEN_MANAGE_OWN,
                Some(Timestamp::from_offset_date_time(
                    w.identity_now() + time::Duration::days(1),
                )),
            ),
        )
        .await
        .unwrap();
    w.advance(time::Duration::days(2));
    assert_eq!(
        error(w.identity.authenticate_token(&short.token).await).0,
        ErrorKind::Unauthenticated
    );
    w.drop().await;
}

#[tokio::test]
async fn deletion_erases_personal_data_and_leaves_a_tombstone() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    w.identity
        .change_email(&session, "ana.new@example.org")
        .await
        .unwrap();
    let reference = ExternalReference::new("sis", "100001").unwrap();
    w.identity
        .set_account_reference(&w.admin, ana, &reference)
        .await
        .unwrap();
    w.identity
        .schedule_deletion(&w.admin, ana, "asked by the person", None)
        .await
        .unwrap();
    w.advance(time::Duration::days(15));
    assert_eq!(w.identity.due_deletions(10).await.unwrap(), [ana]);
    w.identity.erase_account(ana).await.unwrap();
    assert_eq!(w.identity.due_deletions(10).await.unwrap(), []);
    let tombstone = w.account(ana).await;
    assert_eq!(tombstone.status, AccountStatus::Deleted);
    assert_eq!(
        (&tombstone.username, &tombstone.email, &tombstone.pending_email),
        (&None, &None, &None)
    );
    assert!(
        tombstone
            .pseudonym
            .as_ref()
            .is_some_and(|p| p.starts_with("deleted-"))
    );
    assert_eq!(
        w.identity.account_references(&w.admin, ana).await.unwrap(),
        [],
        "the identifier of another system names the person too"
    );
    w.identity.erase_account(ana).await.unwrap();
    assert_eq!(
        w.account(ana).await.pseudonym,
        tombstone.pseudonym,
        "erasing it again changes nothing"
    );
    assert_eq!(
        w.identity.usernames(&[ana]).await.unwrap()[&ana],
        tombstone.pseudonym.unwrap(),
        "what they made keeps a name"
    );
    for table in ["password", "session", "sign_in_attempt", "one_time_token"] {
        assert_eq!(w.count(table, ana).await, 0, "{table}");
    }
    assert_eq!(
        error(w.sign_in("ana@example.org", PASSWORD, None).await).0,
        ErrorKind::Unauthenticated
    );
    let again = w.person("ana@example.org").await;
    assert_ne!(
        again, ana,
        "the email is free for a new account; the tombstone keeps its id"
    );
    w.drop().await;
}

#[tokio::test]
async fn deletion_waits_for_the_grace_period_and_can_be_cancelled() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    w.identity
        .schedule_deletion(&w.admin, ana, "asked by the person", None)
        .await
        .unwrap();
    let scheduled = w.account(ana).await;
    assert_eq!(scheduled.status, AccountStatus::Suspended);
    assert!(scheduled.deletion_due_at.is_some());
    assert_eq!(
        error(w.sign_in("ana@example.org", PASSWORD, None).await).0,
        ErrorKind::Unauthenticated
    );
    w.advance(time::Duration::days(13));
    assert_eq!(w.identity.due_deletions(10).await.unwrap(), []);
    w.identity.cancel_deletion(&w.admin, ana, None).await.unwrap();
    w.advance(time::Duration::days(2));
    assert_eq!(w.identity.due_deletions(10).await.unwrap(), []);
    assert_eq!(w.account(ana).await.status, AccountStatus::Suspended);
    w.identity
        .reactivate(&w.admin, ana, "changed their mind", None)
        .await
        .unwrap();
    w.session("ana@example.org").await;
    w.drop().await;
}

#[tokio::test]
async fn service_accounts_authenticate_only_with_api_tokens() {
    let w = world().await;
    let service = w
        .identity
        .create_service_account(&w.admin, w.campus, "Grades-Sync")
        .await
        .unwrap();
    assert_eq!(w.count("password", service).await, 0);
    assert_eq!(
        error(w.sign_in("grades-sync", PASSWORD, None).await).0,
        ErrorKind::Unauthenticated
    );
    w.access
        .grant(&w.admin, w.roles["manager"], w.campus, service, None)
        .await
        .unwrap();
    let request = TokenRequest {
        name: "grades".to_owned(),
        scopes: vec![TokenScope {
            permission: ACCOUNT_READ.to_owned(),
            scope: w.campus,
        }],
        expires_at: None,
    };
    let manager = Actor::Principal(w.manager);
    assert_eq!(
        error(
            w.identity
                .create_token_for(&manager, service, request.clone())
                .await
        )
        .0,
        ErrorKind::PermissionDenied
    );
    let token = w
        .identity
        .create_token_for(&w.admin, service, request)
        .await
        .unwrap();
    let auth = w.identity.authenticate_token(&token.token).await.unwrap();
    assert_eq!(auth.account, service);
    assert!(w.identity.token_may(&auth, ACCOUNT_READ, w.campus).await.unwrap());
    w.identity.revoke_token(&w.admin, token.id).await.unwrap();
    assert_eq!(
        error(w.identity.authenticate_token(&token.token).await).0,
        ErrorKind::Unauthenticated
    );
    w.drop().await;
}

/// The current code of an authenticator app with this base32 secret.
fn current_code(w: &World, secret: &str) -> String {
    let bytes = totp::base32_decode(secret).unwrap();
    totp::code(
        &bytes,
        totp::step_of(w.identity_now().unix_timestamp()),
        totp::DIGITS,
    )
}

/// Signs in with [`PASSWORD`], expecting a second factor to be asked.
async fn challenge(w: &World, name: &str) -> (String, Vec<FactorKind>) {
    match w.sign_in(name, PASSWORD, None).await.unwrap() {
        SignInOutcome::SecondFactorRequired { challenge, methods } => (challenge, methods),
        SignInOutcome::SignedIn(_) => panic!("a second factor was expected"),
    }
}

#[tokio::test]
async fn second_factors_are_required_once_set_up() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    let client = Client::default();

    let setup = w.identity.new_totp_secret(&session).await.unwrap();
    assert!(
        setup
            .uri
            .starts_with("otpauth://totp/Kampus:ana%40example.org?secret=")
    );
    assert_eq!(
        error(
            w.identity
                .confirm_totp(&session, "phone", &setup.secret, "000000")
                .await
        )
        .1,
        "identity.totp_code_wrong"
    );
    let added = w
        .identity
        .confirm_totp(&session, "phone", &setup.secret, &current_code(&w, &setup.secret))
        .await
        .unwrap();
    let codes = added
        .recovery_codes
        .expect("the first factor comes with recovery codes");
    assert_eq!(codes.len(), 10);
    assert_eq!(
        w.courier.last_to("ana@example.org").map(|m| m.notice),
        Some(Notice::SecondFactorAdded)
    );
    let sealed: Vec<u8> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select secret_encrypted from {} where account_id = $1",
        w.table("second_factor")
    )))
    .bind(ana.as_uuid())
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_ne!(
        sealed,
        totp::base32_decode(&setup.secret).unwrap(),
        "secrets are sealed"
    );

    let (first, methods) = challenge(&w, "ana@example.org").await;
    assert_eq!(methods, vec![FactorKind::Totp]);
    let used = current_code(&w, &setup.secret);
    assert_eq!(
        error(
            w.identity
                .complete_sign_in(&first, Proof::Totp(used.clone()), &client)
                .await
        ),
        (
            ErrorKind::Unauthenticated,
            "identity.second_factor_failed".to_owned()
        ),
        "the code that confirmed the app cannot be used again"
    );
    assert_eq!(
        error(
            w.identity
                .complete_sign_in(&first, Proof::Totp(used), &client)
                .await
        )
        .1,
        "identity.token_invalid",
        "a challenge works once"
    );
    w.advance(time::Duration::seconds(30));
    let (second, _) = challenge(&w, "ana@example.org").await;
    let completed = w
        .identity
        .complete_sign_in(&second, Proof::Totp(current_code(&w, &setup.secret)), &client)
        .await
        .unwrap();
    assert_eq!(completed.session.session.mfa_level, MfaLevel::SecondFactor);

    let (third, _) = challenge(&w, "ana@example.org").await;
    w.identity
        .complete_sign_in(&third, Proof::RecoveryCode(codes[0].to_uppercase()), &client)
        .await
        .unwrap();
    let (fourth, _) = challenge(&w, "ana@example.org").await;
    assert_eq!(
        error(
            w.identity
                .complete_sign_in(&fourth, Proof::RecoveryCode(codes[0].clone()), &client)
                .await
        )
        .1,
        "identity.second_factor_failed",
        "a recovery code works once"
    );

    let session = completed.session.session;
    let email = w.identity.add_email_factor(&session, "mail").await.unwrap();
    assert!(email.recovery_codes.is_none(), "the recovery codes stay");
    let (fifth, methods) = challenge(&w, "ana@example.org").await;
    assert_eq!(methods, vec![FactorKind::Email, FactorKind::Totp]);
    w.identity.send_email_code(&fifth).await.unwrap();
    let Some(Notice::EmailCode { code }) = w.courier.last_to("ana@example.org").map(|m| m.notice) else {
        panic!("an email code was sent");
    };
    w.identity
        .complete_sign_in(&fifth, Proof::EmailCode(code), &client)
        .await
        .unwrap();

    let factors = w.identity.second_factors(&session).await.unwrap();
    assert_eq!(factors.len(), 2);
    for factor in factors {
        w.identity
            .remove_second_factor(&session, factor.id)
            .await
            .unwrap();
    }
    assert_eq!(w.count("recovery_code", ana).await, 0);
    w.session("ana@example.org").await;
    w.drop().await;
}

#[tokio::test]
async fn a_role_can_require_a_second_factor() {
    let w = world().await;
    let bea = w.person("bea@example.org").await;
    w.access
        .set_role_second_factor(&w.admin, w.roles["manager"], true)
        .await
        .unwrap();
    assert_eq!(
        error(
            w.access
                .set_role_second_factor(&Actor::Principal(bea), w.roles["manager"], false)
                .await
        )
        .0,
        ErrorKind::PermissionDenied
    );
    w.session("bea@example.org").await;
    w.access
        .grant(&w.admin, w.roles["manager"], w.campus, bea, None)
        .await
        .unwrap();
    let (challenge_token, methods) = challenge(&w, "bea@example.org").await;
    assert!(methods.is_empty(), "the account must set up an app first");
    let secret = totp::base32_encode(&[9_u8; 20]);
    let completed = w
        .identity
        .complete_sign_in(
            &challenge_token,
            Proof::EnrolTotp {
                label: "phone".to_owned(),
                secret: secret.clone(),
                code: current_code(&w, &secret),
            },
            &Client::default(),
        )
        .await
        .unwrap();
    assert_eq!(completed.recovery_codes.map(|c| c.len()), Some(10));
    let session = completed.session.session;
    let factor = w.identity.second_factors(&session).await.unwrap()[0].id;
    assert_eq!(
        error(w.identity.remove_second_factor(&session, factor).await),
        (ErrorKind::Conflict, "identity.second_factor_required".to_owned())
    );
    w.drop().await;
}

#[tokio::test]
async fn recovery_checks_the_second_factor_first_and_never_signs_in() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, old_token) = w.session("ana@example.org").await;
    let setup = w.identity.new_totp_secret(&session).await.unwrap();
    w.identity
        .confirm_totp(&session, "phone", &setup.secret, &current_code(&w, &setup.secret))
        .await
        .unwrap();
    let recovery_link = |w: &World| match w.courier.last_to("ana@example.org").map(|m| m.notice) {
        Some(Notice::Recovery { token }) => token,
        other => panic!("a recovery link was expected: {other:?}"),
    };

    let before = w.courier.sent().len();
    w.identity
        .start_recovery(w.campus, "nobody@example.org")
        .await
        .unwrap();
    w.identity.start_recovery(w.campus, "not an email").await.unwrap();
    assert_eq!(
        w.courier.sent().len(),
        before,
        "unknown emails get the same answer and no message"
    );

    w.identity
        .start_recovery(w.campus, "ANA@example.org")
        .await
        .unwrap();
    let first = recovery_link(&w);
    assert_eq!(
        w.identity.recovery_needs(&first).await.unwrap().methods,
        vec![FactorKind::Totp]
    );
    let new_password = "a-recovered-and-quiet-river";
    assert_eq!(
        error(w.identity.complete_recovery(&first, None, new_password).await).1,
        "identity.second_factor_failed"
    );
    assert_eq!(
        error(w.identity.complete_recovery(&first, None, new_password).await).1,
        "identity.token_invalid",
        "a failed recovery uses up its link"
    );
    w.identity.authenticate(&old_token).await.unwrap();

    w.advance(time::Duration::seconds(30));
    w.identity
        .start_recovery(w.campus, "ana@example.org")
        .await
        .unwrap();
    let second = recovery_link(&w);
    w.identity
        .complete_recovery(
            &second,
            Some(Proof::Totp(current_code(&w, &setup.secret))),
            new_password,
        )
        .await
        .unwrap();
    assert_eq!(
        w.courier.last_to("ana@example.org").map(|m| m.notice),
        Some(Notice::RecoveryUsed)
    );
    assert_eq!(
        error(w.identity.authenticate(&old_token).await).0,
        ErrorKind::Unauthenticated
    );
    assert_eq!(w.count("session", ana).await, 0, "recovery does not sign in");
    assert!(matches!(
        w.sign_in("ana@example.org", new_password, None).await.unwrap(),
        SignInOutcome::SecondFactorRequired { .. }
    ));

    w.identity
        .start_recovery(w.campus, "ana@example.org")
        .await
        .unwrap();
    let links = w
        .courier
        .sent()
        .iter()
        .filter(|m| matches!(m.notice, Notice::Recovery { .. }))
        .count();
    assert_eq!(links, 3, "at most three links an hour");
    w.drop().await;
}

/// Where the browser comes back from the provider.
const REDIRECT: &str = "http://localhost/callback";

/// Configures a test provider for the campus: its issuer gives the claims the test needs.
/// Keeps the tests that sign in through the mock provider one at a time: it keeps the nonce of the last
/// authorisation of an issuer, so two flows of the same issuer at once mix their nonces.
static PROVIDER: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn provider(w: &World, issuer: &str, linking_policy: LinkingPolicy) -> ProviderId {
    let base = std::env::var("KAMPUS_TEST_OIDC_URL").expect("KAMPUS_TEST_OIDC_URL is set");
    let issuer = format!("{base}/{issuer}");
    w.identity
        .add_provider(
            &w.admin,
            w.campus,
            ProviderConfig {
                name: None,
                issuer,
                client: "kampus".to_owned(),
                client_secret: "provider secret".to_owned(),
                linking_policy,
            },
        )
        .await
        .unwrap()
}

/// Signs in at the provider as its browser would, and returns the flow, the code and the state.
async fn at_provider(w: &World, provider: ProviderId) -> (String, String, String) {
    let start = w.identity.oidc_start(provider, REDIRECT, false).await.unwrap();
    let url = Url::parse(&start.authorize_url).unwrap();
    let query: BTreeMap<String, String> = url.query_pairs().into_owned().collect();
    assert_eq!(query["code_challenge_method"], "S256");
    assert!(query.contains_key("nonce"));
    let browser = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let response = browser.get(url).send().await.unwrap();
    let location = Url::parse(response.headers()["location"].to_str().unwrap()).unwrap();
    assert!(location.as_str().starts_with(REDIRECT));
    let back: BTreeMap<String, String> = location.query_pairs().into_owned().collect();
    (start.flow, back["code"].clone(), back["state"].clone())
}

/// Signs in through the provider.
async fn through_provider(w: &World, provider: ProviderId) -> Result<OidcOutcome> {
    let (flow, code, state) = at_provider(w, provider).await;
    w.identity
        .oidc_callback(&flow, &code, &state, &Client::default())
        .await
}

#[tokio::test]
async fn a_verified_email_links_by_policy_and_then_by_subject() {
    let _provider = PROVIDER.lock().await;
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let google = provider(&w, "verified", LinkingPolicy::VerifiedEmail).await;
    assert_eq!(w.identity.providers(w.campus).await.unwrap().len(), 1);
    assert_eq!(
        error(provider_again(&w).await).0,
        ErrorKind::Conflict,
        "one provider per issuer in a campus"
    );

    let (flow, code, state) = at_provider(&w, google).await;
    assert_eq!(
        error(
            w.identity
                .oidc_callback(&flow, &code, "another state", &Client::default())
                .await
        )
        .1,
        "identity.oidc_flow_invalid"
    );
    let mut tampered = flow.clone();
    tampered.replace_range(10..11, if &flow[10..11] == "A" { "B" } else { "A" });
    assert_eq!(
        error(
            w.identity
                .oidc_callback(&tampered, &code, &state, &Client::default())
                .await
        )
        .1,
        "identity.oidc_flow_invalid"
    );
    let outcome = w
        .identity
        .oidc_callback(&flow, &code, &state, &Client::default())
        .await
        .unwrap();
    let OidcOutcome::SignedIn(SignInOutcome::SignedIn(new)) = outcome else {
        panic!("signed in through the provider: {outcome:?}");
    };
    assert_eq!(new.session.account, ana);
    assert_eq!(w.count("external_identity", ana).await, 1);

    let OidcOutcome::SignedIn(SignInOutcome::SignedIn(again)) = through_provider(&w, google).await.unwrap()
    else {
        panic!("the link by subject signs in again");
    };
    assert_eq!(again.session.account, ana);

    let setup = w.identity.new_totp_secret(&new.session).await.unwrap();
    w.identity
        .confirm_totp(
            &new.session,
            "phone",
            &setup.secret,
            &current_code(&w, &setup.secret),
        )
        .await
        .unwrap();
    assert!(
        matches!(
            through_provider(&w, google).await.unwrap(),
            OidcOutcome::SignedIn(SignInOutcome::SecondFactorRequired { .. })
        ),
        "the provider goes through the same pipeline, second factor included"
    );

    w.identity
        .suspend(&Actor::Principal(w.manager), ana, "paused", None)
        .await
        .unwrap();
    assert_eq!(
        error(through_provider(&w, google).await),
        (
            ErrorKind::Unauthenticated,
            "identity.external_identity_not_linked".to_owned()
        )
    );
    w.drop().await;
}

/// Adds the same issuer a second time.
async fn provider_again(w: &World) -> Result<ProviderId> {
    w.identity
        .add_provider(
            &w.admin,
            w.campus,
            ProviderConfig {
                name: None,
                issuer: format!("{}/verified", std::env::var("KAMPUS_TEST_OIDC_URL").unwrap()),
                client: "kampus".to_owned(),
                client_secret: "provider secret".to_owned(),
                linking_policy: LinkingPolicy::SubjectOnly,
            },
        )
        .await
}

#[tokio::test]
async fn an_unverified_or_unknown_email_never_links() {
    let _provider = PROVIDER.lock().await;
    let not_linked = (
        ErrorKind::Unauthenticated,
        "identity.external_identity_not_linked".to_owned(),
    );
    for (issuer, policy) in [
        ("unverified", LinkingPolicy::VerifiedEmail),
        ("stranger", LinkingPolicy::VerifiedEmail),
        ("verified", LinkingPolicy::SubjectOnly),
    ] {
        let w = world().await;
        let ana = w.person("ana@example.org").await;
        let provider = provider(&w, issuer, policy).await;
        assert_eq!(
            error(through_provider(&w, provider).await),
            not_linked,
            "{issuer}"
        );
        assert_eq!(w.count("external_identity", ana).await, 0);
        w.drop().await;
    }
    let w = world().await;
    let manager = Actor::Principal(w.manager);
    assert_eq!(
        error(
            w.identity
                .add_provider(
                    &manager,
                    w.campus,
                    ProviderConfig {
                        name: None,
                        issuer: "https://accounts.example.org".to_owned(),
                        client: "kampus".to_owned(),
                        client_secret: "secret".to_owned(),
                        linking_policy: LinkingPolicy::Confirm,
                    },
                )
                .await
        )
        .0,
        ErrorKind::PermissionDenied
    );
    w.drop().await;
}

#[tokio::test]
async fn the_owner_can_confirm_a_link() {
    let _provider = PROVIDER.lock().await;
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let provider = provider(&w, "verified", LinkingPolicy::Confirm).await;
    let OidcOutcome::ConfirmLink { link, .. } = through_provider(&w, provider).await.unwrap() else {
        panic!("the campus asks the owner to confirm");
    };
    assert_eq!(
        w.count("external_identity", ana).await,
        0,
        "nothing is linked before the owner confirms"
    );
    let (session, _) = w.session("ana@example.org").await;
    w.identity.confirm_link(&session, &link).await.unwrap();
    assert_eq!(
        w.courier.last_to("ana@example.org").map(|m| m.notice),
        Some(Notice::IdentityLinked)
    );
    let OidcOutcome::SignedIn(SignInOutcome::SignedIn(new)) = through_provider(&w, provider).await.unwrap()
    else {
        panic!("the confirmed link signs in");
    };
    assert_eq!(new.session.account, ana);

    let bea = w.person("bea@example.org").await;
    let (bea_session, _) = w.session("bea@example.org").await;
    assert_eq!(bea_session.account, bea);
    assert_eq!(
        error(w.identity.confirm_link(&bea_session, &link).await),
        (
            ErrorKind::Conflict,
            "identity.external_identity_linked".to_owned()
        ),
        "an identity links to one account"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_new_email_is_used_only_once_its_link_is_opened() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    w.person("bea@example.org").await;
    assert_eq!(
        error(w.identity.change_email(&session, "bea@example.org").await),
        (ErrorKind::Conflict, "identity.email_taken".to_owned())
    );
    w.identity
        .change_email(&session, "Ana.New@Example.org")
        .await
        .unwrap();
    assert_eq!(
        w.courier.last_to("ana@example.org").map(|m| m.notice),
        Some(Notice::EmailChangeRequested),
        "the current address is told"
    );
    let Some(Notice::ConfirmNewEmail { token }) = w.courier.last_to("ana.new@example.org").map(|m| m.notice)
    else {
        panic!("the new address receives its link");
    };
    assert_eq!(
        w.account(ana).await.email.as_deref(),
        Some("ana@example.org"),
        "nothing changes before the link is opened"
    );
    w.identity.confirm_email_change(&token).await.unwrap();
    let account = w.account(ana).await;
    assert_eq!(account.email.as_deref(), Some("ana.new@example.org"));
    assert_eq!(
        account.username.as_deref(),
        Some("ana.new@example.org"),
        "a username that was the email follows it"
    );
    assert_eq!(account.pending_email, None);
    assert_eq!(
        error(w.identity.confirm_email_change(&token).await).1,
        "identity.token_invalid"
    );

    w.advance(time::Duration::minutes(16));
    let later = w
        .identity
        .authenticate(&w.session("ana.new@example.org").await.1)
        .await
        .unwrap();
    w.advance(time::Duration::minutes(16));
    assert_eq!(
        error(w.identity.change_email(&later, "ana.third@example.org").await).1,
        "identity.step_up_required"
    );
    w.drop().await;
}

#[tokio::test]
async fn an_account_is_found_by_the_identifier_a_system_gives_it() {
    let w = world().await;
    let sis = |id: &str| kampus_db::references::ExternalReference::new("sis", id).unwrap();
    let ana = w.person("ana@example.org").await;
    let bea = w.person("bea@example.org").await;
    let set = w
        .identity
        .set_account_reference(&w.admin, ana, &sis("S-001"))
        .await
        .unwrap();
    assert_eq!(set, [sis("S-001")]);
    let found = w
        .identity
        .account_by_reference(&w.admin, w.campus, &sis("S-001"))
        .await
        .unwrap();
    assert_eq!(found.id, ana);
    assert_eq!(
        error(
            w.identity
                .set_account_reference(&w.admin, bea, &sis("S-001"))
                .await
        )
        .1,
        "references.taken"
    );
    w.identity
        .set_account_reference(&w.admin, ana, &sis("S-002"))
        .await
        .unwrap();
    assert_eq!(
        w.identity.account_references(&w.admin, ana).await.unwrap(),
        [sis("S-002")]
    );
    assert_eq!(
        error(
            w.identity
                .account_by_reference(&w.admin, w.campus, &sis("S-001"))
                .await
        )
        .1,
        "references.not_found"
    );
    w.identity
        .remove_account_reference(&w.admin, ana, "sis")
        .await
        .unwrap();
    assert_eq!(
        error(w.identity.remove_account_reference(&w.admin, ana, "sis").await).1,
        "references.not_found"
    );
    w.drop().await;
}

#[tokio::test]
async fn guesses_sent_at_once_count_one_by_one() {
    let w = world().await;
    w.person("ana@example.org").await;
    let guesses = (0..12).map(|_| {
        let (identity, campus) = (w.identity.clone(), w.campus);
        tokio::spawn(async move {
            identity
                .sign_in(
                    campus,
                    SignIn {
                        name: "ana@example.org".to_owned(),
                        credential: Credential::Password("a wrong password".to_owned()),
                        client: Client::default(),
                    },
                )
                .await
                .unwrap_err()
                .kind()
        })
    });
    let mut looked_at = 0;
    for guess in guesses.collect::<Vec<_>>() {
        looked_at += u32::from(guess.await.unwrap() == ErrorKind::Unauthenticated);
    }
    assert_eq!(
        looked_at,
        CampusPolicy::default().throttle.slow_after,
        "the others wait, as if they had come one after the other"
    );
    w.drop().await;
}

#[tokio::test]
async fn an_open_session_gives_no_endless_guesses_at_the_password() {
    let w = world().await;
    w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    w.advance(time::Duration::seconds(1));
    let throttle = CampusPolicy::default().throttle;
    for _ in 0..throttle.slow_after {
        assert_eq!(
            error(w.identity.step_up(&session, "a wrong password").await).1,
            "identity.password_wrong"
        );
    }
    assert_eq!(
        error(w.identity.step_up(&session, PASSWORD).await).0,
        ErrorKind::RateLimited
    );
    assert_eq!(
        error(
            w.identity
                .change_password(&session, "a wrong password", "another-quiet-river")
                .await
        )
        .0,
        ErrorKind::RateLimited
    );
    w.advance(time::Duration::minutes(1));
    w.identity.step_up(&session, PASSWORD).await.unwrap();
    w.drop().await;
}

#[tokio::test]
async fn an_address_is_written_to_a_few_times_an_hour_whoever_asks() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    for email in ["ana@example.org", "new@example.org"] {
        let before = w.courier.sent().len();
        for _ in 0..6 {
            w.identity
                .sign_up(
                    w.campus,
                    SignUp {
                        email: email.to_owned(),
                        accepted_terms: true,
                    },
                )
                .await
                .unwrap();
        }
        assert_eq!(w.courier.sent().len() - before, 3, "{email}");
    }
    let address = Some("203.0.113.9");
    for _ in 0..CampusPolicy::default().throttle.address_lock_after {
        w.identity.count_message_request(w.campus, address).await.unwrap();
    }
    assert_eq!(
        error(w.identity.count_message_request(w.campus, address).await).1,
        "identity.messages_throttled"
    );
    assert_eq!(w.account(ana).await.status, AccountStatus::Active);
    w.session("ana@example.org").await;
    w.drop().await;
}

#[tokio::test]
async fn the_links_of_a_recovery_stop_working_once_the_password_or_the_email_changes() {
    let w = world().await;
    w.person("ana@example.org").await;
    let link = |w: &World| match w.courier.last_to("ana@example.org").map(|m| m.notice) {
        Some(Notice::Recovery { token }) => token,
        other => panic!("a recovery link was expected: {other:?}"),
    };
    let invalid = (ErrorKind::Validation, "identity.token_invalid".to_owned());

    w.identity
        .start_recovery(w.campus, "ana@example.org")
        .await
        .unwrap();
    let first = link(&w);
    let (session, _) = w.session("ana@example.org").await;
    w.identity
        .change_password(&session, PASSWORD, "another-quiet-river")
        .await
        .unwrap();
    assert_eq!(
        error(w.identity.complete_recovery(&first, None, PASSWORD).await),
        invalid
    );

    w.identity
        .start_recovery(w.campus, "ana@example.org")
        .await
        .unwrap();
    let second = link(&w);
    let session = match w
        .sign_in("ana@example.org", "another-quiet-river", None)
        .await
        .unwrap()
    {
        SignInOutcome::SignedIn(new) => new.session,
        SignInOutcome::SecondFactorRequired { .. } => unreachable!(),
    };
    w.identity
        .change_email(&session, "ana.new@example.org")
        .await
        .unwrap();
    let Some(Notice::ConfirmNewEmail { token }) = w.courier.last_to("ana.new@example.org").map(|m| m.notice)
    else {
        panic!("the new address receives its link");
    };
    w.identity.confirm_email_change(&token).await.unwrap();
    assert_eq!(
        error(w.identity.complete_recovery(&second, None, PASSWORD).await),
        invalid,
        "a link in the old mailbox opens nothing"
    );
    w.drop().await;
}

#[tokio::test]
async fn nobody_hands_out_a_token_with_more_than_they_hold() {
    let w = world().await;
    let robot = w
        .identity
        .create_service_account(&w.admin, w.campus, "robot")
        .await
        .unwrap();
    w.access
        .grant(&w.admin, w.roles["campus_administrator"], w.campus, robot, None)
        .await
        .unwrap();
    w.access
        .set_role_value(
            &w.admin,
            w.roles["manager"],
            TOKEN_MANAGE_ANY,
            Some(kampus_access::Value::Allow),
        )
        .await
        .unwrap();
    let token = |permission: &str| TokenRequest {
        name: "integration".to_owned(),
        scopes: vec![TokenScope {
            permission: permission.to_owned(),
            scope: w.campus,
        }],
        expires_at: None,
    };
    let manager = Actor::Principal(w.manager);
    let refused = w
        .identity
        .create_token_for(&manager, robot, token(ACCOUNT_DELETE))
        .await
        .unwrap_err();
    assert_eq!(refused.fields()[0].rule, "not_held");
    w.identity
        .create_token_for(&manager, robot, token(ACCOUNT_READ))
        .await
        .unwrap();
    w.identity
        .create_token_for(&w.admin, robot, token(ACCOUNT_DELETE))
        .await
        .unwrap();
    let listed = w.identity.tokens_of(&w.admin, robot).await.unwrap();
    assert_eq!(listed.len(), 2);
    assert!(listed.iter().all(|t| t.scopes.len() == 1));
    w.drop().await;
}

#[tokio::test]
async fn an_account_that_alone_manages_the_campus_is_not_suspended() {
    let w = world().await;
    let boss = w.person("boss@example.org").await;
    w.access
        .grant(&w.admin, w.roles["campus_administrator"], w.campus, boss, None)
        .await
        .unwrap();
    let Actor::Principal(admin) = w.admin else {
        unreachable!()
    };
    w.access.set_principal_active(admin, false).await.unwrap();
    w.access
        .set_role_value(
            &Actor::Principal(boss),
            w.roles["manager"],
            kampus_access::permissions::GRANT_CREATE,
            None,
        )
        .await
        .unwrap();
    let manager = Actor::Principal(w.manager);
    assert_eq!(
        error(w.identity.suspend(&manager, boss, "a mistake", None).await),
        (ErrorKind::Conflict, "access.campus_unmanaged".to_owned())
    );
    assert_eq!(
        w.identity.account(&manager, boss).await.unwrap().status,
        AccountStatus::Active
    );
    w.drop().await;
}

#[tokio::test]
async fn the_export_of_an_account_holds_what_identifies_it_and_no_secret() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    let setup = w.identity.new_totp_secret(&session).await.unwrap();
    w.identity
        .confirm_totp(&session, "phone", &setup.secret, &current_code(&w, &setup.secret))
        .await
        .unwrap();
    let data = w.identity.personal_data(ana).await.unwrap();
    assert_eq!(data["account"][0]["email"], "ana@example.org");
    assert_eq!(data["session"].as_array().unwrap().len(), 1);
    assert_eq!(data["second_factor"][0]["label"], "phone");
    let text = data.to_string();
    for secret in ["hash", "encrypted"] {
        assert!(!text.contains(secret), "{secret} in {text}");
    }
    w.drop().await;
}

#[tokio::test]
async fn no_change_waits_for_a_second_connection() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    let setup = w.identity.new_totp_secret(&session).await.unwrap();
    w.identity
        .confirm_totp(&session, "phone", &setup.secret, &current_code(&w, &setup.secret))
        .await
        .unwrap();
    w.advance(time::Duration::minutes(1));
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").unwrap();
    let one = Database::connect(&url, w.db.prefix().clone(), 1).await.unwrap();
    let access = Access::new(one.clone(), w.clock.clone());
    let identity = Identity::new(
        one.clone(),
        access,
        w.clock.clone(),
        Arc::new(FixedPolicies(policy())),
        w.courier.clone(),
        SecretKey::generate().unwrap(),
    )
    .with_password_cost(PasswordCost {
        memory_kib: 64,
        iterations: 1,
        parallelism: 1,
    });
    let work = async {
        let (challenge, _) = challenge(&w, "ana@example.org").await;
        identity
            .complete_sign_in(
                &challenge,
                Proof::RecoveryCode("wrong".to_owned()),
                &Client::default(),
            )
            .await
            .unwrap_err();
        identity.step_up(&session, PASSWORD).await.unwrap();
        identity
            .start_recovery(w.campus, "ana@example.org")
            .await
            .unwrap();
        let Some(Notice::Recovery { token }) = w.courier.last_to("ana@example.org").map(|m| m.notice) else {
            panic!("a recovery link was sent");
        };
        identity
            .complete_recovery(&token, None, "another-quiet-river")
            .await
            .unwrap_err();
        identity.suspend(&w.admin, ana, "a test", None).await.unwrap();
        identity.reactivate(&w.admin, ana, "a test", None).await.unwrap();
        identity
            .schedule_deletion(&w.admin, ana, "a test", None)
            .await
            .unwrap();
        identity.erase_account(ana).await.unwrap();
    };
    tokio::time::timeout(std::time::Duration::from_secs(20), work)
        .await
        .expect("with one connection every change ends at once or never");
    one.close().await;
    w.drop().await;
}

#[tokio::test]
async fn a_provider_that_does_not_answer_is_not_described_to_whoever_signs_in() {
    let w = world().await;
    let provider = provider(&w, "http://127.0.0.1:9/", LinkingPolicy::SubjectOnly).await;
    let failed = w
        .identity
        .oidc_start(provider, REDIRECT, false)
        .await
        .unwrap_err();
    assert_eq!(failed.kind(), ErrorKind::Unavailable);
    assert_eq!(failed.params(), [], "its address is for the log");
    assert!(failed.with_causes().len() > failed.to_string().len());
    w.drop().await;
}

#[tokio::test]
async fn what_happens_to_an_account_is_told_and_audited_with_no_personal_data() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let manager = Actor::Principal(w.manager);
    w.session("ana@example.org").await;
    assert!(
        w.sign_in("ana@example.org", "wrong", Some("192.0.2.7"))
            .await
            .is_err()
    );
    assert!(w.sign_in("nobody@example.org", "wrong", None).await.is_err());
    let service = w
        .identity
        .create_service_account(&w.admin, w.campus, "importer")
        .await
        .unwrap();
    w.access
        .grant(&w.admin, w.roles["manager"], w.campus, service, None)
        .await
        .unwrap();
    let token = w
        .identity
        .create_token_for(
            &w.admin,
            service,
            TokenRequest {
                name: "nightly import".to_owned(),
                scopes: vec![TokenScope {
                    permission: ACCOUNT_READ.to_owned(),
                    scope: w.campus,
                }],
                expires_at: None,
            },
        )
        .await
        .unwrap();
    w.identity.revoke_token(&w.admin, token.id).await.unwrap();
    w.identity.revoke_token(&w.admin, token.id).await.unwrap();
    w.identity
        .suspend(&manager, ana, "unpaid fees", None)
        .await
        .unwrap();
    w.identity
        .reactivate(&manager, ana, "ana@example.org paid", None)
        .await
        .unwrap();
    w.identity
        .schedule_deletion(&w.admin, ana, "she left", None)
        .await
        .unwrap();
    w.identity.cancel_deletion(&w.admin, ana, None).await.unwrap();

    let events = w.db.prefix().schema("events");
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "select e.type_code, e.object, e.actor, e.payload, e.scope,
                exists (select 1 from {events}.\"audit_entry\" a where a.event_id = e.id) as audited
         from {events}.\"event\" e where e.type_code like 'identity.%' and e.object is distinct from $1
         order by e.occurred_at"
    )))
    .bind(w.manager.as_uuid())
    .fetch_all(w.db.pool())
    .await
    .unwrap();
    assert!(
        rows.iter().all(|r| r.get::<bool, _>("audited")),
        "each one is audited"
    );
    let (hers, mut others): (Vec<_>, Vec<_>) = rows
        .iter()
        .partition(|r| r.get::<Option<uuid::Uuid>, _>(1) == Some(ana.as_uuid()));
    others.sort_by_key(|r| r.get::<String, _>(0));
    let codes = |told: &[&sqlx::postgres::PgRow]| -> Vec<String> { told.iter().map(|r| r.get(0)).collect() };
    assert_eq!(
        codes(&hers),
        [
            "identity.account_invited",
            "identity.account_confirmed",
            "identity.signed_in",
            "identity.sign_in_failed",
            "identity.account_suspended",
            "identity.account_reactivated",
            "identity.account_suspended",
            "identity.account_deletion_scheduled",
            "identity.account_deletion_cancelled",
        ],
        "one for each thing that happened to her, in its order"
    );
    assert_eq!(
        codes(&others),
        [
            "identity.account_created",
            "identity.sign_in_failed",
            "identity.token_created",
            "identity.token_revoked",
        ],
        "one for each other thing, whose order nobody promises"
    );
    assert_eq!(
        others[1].get::<serde_json::Value, _>(3)["account"],
        serde_json::Value::Null
    );
    assert_eq!(hers[4].get::<Option<uuid::Uuid>, _>(2), Some(w.manager.as_uuid()));
    for row in &rows {
        assert_eq!(
            row.get::<Option<uuid::Uuid>, _>("scope"),
            Some(w.campus.as_uuid())
        );
        let payload = row.get::<serde_json::Value, _>(3).to_string();
        for personal in [
            "example.org",
            "192.0.2.7",
            "unpaid",
            "importer",
            "nightly",
            "she left",
        ] {
            assert!(!payload.contains(personal), "{personal} is in {payload}");
        }
    }
    w.drop().await;
}

#[tokio::test]
async fn second_factors_recoveries_and_deletions_are_told() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    let added = w.identity.add_email_factor(&session, "Mail").await.unwrap();
    let (challenge, _) = challenge(&w, "ana@example.org").await;
    assert!(
        w.identity
            .complete_sign_in(
                &challenge,
                Proof::RecoveryCode("wrong".to_owned()),
                &Client::default()
            )
            .await
            .is_err()
    );
    w.identity
        .remove_second_factor(&session, added.factor)
        .await
        .unwrap();
    w.identity
        .start_recovery(w.campus, "ana@example.org")
        .await
        .unwrap();
    let Some(Notice::Recovery { token }) = w.courier.last_to("ana@example.org").map(|m| m.notice) else {
        panic!("a link was sent")
    };
    w.identity
        .complete_recovery(&token, None, "another-long-and-quiet-river")
        .await
        .unwrap();
    let codes: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select type_code from {}.\"event\" where object = $1 order by occurred_at, id offset 3",
        w.db.prefix().schema("events")
    )))
    .bind(ana.as_uuid())
    .fetch_all(w.db.pool())
    .await
    .unwrap();
    assert_eq!(
        codes,
        [
            "identity.second_factor_added",
            "identity.sign_in_failed",
            "identity.second_factor_removed",
            "identity.recovery_used",
        ]
    );
    w.drop().await;
}

#[tokio::test]
async fn a_manager_takes_the_second_factors_of_a_person_away() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (session, token) = w.session("ana@example.org").await;
    w.identity.add_email_factor(&session, "Mail").await.unwrap();
    let (manager, _) = w.session("manager@example.org").await;
    let actor = Actor::Principal(w.manager);
    let factors = w.identity.second_factors_of(&actor, ana).await.unwrap();
    assert_eq!(
        factors.iter().map(|f| f.kind).collect::<Vec<_>>(),
        [FactorKind::Email]
    );
    assert_eq!(
        w.identity
            .second_factors_of(&Actor::Principal(ana), w.manager)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    let (waiting, _) = challenge(&w, "ana@example.org").await;

    w.identity.reset_second_factors(&manager, ana).await.unwrap();
    assert_eq!(
        w.courier.last_to("ana@example.org").map(|m| m.notice),
        Some(Notice::SecondFactorsReset)
    );
    for table in ["second_factor", "recovery_code", "session"] {
        assert_eq!(w.count(table, ana).await, 0, "{table}");
    }
    assert_eq!(
        w.identity.authenticate(&token).await.unwrap_err().code(),
        "identity.session_invalid"
    );
    assert_eq!(
        w.identity.send_email_code(&waiting).await.unwrap_err().code(),
        "identity.token_invalid",
        "a sign-in half way starts again"
    );
    let (again, _) = w.session("ana@example.org").await;
    assert_eq!(again.mfa_level, MfaLevel::None, "the password is enough again");
    let (told, by): (String, Option<uuid::Uuid>) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select type_code, actor from {}.\"event\" where object = $1 and type_code like '%second_factors_reset'",
        w.db.prefix().schema("events")
    )))
    .bind(ana.as_uuid())
    .fetch_one(w.db.pool())
    .await
    .unwrap();
    assert_eq!(
        (told.as_str(), by),
        ("identity.second_factors_reset", Some(w.manager.as_uuid()))
    );
    assert_eq!(
        error(w.identity.reset_second_factors(&manager, ana).await),
        (ErrorKind::Conflict, "identity.no_second_factor".to_owned())
    );
    w.drop().await;
}

#[tokio::test]
async fn nobody_takes_the_second_factors_of_someone_who_holds_more_or_without_a_recent_sign_in() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let (ana_session, _) = w.session("ana@example.org").await;
    w.identity.add_email_factor(&ana_session, "Mail").await.unwrap();
    let (manager, _) = w.session("manager@example.org").await;
    assert_eq!(
        error(w.identity.reset_second_factors(&ana_session, w.manager).await).0,
        ErrorKind::PermissionDenied
    );
    w.access
        .grant(&w.admin, w.roles["campus_administrator"], w.campus, ana, None)
        .await
        .unwrap();
    assert_eq!(
        error(w.identity.reset_second_factors(&manager, ana).await),
        (ErrorKind::PermissionDenied, "identity.holds_more".to_owned())
    );
    assert_eq!(w.count("second_factor", ana).await, 1);
    assert_eq!(
        error(w.identity.reset_second_factors(&manager, w.manager).await),
        (ErrorKind::Conflict, "identity.own_account".to_owned())
    );
    let ben = w.person("ben@example.org").await;
    w.advance(time::Duration::minutes(16));
    assert_eq!(
        error(w.identity.reset_second_factors(&manager, ben).await),
        (
            ErrorKind::PermissionDenied,
            "identity.step_up_required".to_owned()
        )
    );
    w.drop().await;
}

#[tokio::test]
async fn a_role_that_asks_for_a_second_factor_reaches_the_sessions_already_open() {
    let w = world().await;
    let bea = w.person("bea@example.org").await;
    w.person("leo@example.org").await;
    let (_, before) = w.session("bea@example.org").await;
    let (_, other) = w.session("leo@example.org").await;
    w.access
        .grant(&w.admin, w.roles["manager"], w.campus, bea, None)
        .await
        .unwrap();
    assert!(w.identity.authenticate(&before).await.is_ok());
    w.access
        .set_role_second_factor(&w.admin, w.roles["manager"], true)
        .await
        .unwrap();
    assert_eq!(
        error(w.identity.authenticate(&before).await),
        (
            ErrorKind::Unauthenticated,
            "identity.second_factor_demanded".to_owned()
        ),
        "she signs in again, with a second factor"
    );
    assert!(
        w.identity.authenticate(&other).await.is_ok(),
        "nobody without the role signs in again"
    );

    let (challenge_token, _) = challenge(&w, "bea@example.org").await;
    let secret = w
        .identity
        .totp_secret_for_sign_in(&challenge_token)
        .await
        .unwrap()
        .secret;
    let with = |code: String| Proof::EnrolTotp {
        label: "phone".to_owned(),
        secret: secret.clone(),
        code,
    };
    assert_eq!(
        error(
            w.identity
                .complete_sign_in(&challenge_token, with("000".to_owned()), &Client::default())
                .await
        ),
        (ErrorKind::Validation, "identity.totp_code_wrong".to_owned()),
        "a code typed wrong while the app is set up does not start the sign-in again"
    );
    let completed = w
        .identity
        .complete_sign_in(
            &challenge_token,
            with(current_code(&w, &secret)),
            &Client::default(),
        )
        .await
        .unwrap();
    let (again, _) = challenge(&w, "bea@example.org").await;
    assert_eq!(
        error(w.identity.totp_secret_for_sign_in(&again).await).1,
        "identity.second_factor_present",
        "the factor she has is the one to give"
    );
    assert!(
        w.identity.authenticate(&completed.session.token).await.is_ok(),
        "a session with its second factor stays"
    );
    w.drop().await;
}

/// A collection that knows one password.
struct OneKnown;

#[async_trait::async_trait]
impl kampus_identity::LeakedPasswords for OneKnown {
    async fn is_leaked(&self, password: &str) -> Result<bool> {
        Ok(password == "a-password-of-ours")
    }
}

#[tokio::test]
async fn nobody_chooses_a_password_that_is_known() {
    let mut w = world().await;
    let create = async |identity: &Identity, name: &str, password: &str| {
        identity
            .create_person(&w.admin, w.campus, &format!("{name}@example.org"), None, password)
            .await
    };
    for (name, common) in [
        ("one", "qwertyuiop123"),
        ("two", "Password2026"),
        ("three", "!!liverpool!!"),
    ] {
        let rejected = create(&w.identity, name, common).await.unwrap_err();
        assert_eq!(rejected.code(), "identity.password_rejected", "{common}");
        assert_eq!(rejected.fields()[0].rule, "common", "{common}");
    }
    create(&w.identity, "four", "liverpool-by-the-river")
        .await
        .unwrap();
    create(&w.identity, "five", "a-password-of-ours").await.unwrap();

    w.identity
        .start_recovery(w.campus, "four@example.org")
        .await
        .unwrap();
    let Some(Notice::Recovery { token }) = w.courier.last_to("four@example.org").map(|m| m.notice) else {
        panic!("a link was sent")
    };
    let refused = w.identity.complete_recovery(&token, None, "Password2026").await;
    assert_eq!(refused.unwrap_err().fields()[0].rule, "common");
    w.identity
        .complete_recovery(&token, None, "another-long-and-quiet-river")
        .await
        .expect("the link still works after a password that is refused");

    let ours = w.identity.clone().with_leaked_passwords(Arc::new(OneKnown));
    assert!(create(&ours, "six", "a-password-of-ours").await.is_err());
    w.identity = ours;
    w.drop().await;
}

#[tokio::test]
async fn whoever_signs_up_uses_an_address_the_campus_takes_and_accepts_its_terms() {
    let w = world_with(CampusPolicy {
        allowed_domains: vec!["example.org".to_owned()],
        ..policy()
    })
    .await;
    for (email, accepted_terms, expected) in [
        ("ana@example.com", true, vec!["email domain"]),
        ("ana.example.org", true, vec!["email format"]),
        ("ana@example.org", false, vec!["accepted_terms required"]),
        (
            "ana@example.com",
            false,
            vec!["accepted_terms required", "email domain"],
        ),
    ] {
        let refused = w
            .identity
            .sign_up(
                w.campus,
                SignUp {
                    email: email.to_owned(),
                    accepted_terms,
                },
            )
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "identity.sign_up_invalid");
        let problems: Vec<String> = refused
            .fields()
            .iter()
            .map(|f| format!("{} {}", f.field, f.rule))
            .collect();
        assert_eq!(problems, expected, "{email}");
        assert!(w.courier.last_to(email).is_none(), "nothing is sent");
    }
    w.identity
        .sign_up(
            w.campus,
            SignUp {
                email: "ana@EXAMPLE.org".to_owned(),
                accepted_terms: true,
            },
        )
        .await
        .unwrap();
    assert!(w.courier.last_to("ana@example.org").is_some());
    w.drop().await;
}

#[tokio::test]
async fn an_account_without_a_password_keeps_its_last_way_in() {
    let _provider = PROVIDER.lock().await;
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let google = provider(&w, "verified", LinkingPolicy::VerifiedEmail).await;
    let OidcOutcome::SignedIn(SignInOutcome::SignedIn(new)) = through_provider(&w, google).await.unwrap()
    else {
        panic!("signed in through the provider");
    };
    let links = w.identity.identity_links(&new.session).await.unwrap();
    assert_eq!(links.len(), 1);
    let run = async |statement: String| {
        sqlx::raw_sql(sqlx::AssertSqlSafe(statement))
            .execute(w.db.pool())
            .await
            .unwrap();
    };
    let (kept, password) = (w.table("kept"), w.table("password"));
    run(format!(
        "create table {kept} as select * from {password} where account_id = '{ana}';
         delete from {password} where account_id = '{ana}'"
    ))
    .await;
    assert_eq!(
        error(w.identity.remove_identity_link(&new.session, links[0].id).await),
        (ErrorKind::Conflict, "identity.last_way_in".to_owned())
    );
    run(format!("insert into {password} select * from {kept}")).await;
    w.identity
        .remove_identity_link(&new.session, links[0].id)
        .await
        .unwrap();
    assert_eq!(w.identity.identity_links(&new.session).await.unwrap().len(), 0);
    w.drop().await;
}

#[tokio::test]
async fn second_factors_have_a_name_each_and_recovery_codes_need_one() {
    let w = world().await;
    w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    assert_eq!(
        error(w.identity.regenerate_recovery_codes(&session).await),
        (ErrorKind::Conflict, "identity.no_second_factor".to_owned())
    );
    for label in [" ".to_owned(), "x".repeat(101)] {
        assert_eq!(
            error(w.identity.add_email_factor(&session, &label).await).1,
            "identity.factor_label_invalid"
        );
    }
    let first = w
        .identity
        .add_email_factor(&session, "mail")
        .await
        .unwrap()
        .recovery_codes
        .unwrap();
    assert_eq!(
        error(w.identity.add_email_factor(&session, "mail").await),
        (ErrorKind::Conflict, "identity.factor_label_taken".to_owned())
    );
    let second = w.identity.regenerate_recovery_codes(&session).await.unwrap();
    assert_eq!(second.len(), 10);
    assert!(second.iter().all(|code| !first.contains(code)));
    let (asked, _) = challenge(&w, "ana@example.org").await;
    assert_eq!(
        error(
            w.identity
                .complete_sign_in(&asked, Proof::RecoveryCode(first[0].clone()), &Client::default())
                .await
        )
        .1,
        "identity.second_factor_failed",
        "the codes before stop working"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_deletion_is_scheduled_once_and_cancelled_once() {
    let w = world().await;
    let ana = w.person("ana@example.org").await;
    let not_yet = w.identity.cancel_deletion(&w.admin, ana, None).await;
    assert_eq!(
        error(not_yet),
        (ErrorKind::Conflict, "identity.deletion_not_scheduled".to_owned())
    );
    w.identity
        .schedule_deletion(&w.admin, ana, "she left", None)
        .await
        .unwrap();
    let due = w.account(ana).await.deletion_due_at;
    w.advance(time::Duration::days(1));
    assert_eq!(
        error(w.identity.schedule_deletion(&w.admin, ana, "again", None).await),
        (ErrorKind::Conflict, "identity.deletion_scheduled".to_owned())
    );
    assert_eq!(
        w.account(ana).await.deletion_due_at,
        due,
        "asking again does not put it off"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_token_is_for_an_active_account_and_says_what_is_missing() {
    let w = world().await;
    let service = w
        .identity
        .create_service_account(&w.admin, w.campus, "grades-sync")
        .await
        .unwrap();
    let nothing = TokenRequest {
        name: " ".to_owned(),
        scopes: Vec::new(),
        expires_at: Some(Timestamp::from_offset_date_time(
            w.identity_now() - time::Duration::hours(1),
        )),
    };
    let refused = w
        .identity
        .create_token_for(&w.admin, service, nothing.clone())
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "identity.api_token_invalid_request");
    let missing: Vec<&str> = refused.fields().iter().map(|f| f.field.as_str()).collect();
    assert_eq!(missing, ["name", "expires_at", "scopes"]);
    w.identity
        .suspend(&w.admin, service, "retired", None)
        .await
        .unwrap();
    assert_eq!(
        error(w.identity.create_token_for(&w.admin, service, nothing).await),
        (ErrorKind::Conflict, "identity.account_not_active".to_owned())
    );
    for unknown in ["kmp_0123456789_nothing", "", "a word"] {
        assert_eq!(
            error(w.identity.authenticate_token(unknown).await).0,
            ErrorKind::Unauthenticated
        );
    }
    w.drop().await;
}

#[tokio::test]
async fn the_new_email_is_another_one() {
    let w = world().await;
    w.person("ana@example.org").await;
    let (session, _) = w.session("ana@example.org").await;
    for (email, code) in [
        ("Ana@example.org", "identity.email_unchanged"),
        ("ana at example.org", "identity.email_invalid"),
    ] {
        assert_eq!(error(w.identity.change_email(&session, email).await).1, code);
    }
    w.drop().await;
}
