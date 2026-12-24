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

//! What was in `period`.

use kampus_common::Result;
use serde_json::Value;

use crate::support::waiting;

use crate::Loans;

impl Loans {
    /// The days it lasts.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `days` of what it has.
    ///
    /// It stops here because it uses `days`, which its object keeps (line 45 of `classes/period.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn get_days(&self) -> Result<Value> {
        waiting("local_loans\\period::get_days").await
    }

    /// What it is called.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `name` of what it has.
    ///
    /// It stops here because it uses `name`, which its object keeps (line 54 of `classes/period.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn get_name(&self) -> Result<String> {
        waiting("local_loans\\period::get_name").await
    }

    /// Whether it is longer than a week.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers whether a condition holds.
    ///
    /// It stops here because it uses `days`, which its object keeps (line 63 of `classes/period.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_loans.not_written`) until somebody writes it.
    pub async fn is_long(&self) -> Result<bool> {
        waiting("local_loans\\period::is_long").await
    }
}
