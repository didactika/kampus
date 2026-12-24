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

//! What is done after each event.

use kampus_common::Result;
use kampus_module::Event;

use crate::Loans;
use crate::support::waiting;

impl Loans {
    /// Whoever leaves a course gives back what they borrowed there.
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn enrolment_deleted(&self, event: &Event) -> Result<()> {
        let _ = event;
        waiting("local_loans\\observer::enrolment_deleted").await
    }
}
