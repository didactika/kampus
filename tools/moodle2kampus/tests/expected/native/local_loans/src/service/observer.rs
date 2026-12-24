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

//! What was in `observer`.

use kampus_common::Result;
use serde_json::Value;

use crate::support::waiting;

use crate::Loans;

impl Loans {
    /// Counts who looks.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Uses `cache::make`, which is the cache of the process in Kampus.
    /// - Uses `delete` of what it got.
    ///
    /// It stops here because what `event` holds is not known here (line 44 of `classes/observer.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn course_viewed(&self, event_given: &Value) -> Result<()> {
        let _ = event_given;
        waiting("local_loans\\observer::course_viewed").await
    }
}
