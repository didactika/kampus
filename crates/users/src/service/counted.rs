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

//! The reports about the people of a campus, from what identity counts and with the names they show.

use kampus_access::ScopeId;
use kampus_identity::AccountId;
use kampus_module::{ReportAsk, ReportCell, ReportFuture, ReportPage};

use crate::Users;

/// Reads who has not been in for some days, or those of them a search finds.
pub(crate) fn absent(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move {
        let users = ask.services.service::<Users>()?;
        let campus = ScopeId::from_uuid(ask.campus);
        let among = match ask.choices.search.as_deref() {
            Some(words) => Some(users.named_like(campus, words, None, u32::MAX).await?),
            None => None,
        };
        let days = ask.choices.days.unwrap_or_default();
        let found = users
            .identity
            .unseen(campus, days, among.as_deref(), ask.page)
            .await?;
        let accounts: Vec<AccountId> = found.people.iter().map(|p| p.account).collect();
        let names = users.names(&accounts).await?;
        let rows = found
            .people
            .iter()
            .map(|person| {
                vec![
                    ReportCell::person(person.account.as_uuid(), names.get(&person.account)),
                    person.last_seen_at.map_or(
                        ReportCell::NoneSince {
                            since: person.created_at,
                        },
                        |at| ReportCell::Instant { at },
                    ),
                    ReportCell::Instant {
                        at: person.created_at,
                    },
                ]
            })
            .collect();
        Ok(ReportPage {
            rows,
            next: found.next,
            total: Some(found.total),
        })
    })
}

/// Reads how many accounts were made each month.
pub(crate) fn monthly(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move {
        let users = ask.services.service::<Users>()?;
        let (months, next) = users
            .identity
            .accounts_by_month(
                ScopeId::from_uuid(ask.campus),
                ask.time_zone,
                (ask.choices.from, ask.choices.to),
                ask.page,
            )
            .await?;
        let rows = months
            .into_iter()
            .map(|month| {
                vec![
                    ReportCell::Day { day: month.month },
                    ReportCell::Number { number: month.made },
                    ReportCell::Number { number: month.total },
                ]
            })
            .collect();
        Ok(ReportPage {
            rows,
            next,
            total: None,
        })
    })
}
