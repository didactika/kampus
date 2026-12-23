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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The people of messaging: the names of those a person shares a conversation with, and whom they may write
//! to. A name is given only to someone the rules of messaging already let the person reach.

use std::collections::BTreeSet;

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, Result};
use kampus_identity::{AccountId, Identity};
use kampus_users::Users;

use super::person;
use crate::permissions::MESSAGE_ANYONE;
use crate::{Notify, Person, sql};

/// The most people a search answers with.
const MOST: u32 = 50;

/// The most people a search finds before it names them, to answer with the first by name.
const POOL: u32 = 2000;

/// The most people who share a course with someone that a search looks among: their ids alone are read.
const COMPANIONS: u32 = 50_000;

/// The account behind a person.
fn account(person: PrincipalId) -> AccountId {
    AccountId::from_uuid(person.as_uuid())
}

impl Notify {
    /// Users, for the names people go by.
    fn users(&self) -> Result<&Users> {
        self.users
            .as_ref()
            .ok_or_else(|| Error::unavailable("notify.people_unavailable"))
    }

    /// Identity, for who may sign in.
    fn identity(&self) -> Result<&Identity> {
        self.identity
            .as_ref()
            .ok_or_else(|| Error::unavailable("notify.people_unavailable"))
    }

    /// Some people with their names, by name: the name of their profile, or else their username; never their
    /// email, which stands for the username of whoever has none and is not for other people to read. Someone
    /// with neither has no name.
    async fn named(&self, people: &[PrincipalId]) -> Result<Vec<Person>> {
        let accounts: Vec<AccountId> = people.iter().copied().map(account).collect();
        let profiles = self.users()?.names_of(&accounts).await?;
        let usernames = self.identity()?.usernames(&accounts).await?;
        let mut named: Vec<Person> = people
            .iter()
            .filter_map(|p| {
                let username = usernames.get(&account(*p))?;
                let name = profiles
                    .get(&account(*p))
                    .or_else(|| Some(username).filter(|u| !u.contains('@')))
                    .cloned()
                    .unwrap_or_default();
                Some(Person { account: *p, name })
            })
            .collect();
        named.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then(a.account.cmp(&b.account))
        });
        Ok(named)
    }

    /// The names of the people among some accounts who take or took part in a conversation the actor takes
    /// part in; the others are left out, so a name is never told to someone who shares nothing with them.
    ///
    /// # Errors
    ///
    /// `permission_denied` for a visitor, `unavailable` when names cannot be read.
    pub async fn people(&self, actor: &Actor, accounts: &[PrincipalId]) -> Result<Vec<Person>> {
        let me = person(actor)?;
        let shared: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct other.account_id from {member} mine
             join {member} other on other.conversation_id = mine.conversation_id
             where mine.account_id = $1 and mine.left_at is null and other.account_id = any($2)",
            member = self.table("member")
        )))
        .bind(me.as_uuid())
        .bind(accounts.iter().map(PrincipalId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let shared: Vec<PrincipalId> = shared.into_iter().map(PrincipalId::from_uuid).collect();
        self.named(&shared).await
    }

    /// The people a block stands between them and a person, either way.
    async fn blocked_with(&self, me: PrincipalId) -> Result<BTreeSet<PrincipalId>> {
        let rows: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select blocked_id from {block} where account_id = $1
             union select account_id from {block} where blocked_id = $1",
            block = self.table("block")
        )))
        .bind(me.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// The people the actor may write to whose name holds some words, by name: anyone of their campus who may
    /// sign in when the campus lets everyone write to everyone or the actor holds `notify.message.anyone`, only
    /// once something is typed; those who share a course with them when the campus keeps messages to courses, some
    /// of them when nothing is typed; and nobody when the campus turns messages off. They are found by their name or
    /// their username, in the database, however many they are. Never themselves, nor someone a block stands between.
    ///
    /// # Errors
    ///
    /// `permission_denied` for a visitor, `unavailable` when people cannot be read.
    pub async fn recipients(&self, actor: &Actor, words: &str, limit: u32) -> Result<Vec<Person>> {
        let me = person(actor)?;
        let Some(campus) = self.campus_of(me).await? else {
            return Ok(Vec::new());
        };
        let words = words.trim();
        let rule = self.messaging(campus).await?;
        let anyone = rule == "campus" || self.access().check(actor, MESSAGE_ANYONE, campus).await?.allowed;
        let companions: Option<Vec<AccountId>> = if anyone {
            None
        } else if rule == "course" {
            let most = if words.is_empty() { POOL } else { COMPANIONS };
            let sharing = self.courses()?.companions_of(me, most).await?;
            Some(sharing.into_iter().map(account).collect())
        } else {
            return Ok(Vec::new());
        };
        let within = companions.as_deref();
        let among: Vec<AccountId> = match (words.is_empty(), within) {
            (true, None) => return Ok(Vec::new()),
            (true, Some(companions)) => companions.to_vec(),
            (false, _) => self.users()?.named_like(campus, words, within, POOL).await?,
        };
        let found = self
            .identity()?
            .active_people(campus, Some(words), &among, within, POOL)
            .await?;
        let blocked = self.blocked_with(me).await?;
        let reachable: Vec<PrincipalId> = found
            .into_iter()
            .map(|a| PrincipalId::from_uuid(a.as_uuid()))
            .filter(|p| *p != me && !blocked.contains(p))
            .collect();
        let mut people = self.named(&reachable).await?;
        people.truncate(usize::try_from(limit.clamp(1, MOST)).unwrap_or(1));
        Ok(people)
    }
}
