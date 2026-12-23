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
// @package   kampus-files
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The settings of files: how much a person may have sent and not used yet.

use kampus_access::ScopeId;
use kampus_common::Result;
use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};
use kampus_settings::Settings;
use sqlx::PgConnection;

use crate::Files;
use crate::permissions::QUOTA_MANAGE;

/// The most files a person has waiting to be used.
pub const PENDING_FILES: &str = "files.pending_files";

/// The most content a person has waiting to be used, in megabytes.
pub const PENDING_MEGABYTES: &str = "files.pending_megabytes";

/// The default of [`PENDING_FILES`].
const DEFAULT_FILES: i64 = 200;

/// The default of [`PENDING_MEGABYTES`].
const DEFAULT_MEGABYTES: i64 = 2048;

/// The bytes of a megabyte.
const MEGABYTE: i64 = 1024 * 1024;

/// The settings of this module.
pub const SETTINGS: &[SettingDeclaration] = &[
    SettingDeclaration {
        key: PENDING_FILES,
        summary: "How many files a person may have sent and not used yet, each for a day at most",
        group: "uploads",
        kind: ValueKind::Integer {
            min: 1,
            max: 100_000,
            default: DEFAULT_FILES,
        },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: QUOTA_MANAGE,
        restart_required: false,
    },
    SettingDeclaration {
        key: PENDING_MEGABYTES,
        summary: "How many megabytes a person may have sent and not used yet; two files of the largest size an area accepts always fit",
        group: "uploads",
        kind: ValueKind::Integer {
            min: 1,
            max: 1_048_576,
            default: DEFAULT_MEGABYTES,
        },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: QUOTA_MANAGE,
        restart_required: false,
    },
];

/// The most a person has waiting to be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PendingLimits {
    /// Files.
    pub(crate) files: i64,
    /// Content, in bytes.
    pub(crate) bytes: i64,
}

impl Files {
    /// The most a person has waiting when they send to a scope, as its campus or the platform sets it, on the
    /// connection of the caller.
    pub(crate) async fn pending_limits(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
    ) -> Result<PendingLimits> {
        let set = Settings::new(self.db.clone(), self.access.clone())
            .resolve_prefix_in(conn, "files.pending_", scope)
            .await?;
        let number = |key: &str, default: i64| set.get(key).and_then(|r| r.value.as_i64()).unwrap_or(default);
        Ok(PendingLimits {
            files: number(PENDING_FILES, DEFAULT_FILES),
            bytes: number(PENDING_MEGABYTES, DEFAULT_MEGABYTES).saturating_mul(MEGABYTE),
        })
    }
}
