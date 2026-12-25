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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The settings courses declares: the group mode, resolved through course, section and activity, so a
//! section can work in groups while the rest of the course does not; the outline of a course; and how the
//! catalogue lays out and pages its courses.

pub mod customise;
pub mod reports;

use std::collections::BTreeMap;

use kampus_access::ScopeId;
use kampus_common::Result;
use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};
use kampus_settings::Settings;

use crate::permissions::{CATEGORY_MANAGE, COURSE_UPDATE, GROUPS_MANAGE};
use crate::{Courses, GroupMode};

/// The key of the group mode.
pub const GROUP_MODE: &str = "courses.group_mode";

/// The key of the outline a course is presented with.
pub const OUTLINE: &str = "courses.outline";

/// The outline of a course when no scope chooses another, or the one chosen is no longer installed.
pub const STANDARD_OUTLINE: &str = "outline_sections";

/// The key of how the catalogue lays its courses out.
pub const CATALOGUE_VIEW: &str = "courses.catalogue_view";

/// The key of how many courses a page of the catalogue holds.
pub const CATALOGUE_SIZE: &str = "courses.catalogue_size";

/// How many courses a page of the catalogue holds when no scope says.
pub const DEFAULT_CATALOGUE_SIZE: u32 = 12;

/// The settings of this module.
pub const SETTINGS: &[SettingDeclaration] = &[
    SettingDeclaration {
        key: GROUP_MODE,
        summary: "Whether people work in groups: none, separate (each group on its own) or visible",
        group: "courses",
        kind: ValueKind::Choice {
            options: &["none", "separate", "visible"],
            default: "none",
        },
        levels: &[ScopeKind::Course, ScopeKind::Section, ScopeKind::Activity],
        permission: GROUPS_MANAGE,
        restart_required: false,
    },
    SettingDeclaration {
        key: OUTLINE,
        summary: "How the content of a course presents its sections and activities: an installed outline plugin",
        group: "courses",
        kind: ValueKind::Plugin {
            of: "outline",
            default: STANDARD_OUTLINE,
        },
        levels: &[
            ScopeKind::Platform,
            ScopeKind::Campus,
            ScopeKind::Category,
            ScopeKind::Course,
        ],
        permission: COURSE_UPDATE,
        restart_required: false,
    },
    SettingDeclaration {
        key: CATALOGUE_VIEW,
        summary: "How the catalogue lays its courses out: as a grid of cards or as a list",
        group: "courses",
        kind: ValueKind::Choice {
            options: &["grid", "list"],
            default: "grid",
        },
        levels: &[
            ScopeKind::Platform,
            ScopeKind::Tenant,
            ScopeKind::Campus,
            ScopeKind::Category,
        ],
        permission: CATEGORY_MANAGE,
        restart_required: false,
    },
    SettingDeclaration {
        key: CATALOGUE_SIZE,
        summary: "How many courses a page of the catalogue holds when the reader chooses none",
        group: "courses",
        kind: ValueKind::Integer {
            min: 1,
            max: 500,
            default: 12,
        },
        levels: &[
            ScopeKind::Platform,
            ScopeKind::Tenant,
            ScopeKind::Campus,
            ScopeKind::Category,
        ],
        permission: CATEGORY_MANAGE,
        restart_required: false,
    },
];

impl Courses {
    /// The outline a course is presented with, as its settings resolve it: the code of an outline plugin.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn outline(&self, scope: ScopeId) -> Result<String> {
        let resolved = Settings::new(self.db.clone(), self.access.clone())
            .resolve(OUTLINE, scope)
            .await?;
        Ok(resolved
            .value
            .as_str()
            .filter(|code| !code.is_empty())
            .unwrap_or(STANDARD_OUTLINE)
            .to_owned())
    }

    /// The group mode in a course, a section or an activity, as its settings resolve it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn group_mode(&self, scope: ScopeId) -> Result<GroupMode> {
        let resolved = Settings::new(self.db.clone(), self.access.clone())
            .resolve(GROUP_MODE, scope)
            .await?;
        Ok(group_mode_of(&resolved.value))
    }

    /// The group mode in each of some activities, sections or courses, in a fixed number of queries.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn group_modes(&self, scopes: &[ScopeId]) -> Result<BTreeMap<ScopeId, GroupMode>> {
        let resolved = Settings::new(self.db.clone(), self.access.clone())
            .resolve_among(GROUP_MODE, scopes)
            .await?;
        Ok(resolved
            .into_iter()
            .map(|(scope, value)| (scope, group_mode_of(&value)))
            .collect())
    }

    /// What a scope sets of its own, by the key of each setting, for whoever copies what is in it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn own_settings_in(
        &self,
        conn: &mut sqlx::PgConnection,
        scope: ScopeId,
    ) -> Result<BTreeMap<String, serde_json::Value>> {
        Settings::new(self.db.clone(), self.access.clone())
            .set_in(conn, scope)
            .await
    }

    /// Sets in a scope that was just made what another had set of its own.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn carry_settings_in(
        &self,
        conn: &mut sqlx::PgConnection,
        scope: ScopeId,
        values: &BTreeMap<String, serde_json::Value>,
    ) -> Result<()> {
        Settings::new(self.db.clone(), self.access.clone())
            .carry_in(conn, scope, values)
            .await
    }
}

/// The group mode a value of its setting says.
fn group_mode_of(value: &serde_json::Value) -> GroupMode {
    match value.as_str() {
        Some("separate") => GroupMode::Separate,
        Some("visible") => GroupMode::Visible,
        _ => GroupMode::None,
    }
}
