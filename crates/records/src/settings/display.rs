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
// @package   kampus-records
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The settings records declares: how the grades of a course are shown.

use std::collections::BTreeMap;

use kampus_access::ScopeId;
use kampus_common::Result;
use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};
use kampus_settings::{Resolved, Settings};

use crate::permissions::MANAGE;
use crate::{Display, DisplayKind, Records};

/// The key of how grades are shown.
pub const DISPLAY: &str = "records.display";

/// The key of how many decimals the grades show.
pub const DECIMALS: &str = "records.decimals";

/// How many decimals the grades show when no scope says.
const DEFAULT_DECIMALS: u32 = 2;

/// Where how grades are shown may be set.
const LEVELS: &[ScopeKind] = &[ScopeKind::Campus, ScopeKind::Category, ScopeKind::Course];

/// The settings of this module.
pub const SETTINGS: &[SettingDeclaration] = &[
    SettingDeclaration {
        key: DISPLAY,
        summary: "How grades are shown: as points, percentages or letters",
        group: "grades",
        kind: ValueKind::Choice {
            options: &["points", "percentage", "letter"],
            default: "points",
        },
        levels: LEVELS,
        permission: MANAGE,
        restart_required: false,
    },
    SettingDeclaration {
        key: DECIMALS,
        summary: "How many decimals the numbers of grades show",
        group: "grades",
        kind: ValueKind::Integer {
            min: 0,
            max: 5,
            default: 2,
        },
        levels: LEVELS,
        permission: MANAGE,
        restart_required: false,
    },
];

impl Records {
    /// How the grades of a course are shown, as its settings resolve it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub(crate) async fn display(&self, scope: ScopeId) -> Result<Display> {
        let resolved = Settings::new(self.db.clone(), self.access.clone())
            .resolve_prefix("records.", scope)
            .await?;
        Ok(display_of(&resolved))
    }

    /// How the grades of some courses are shown, by the scope of each, as [`Records::display`] answers for one.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub(crate) async fn display_among(&self, scopes: &[ScopeId]) -> Result<BTreeMap<ScopeId, Display>> {
        Ok(Settings::new(self.db.clone(), self.access.clone())
            .resolve_prefix_among("records.", scopes)
            .await?
            .into_iter()
            .map(|(scope, resolved)| (scope, display_of(&resolved)))
            .collect())
    }
}

/// How grades are shown, from the settings resolved in a scope.
fn display_of(resolved: &BTreeMap<String, Resolved>) -> Display {
    let kind = match resolved.get(DISPLAY).and_then(|r| r.value.as_str()) {
        Some("percentage") => DisplayKind::Percentage,
        Some("letter") => DisplayKind::Letter,
        _ => DisplayKind::Points,
    };
    let decimals = resolved
        .get(DECIMALS)
        .and_then(|r| r.value.as_u64())
        .and_then(|d| u32::try_from(d).ok())
        .unwrap_or(DEFAULT_DECIMALS);
    Display { kind, decimals }
}
