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

//! What was in `library`.

use kampus_common::Result;

use crate::Loans;

impl Loans {
    /// How many days something is lent for.
    ///
    /// A draft of `local_loans_days` (line 35 of `lib.php`): read one against the other before it is used.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn days(&self) -> Result<i64> {
        self.setting_number(crate::settings::campus::DAYS, self.platform().await?)
            .await
    }
}
