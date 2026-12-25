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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Writing to the people of a report: whoever may read it and write to many people at once sends the same to everybody
//! it lists at that moment, each apart. The message is what they wrote and nothing else: it never says which report it
//! comes from, nor who else it went to.

use std::collections::BTreeSet;

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, FieldError, PageRequest, Result};
use kampus_module::{ReportCell, ReportChoices, ServiceContext};
use kampus_notify::service::many::{MOST_PEOPLE, Written};
use kampus_notify::{Notify, permissions::MESSAGE_MANY};

use super::read::checked;
use crate::Reports;

impl Reports {
    /// Writes to everybody a report tells of now, narrowed by some choices, but the actor.
    ///
    /// # Errors
    ///
    /// Those of [`Reports::read`] and of [`Notify::write_to_each`], `not_found` (`reports.report_unknown`) for a report
    /// that does not tell of people one writes to, and `validation` (`reports.too_many_people`) for one that tells of
    /// more people than a message goes to, which is then narrowed.
    pub async fn write_to(
        &self,
        actor: &Actor,
        (scope, code): (ScopeId, &str),
        (choices, body): (&ReportChoices, &str),
        services: &ServiceContext,
    ) -> Result<Written> {
        let place = self.place(scope).await?;
        let declared = self.declared(code, place.kind())?;
        if !declared.writes_to {
            return Err(Error::not_found("reports.report_unknown"));
        }
        self.access.require(actor, MESSAGE_MANY, scope).await?;
        let choices = checked(declared, choices)?;
        let mut people: BTreeSet<PrincipalId> = BTreeSet::new();
        let mut after: Option<String> = None;
        loop {
            let page = PageRequest::new(Some(kampus_common::page::MAX_LIMIT), after.as_deref())?;
            let read = self
                .read_in(actor, (&place, declared), &choices, &page, services)
                .await?;
            people.extend(read.rows.iter().filter_map(|row| {
                row.iter().find_map(|cell| match cell {
                    ReportCell::Person { account, .. } => Some(PrincipalId::from_uuid(*account)),
                    _ => None,
                })
            }));
            if people.len() > MOST_PEOPLE {
                return Err(Error::validation(
                    "reports.too_many_people",
                    vec![FieldError::new("choices", "max_items")],
                )
                .with_param("most", MOST_PEOPLE.to_string()));
            }
            match read.next {
                Some(next) => after = Some(next.encode()),
                None => break,
            }
        }
        let people: Vec<PrincipalId> = people.into_iter().collect();
        services
            .service::<Notify>()?
            .write_to_each(actor, scope, &people, body)
            .await
    }
}
