// This file is part of local_traps, a plugin of Kampus.
//
// Converted from local_traps 1.0.0 (2026060100) with moodle2kampus on 2026-12-24, which changed it.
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

//! What was in `base`.

use kampus_common::Result;
use serde_json::Value;

use crate::support::waiting;

use crate::Traps;

impl Traps {
    /// Whether it has an end, which another kind may say in its own way.
    ///
    /// A draft of `local_traps\base::has_end` (line 28 of `classes/base.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn has_end() -> bool {
        false
    }

    /// How many it holds, which no other kind says.
    ///
    /// A draft of `local_traps\base::holds` (line 35 of `classes/base.php`): read one against the other before it is
    /// used.
    #[must_use]
    pub fn holds() -> i64 {
        3
    }

    /// Asks what another kind may say.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Calls `has_end`.
    /// - Answers what that gives.
    ///
    /// It stops here because which `has_end` runs depends on the class of the object (line 43 of `classes/base.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn is_closed(&self) -> Result<Value> {
        waiting("local_traps\\base::is_closed").await
    }

    /// Asks what no other kind says.
    ///
    /// A draft of `local_traps\base::holds_more` (line 49 of `classes/base.php`): read one against the other before
    /// it is used.
    #[must_use]
    pub fn holds_more() -> i64 {
        Self::holds().saturating_add(1)
    }

    /// What another kind may have more of.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because what `static::ROOM` holds depends on the class of the object (line 57 of
    /// `classes/base.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn room(&self) -> Result<Value> {
        waiting("local_traps\\base::room").await
    }

    /// What this one has.
    ///
    /// A draft of `local_traps\base::own_room` (line 63 of `classes/base.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn own_room() -> i64 {
        5
    }
}
