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

//! What the plugin keeps in the cache, which may forget it at any time.

use std::time::Duration;

/// A place of the cache.
#[derive(Debug, Clone, Copy)]
pub struct Kept {
    /// What starts its keys.
    pub namespace: &'static str,
    /// How long an entry lives.
    pub lasts: Duration,
}

/// The cache "lentcount", the same for everybody.
pub const LENTCOUNT: Kept = Kept {
    namespace: "local_loans.lentcount",
    lasts: Duration::from_mins(5),
};
