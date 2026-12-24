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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The adapters of every port in this build, written by `tools/repo-check --fix` from
//! `crates/*/adapters/*`. Do not edit by hand.

use kampus_common::adapter::Registration;

/// The cache adapters of this build.
pub const CACHE: &[kampus_cache::Adapter] = &[kampus_cache_moka::ADAPTER, kampus_cache_redis::ADAPTER];

/// The mail adapters of this build.
pub const MAIL: &[kampus_mail::Adapter] = &[kampus_mail_smtp::ADAPTER];

/// The push adapters of this build.
pub const PUSH: &[kampus_push::Adapter] = &[kampus_push_webpush::ADAPTER];

/// The scan adapters of this build.
pub const SCAN: &[kampus_scan::Adapter] = &[kampus_scan_clamd::ADAPTER];

/// The storage adapters of this build.
pub const STORAGE: &[kampus_storage::Adapter] = &[kampus_storage_opendal::ADAPTER];

/// The ports with adapters in this build.
pub const PORTS: &[&str] = &["cache", "mail", "push", "scan", "storage"];

/// What every adapter of this build registers, by port.
#[must_use]
pub fn registrations() -> Vec<Registration> {
    let mut found = Vec::new();
    found.extend(CACHE.iter().map(|a| a.registration("cache")));
    found.extend(MAIL.iter().map(|a| a.registration("mail")));
    found.extend(PUSH.iter().map(|a| a.registration("push")));
    found.extend(SCAN.iter().map(|a| a.registration("scan")));
    found.extend(STORAGE.iter().map(|a| a.registration("storage")));
    found
}

/// The packages of the adapters that come from outside the repository.
pub const EXTERNAL: &[&str] = &[];
