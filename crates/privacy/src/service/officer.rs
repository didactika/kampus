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
// @package   kampus-privacy
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What an officer reads: every request of a campus, a page at a time, the legal holds, and the names of the people
//! they are about.

use std::collections::HashMap;

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Cursor, Page, PageRequest, Result, Timestamp};
use kampus_identity::AccountId;
use serde::Serialize;
use sqlx::Row;

use super::request::{COLUMNS, read};
use crate::permissions::{REQUEST_APPROVE, REQUEST_MANAGE};
use crate::{Hold, Privacy, Request, sql};

/// Something about a person, with the name they show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "About{T}")]
pub struct About<T> {
    /// The name of the person; empty for someone who is gone or for the whole campus.
    pub name: String,
    /// What is about them.
    #[serde(flatten)]
    pub what: T,
}

/// Which requests of a campus are listed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequestFilter {
    /// `export` or `deletion`; both without one.
    pub kind: Option<String>,
    /// Its state; every one without it.
    pub state: Option<String>,
}

impl Privacy {
    /// The names some people show.
    async fn names(&self, people: &[PrincipalId]) -> Result<HashMap<AccountId, String>> {
        match &self.users {
            Some(users) => {
                let ids: Vec<AccountId> = people.iter().map(|p| AccountId::from_uuid(p.as_uuid())).collect();
                users.names(&ids).await
            }
            None => Ok(HashMap::new()),
        }
    }

    /// Some requests with the names of the people they are about.
    ///
    /// # Errors
    ///
    /// `unavailable` when names cannot be read.
    pub async fn named(&self, requests: Vec<Request>) -> Result<Vec<About<Request>>> {
        let people: Vec<PrincipalId> = requests.iter().map(|r| r.account).collect();
        let names = self.names(&people).await?;
        Ok(requests
            .into_iter()
            .map(|what| About {
                name: names
                    .get(&AccountId::from_uuid(what.account.as_uuid()))
                    .cloned()
                    .unwrap_or_default(),
                what,
            })
            .collect())
    }

    /// Some holds with the names of the people they are about.
    ///
    /// # Errors
    ///
    /// `unavailable` when names cannot be read.
    pub async fn named_holds(&self, holds: Vec<Hold>) -> Result<Vec<About<Hold>>> {
        let people: Vec<PrincipalId> = holds.iter().filter_map(|h| h.account).collect();
        let names = self.names(&people).await?;
        Ok(holds
            .into_iter()
            .map(|what| About {
                name: what
                    .account
                    .and_then(|a| names.get(&AccountId::from_uuid(a.as_uuid())).cloned())
                    .unwrap_or_default(),
                what,
            })
            .collect())
    }

    /// The requests of a campus, newest first, for whoever handles or approves them there.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `privacy.request.manage` or `privacy.request.approve` in the campus,
    /// `validation` for a cursor that is not one.
    pub async fn campus_requests(
        &self,
        actor: &Actor,
        campus: ScopeId,
        filter: &RequestFilter,
        page: &PageRequest,
    ) -> Result<Page<About<Request>>> {
        if !self.access.check(actor, REQUEST_APPROVE, campus).await?.allowed {
            self.access.require(actor, REQUEST_MANAGE, campus).await?;
        }
        let after = page.after().map(Cursor::instant).transpose()?;
        let columns = COLUMNS
            .split(", ")
            .map(|c| format!("r.{c}"))
            .collect::<Vec<_>>()
            .join(", ");
        let rows = sqlx::query(sql(format!(
            "select {columns} from {} r join {} p on p.id = r.account_id
             where p.campus_id = $1 and ($2::text is null or r.kind = $2) and ($3::text is null or r.state = $3)
               and ($4::timestamptz is null or (r.created_at, r.id) < ($4, $5))
             order by r.created_at desc, r.id desc limit $6",
            self.table("request"),
            self.principals()
        )))
        .bind(campus.as_uuid())
        .bind(filter.kind.as_deref())
        .bind(filter.state.as_deref())
        .bind(after.map(|(at, _)| at.as_offset_date_time()))
        .bind(after.map(|(_, id)| id))
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let found = Page::read(
            &rows,
            page.limit(),
            |r| Cursor::at_instant(Timestamp::from_offset_date_time(r.get("created_at")), r.get("id")),
            |r| Ok(read(r)),
        )?;
        Ok(Page {
            items: self.named(found.items).await?,
            next: found.next,
        })
    }
}
