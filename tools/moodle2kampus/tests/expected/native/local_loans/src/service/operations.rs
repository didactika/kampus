// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the operations of the API do.

use kampus_access::Actor;
use kampus_common::Result;

use crate::Loans;
use crate::model::messages;
use crate::support::waiting;

impl Loans {
    /// The things a course lends.
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn get_items(
        &self,
        actor: &Actor,
        asked: messages::GetItems,
    ) -> Result<Vec<messages::GetItemsAnswerEntry>> {
        let _ = (actor, asked);
        waiting("local_loans\\external\\get_items::execute").await
    }

    /// Lends something to a person.
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn lend(&self, actor: &Actor, asked: messages::Lend) -> Result<messages::LendAnswer> {
        let _ = (actor, asked);
        waiting("local_loans\\external\\lend::execute").await
    }
}
