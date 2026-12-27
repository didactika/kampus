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

//! A check read the way it was first written, kept only here: over campuses made at random, whatever the service answers of
//! one scope or of many is what that reading gives.

use kampus_access::{GrantEvaluation, GrantId, ViewAsId};
use sqlx::AssertSqlSafe;

use super::*;

/// How many campuses are made.
const CAMPUSES: usize = 6;
/// The permissions looked at: one to read, one to change and one with a risk.
const LOOKED_AT: [&str; 3] = [VIEW, EDIT, SCRIPT];

/// Numbers that look random and are the same each time.
struct Dice(u64);

impl Dice {
    /// The next number, below a limit.
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        usize::try_from((mixed ^ (mixed >> 31)) % u64::try_from(limit).unwrap()).unwrap()
    }

    /// Whether something that happens so many times of a hundred does.
    fn chance(&mut self, of_a_hundred: usize) -> bool {
        self.below(100) < of_a_hundred
    }

    /// One of several.
    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }

    /// A value of a permission, seldom the one nothing below may change.
    fn value(&mut self) -> &'static str {
        self.one(&[
            "allow", "allow", "allow", "allow", "deny", "deny", "deny", "forbid",
        ])
    }
}

/// A campus made at random.
struct Grown {
    /// Its scopes, the campus first.
    scopes: Vec<ScopeId>,
    /// Whoever asks in it.
    actors: Vec<Actor>,
}

/// Runs a statement of the test, where `{access}` is the schema of access.
macro_rules! run {
    ($w:expr, $sql:expr $(, $value:expr)*) => {
        sqlx::query(AssertSqlSafe($sql.replace("{access}", &$w.db.prefix().schema("access"))))
            $(.bind($value))*
            .execute($w.db.pool())
            .await
            .unwrap()
    };
}

/// Makes a campus with scopes at any depth, some frozen, roles with any values, overrides anywhere, the platform too and
/// often two on the same way up, people with grants that
/// began, ended or did neither, some of another campus, and sessions of whoever sees it as a role.
async fn grow(w: &World, dice: &mut Dice, platform: ScopeId, others: &[ScopeId]) -> Grown {
    let campus = w.access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    let mut roles: Vec<RoleId> = w
        .access
        .install_campus_roles(campus)
        .await
        .unwrap()
        .into_values()
        .collect();
    let second_guest = RoleId::generate();
    run!(
        w,
        "insert into {access}.role (id, campus_id, short_name, template_id)
         select $1, $2, 'Second guest', id from {access}.role_template where code = 'guest'",
        second_guest.as_uuid(),
        campus.as_uuid()
    );
    roles.push(second_guest);
    let mut scopes = vec![campus];
    while scopes.len() < 24 {
        let kind = dice.one(&[
            ScopeKind::Category,
            ScopeKind::Category,
            ScopeKind::Course,
            ScopeKind::Section,
            ScopeKind::Activity,
            ScopeKind::Widget,
            ScopeKind::User,
        ]);
        let parent = dice.one(&scopes);
        if let Ok(scope) = w.access.create_scope(parent, kind).await {
            scopes.push(scope);
        }
    }
    for scope in &scopes[1..] {
        if dice.chance(8) {
            run!(
                w,
                "update {access}.scope set frozen = true where id = $1",
                scope.as_uuid()
            );
        }
    }
    for role in &roles {
        for permission in LOOKED_AT {
            run!(
                w,
                "delete from {access}.role_permission where role_id = $1 and permission_code = $2",
                role.as_uuid(),
                permission
            );
            if dice.chance(75) {
                run!(
                    w,
                    "insert into {access}.role_permission (role_id, permission_code, value) values ($1, $2, $3)",
                    role.as_uuid(),
                    permission,
                    dice.value()
                );
            }
        }
    }
    for _ in 0..45 {
        let (role, permission) = (dice.one(&roles), dice.one(&LOOKED_AT));
        let place = if dice.chance(92) {
            dice.one(&scopes)
        } else {
            platform
        };
        let mut set = vec![(place, dice.value())];
        if dice.chance(60) {
            set.push((dice.one(&scopes[..5]), dice.one(&["allow", "deny", "forbid"])));
        }
        for (place, value) in set {
            run!(
                w,
                "insert into {access}.permission_override (scope_id, role_id, permission_code, value)
                 values ($1, $2, $3, $4) on conflict do nothing",
                place.as_uuid(),
                role.as_uuid(),
                permission,
                value
            );
        }
    }
    let now = w.clock.now().as_offset_date_time();
    let hours = time::Duration::hours;
    let everywhere = [&scopes[..], others].concat();
    let mut actors = vec![Actor::Visitor(campus)];
    let mut before = None;
    for _ in 0..6 {
        let person = PrincipalId::generate();
        w.access.create_principal(person, campus).await.unwrap();
        actors.push(Actor::Principal(person));
        for _ in 0..dice.below(6) {
            let (from, until) = dice.one(&[
                (hours(-5), None),
                (hours(-5), None),
                (hours(-5), Some(hours(5))),
                (hours(-5), Some(hours(-1))),
                (hours(0), Some(hours(1))),
                (hours(-5), Some(hours(0))),
                (hours(2), None),
            ]);
            let place = if dice.chance(90) { &scopes } else { &everywhere };
            run!(
                w,
                "insert into {access}.\"grant\" (id, role_id, scope_id, principal_id, origin, origin_module, valid_from, valid_until)
                 values ($1, $2, $3, $4, $5, $6, $7, $8) on conflict do nothing",
                GrantId::generate().as_uuid(),
                dice.one(&roles).as_uuid(),
                dice.one(place).as_uuid(),
                person.as_uuid(),
                "module",
                "courses",
                now + from,
                until.map(|until| now + until)
            );
        }
        let session = uuid::Uuid::now_v7();
        let (ended, expires) = dice.one(&[
            (false, hours(1)),
            (false, hours(1)),
            (true, hours(1)),
            (false, hours(0)),
        ]);
        run!(
            w,
            "insert into {access}.view_as_session (id, principal_id, scope_id, role_id, started_at, ended_at, expires_at)
             values ($1, $2, $3, $4, $5, $6, $7)",
            session,
            person.as_uuid(),
            dice.one(&scopes).as_uuid(),
            dice.one(&roles).as_uuid(),
            now + hours(-1),
            ended.then_some(now),
            now + expires
        );
        actors.push(Actor::ViewAs(person, ViewAsId::from_uuid(session)));
        if let Some(before) = before.replace(person) {
            actors.push(Actor::ViewAs(before, ViewAsId::from_uuid(session)));
        }
        if dice.chance(12) {
            run!(
                w,
                "update {access}.principal set active = false where id = $1",
                person.as_uuid()
            );
        }
    }
    Grown { scopes, actors }
}

/// What a check is expected to answer: whether they may, the rule that decided and the roles that were looked at.
type Expected = (bool, &'static str, Vec<GrantEvaluation>);

/// The query of a check as it was first written, with the names of its tables in the schema of the test.
const FIRST_READING: &str = "with held as materialized (
         select g.id as grant_id, g.role_id, g.scope_id from {access}.\"grant\" g
         where g.principal_id = $3 and g.valid_from <= $4 and (g.valid_until is null or g.valid_until > $4)
         union all
         select null, v.role_id, v.scope_id from {access}.view_as_session v
         where v.id = $5 and v.principal_id = $6 and v.ended_at is null and v.expires_at > $4
         union all
         select null, r.id, r.campus_id from {access}.role r join {access}.role_template t on t.id = r.template_id
         where t.code = $8 and r.campus_id = $7
     ),
     asked as (
         select s.id, s.campus_id,
             exists (select 1 from {access}.scope_closure c join {access}.scope a on a.id = c.ancestor_id
                 where c.descendant_id = s.id and a.frozen) as frozen,
             ($9::uuid[] is null or exists (select 1 from {access}.scope_closure c
                 where c.descendant_id = s.id and c.ancestor_id = any($9))) as carried
         from {access}.scope s where s.id = any($1)
     )
     select a.id, a.frozen, a.carried, h.grant_id, h.role_id, h.scope_id, h.guest, h.own,
         o.value as set_value, o.scope_id as set_at
     from asked a
     left join lateral (
         select x.grant_id, x.role_id, x.scope_id, c.depth, t.code = $8 as guest,
             (select p.value from {access}.role_permission p where p.role_id = x.role_id and p.permission_code = $2) as own
         from held x join {access}.scope_closure c on c.descendant_id = a.id and c.ancestor_id = x.scope_id
         join {access}.role r on r.id = x.role_id join {access}.role_template t on t.id = r.template_id
     ) h on true
     left join lateral (
         select v.value, v.scope_id from {access}.scope_closure c
         join {access}.permission_override v on v.scope_id = c.ancestor_id and v.role_id = h.role_id and v.permission_code = $2
         join {access}.scope s on s.id = v.scope_id
         where c.descendant_id = a.id and (a.campus_id is null or s.campus_id is not null)
         order by v.value = 'forbid' desc, c.depth limit 1
     ) o on true
     order by a.id, h.depth, h.grant_id";

/// What of a scope decides a check: whether it is frozen, whether the token carries the permission there and each role held,
/// with whether it is that of guests.
type Read = (bool, bool, Vec<(GrantEvaluation, bool)>);

/// Reads some scopes with the first query.
async fn read(
    w: &World,
    actor: &Actor,
    permission: &str,
    scopes: &[ScopeId],
    carried: Option<&[ScopeId]>,
) -> BTreeMap<ScopeId, Read> {
    let (principal, session, visitor) = match *actor {
        Actor::Principal(person) => (Some(person.as_uuid()), None, None),
        Actor::ViewAs(person, session) => (None, Some((session.as_uuid(), person.as_uuid())), None),
        Actor::Visitor(campus) => (None, None, Some(campus.as_uuid())),
    };
    let ids = |scopes: &[ScopeId]| scopes.iter().map(ScopeId::as_uuid).collect::<Vec<_>>();
    let rows = sqlx::query(AssertSqlSafe(
        FIRST_READING.replace("{access}", &w.db.prefix().schema("access")),
    ))
    .bind(ids(scopes))
    .bind(permission)
    .bind(principal)
    .bind(w.clock.now().as_offset_date_time())
    .bind(session.map(|(id, _)| id))
    .bind(session.map(|(_, person)| person))
    .bind(visitor)
    .bind("guest")
    .bind(carried.map(ids))
    .fetch_all(w.db.pool())
    .await
    .unwrap();
    let mut found: BTreeMap<ScopeId, Read> = BTreeMap::new();
    for row in &rows {
        let id = |column: &str| row.get::<Option<uuid::Uuid>, _>(column);
        let value = |column: &str| {
            row.get::<Option<String>, _>(column)
                .map(|value| value.parse::<Value>().unwrap())
        };
        let of = found
            .entry(ScopeId::from_uuid(row.get("id")))
            .or_insert_with(|| (row.get("frozen"), row.get("carried"), Vec::new()));
        let Some(role) = id("role_id") else { continue };
        let (own, set, set_at) = (
            value("own"),
            value("set_value"),
            id("set_at").map(ScopeId::from_uuid),
        );
        let (value, set_at) = if set == Some(Value::Forbid) || (set.is_some() && own != Some(Value::Forbid)) {
            (set, set_at)
        } else {
            (own, None)
        };
        let held = GrantEvaluation {
            grant: id("grant_id").map(GrantId::from_uuid),
            role: RoleId::from_uuid(role),
            scope: ScopeId::from_uuid(row.get("scope_id")),
            value,
            set_at,
        };
        of.2.push((held, row.get("guest")));
    }
    found
}

/// Decides what was read of one scope, by the rules of a check.
fn expected(actor: &Actor, permission: &str, active: bool, (frozen, carried, held): Read) -> Expected {
    let write = permission != VIEW;
    let refused = |rule| (false, rule, Vec::new());
    if matches!(actor, Actor::ViewAs(..)) && (write || !active || held.is_empty()) {
        return refused("view_as_limit");
    }
    if !active {
        return refused("inactive_account");
    }
    if !carried {
        return refused("token_scope");
    }
    if write && frozen {
        return refused("frozen_scope");
    }
    let visitor = matches!(actor, Actor::Visitor(_));
    let limited = write && (visitor || held.iter().any(|(_, guest)| *guest));
    let grants: Vec<GrantEvaluation> = held
        .into_iter()
        .map(|(held, guest)| GrantEvaluation {
            value: held.value.filter(|_| !(write && (visitor || guest))),
            ..held
        })
        .collect();
    let has = |value| grants.iter().any(|held| held.value == Some(value));
    let (allowed, rule) = match (has(Value::Forbid), has(Value::Allow)) {
        (true, _) => (false, "forbidden"),
        (false, true) => (true, "allowed"),
        (false, false) if limited => (false, "guest_limit"),
        (false, false) => (false, "no_allow"),
    };
    (allowed, rule, grants)
}

/// Whether the account behind an actor is active.
async fn is_active(w: &World, actor: &Actor) -> bool {
    let person = match actor {
        Actor::Visitor(_) => return true,
        person => id(*person),
    };
    let sql = "select active from {access}.principal where id = $1"
        .replace("{access}", &w.db.prefix().schema("access"));
    sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(person.as_uuid())
        .fetch_one(w.db.pool())
        .await
        .unwrap()
}

/// Compares what an actor may in some scopes, asked of all at once and one by one of some of them, with the first reading;
/// the rules seen.
async fn compare(
    w: &World,
    actor: &Actor,
    permission: &str,
    scopes: &[ScopeId],
    carried: Option<&[ScopeId]>,
) -> BTreeSet<&'static str> {
    let active = is_active(w, actor).await;
    let first = read(w, actor, permission, scopes, carried).await;
    let decide = |read: &Read| expected(actor, permission, active, read.clone());
    let answers: BTreeMap<ScopeId, Expected> =
        first.iter().map(|(scope, read)| (*scope, decide(read))).collect();
    let open: BTreeSet<ScopeId> = first
        .iter()
        .filter(|(_, (_, carried, held))| decide(&(false, *carried, held.clone())).0)
        .map(|(scope, _)| *scope)
        .collect();
    let allowed: BTreeSet<ScopeId> = answers
        .iter()
        .filter(|(_, answer)| answer.0)
        .map(|(scope, _)| *scope)
        .collect();
    let told = format!("{permission} for {actor:?} carrying {carried:?}");
    let among = w.access.allowed_among(actor, permission, scopes).await.unwrap();
    assert_eq!(among, allowed, "{told}");
    let among = w
        .access
        .allowed_among_while_frozen(actor, permission, scopes)
        .await
        .unwrap();
    assert_eq!(among, open, "{told}, as if nothing were frozen");
    let by_id = |mut grants: Vec<GrantEvaluation>| {
        grants.sort_by_key(|held| (held.grant, held.role, held.scope));
        grants
    };
    for (scope, (may, rule, grants)) in answers.iter().step_by(3) {
        let decision = w.access.check(actor, permission, *scope).await.unwrap();
        assert_eq!(
            (decision.allowed, decision.rule),
            (*may, *rule),
            "{told} in {scope}"
        );
        assert_eq!(by_id(decision.grants), by_id(grants.clone()), "{told} in {scope}");
    }
    answers.into_values().map(|(_, rule, _)| rule).collect()
}

#[tokio::test]
async fn every_check_answers_what_its_first_reading_gives_over_campuses_made_at_random() {
    let w = world().await;
    let mut dice = Dice(20_261_225);
    let platform = "select id from {access}.scope where kind = 'platform'"
        .replace("{access}", &w.db.prefix().schema("access"));
    let platform: uuid::Uuid = sqlx::query_scalar(AssertSqlSafe(platform))
        .fetch_one(w.db.pool())
        .await
        .unwrap();
    let platform = ScopeId::from_uuid(platform);
    let mut others = vec![w.campus, w.course, w.activity];
    let mut rules = BTreeSet::new();
    for _ in 0..CAMPUSES {
        let grown = grow(&w, &mut dice, platform, &others).await;
        let mut scopes = grown.scopes.clone();
        scopes.extend([dice.one(&others), platform]);
        for actor in &grown.actors {
            let permission = dice.one(&LOOKED_AT);
            for permission in BTreeSet::from([VIEW, permission]) {
                rules.extend(compare(&w, actor, permission, &scopes, None).await);
                let carried: Vec<ScopeId> = (0..dice.below(4)).map(|_| dice.one(&scopes)).collect();
                let acting = Acting {
                    actor: *actor,
                    carried: Some(
                        carried
                            .iter()
                            .map(|scope| Carried {
                                permission: permission.to_owned(),
                                scope: *scope,
                            })
                            .collect(),
                    ),
                    session: None,
                };
                let compared = compare(&w, actor, permission, &scopes, Some(&carried));
                rules.extend(within_token(acting, compared).await);
            }
        }
        others.extend(grown.scopes.iter().take(6));
    }
    assert_eq!(
        rules,
        BTreeSet::from([
            "allowed",
            "forbidden",
            "frozen_scope",
            "guest_limit",
            "inactive_account",
            "no_allow",
            "token_scope",
            "view_as_limit",
        ]),
        "each way a check ends was seen"
    );
    w.drop().await;
}
