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
// @package   kampus-activity-link
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The setting of a campus: the sites that may be seen inside its pages.

use kampus_module::{ScopeKind, SettingDeclaration, ValueKind};

use crate::permissions::SITES_MANAGE;

/// The sites a link may show inside the page, one per line, such as `video.example.org`. A site that starts with `*.`
/// is any of its subdomains.
pub const EMBED_SITES: &str = "activity_link.embed_sites";

/// The settings of this plugin.
pub const SETTINGS: &[SettingDeclaration] = &[SettingDeclaration {
    key: EMBED_SITES,
    summary: "The sites a link may show inside the page, one per line; *.example.org is any subdomain",
    group: "links",
    kind: ValueKind::Text {
        max: 5_000,
        default: "",
    },
    levels: &[ScopeKind::Platform, ScopeKind::Campus],
    permission: SITES_MANAGE,
    restart_required: false,
}];
