// This file is part of activity_checklist, a plugin of Kampus.
//
// Converted from mod_checklist 2026010100 with moodle2kampus on 2026-12-24, which changed it.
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

//! Checklist.

pub mod db;
pub mod module;
pub mod permissions;
pub mod privacy;
pub mod service;
pub mod settings;
pub mod support;

use std::sync::Arc;

use kampus_access::Access;
use kampus_common::Clock;
use kampus_courses::Courses;
use kampus_db::Database;

pub use module::MODULE;

/// The service of the plugin: Checklist.
#[derive(Clone)]
pub struct Checklist {
    /// The database of the installation.
    db: Database,
    /// Access, for what each person may do.
    access: Access,
    /// Where the present comes from.
    clock: Arc<dyn Clock>,
    /// Courses, for their scopes and who takes part.
    courses: Courses,
}

impl std::fmt::Debug for Checklist {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checklist")
            .field("db", &self.db)
            .finish_non_exhaustive()
    }
}

impl Checklist {
    /// The service of an installation.
    #[must_use]
    pub fn new(db: Database, access: Access, clock: Arc<dyn Clock>, courses: Courses) -> Self {
        Self {
            db,
            access,
            clock,
            courses,
        }
    }

    /// The quoted name of a table of this plugin.
    fn table(&self, name: &str) -> String {
        format!("{}.\"{name}\"", self.db.prefix().schema(module::NAME))
    }
}

/// Wraps SQL built by this plugin as audited: only quoted, prefixed names are interpolated, and every value is bound.
fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}
