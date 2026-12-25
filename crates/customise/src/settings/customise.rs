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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The kinds of menu, the page kind of the home and the widgets customisation declares.

use kampus_access::ScopeId;
use kampus_common::Result;
use kampus_module::{
    Grid, MenuKindDeclaration, PageKindDeclaration, ScopeKind, SettingDeclaration, ValueKind,
};

use kampus_settings::{Origin, Settings};

use crate::permissions::{LANGUAGE_MANAGE, LAYOUT_MANAGE, THEME_MANAGE};

/// The languages installed, by tag, separated by commas: only they are spoken and offered. The platform gives them to
/// every campus, and a campus may offer its own when the platform does not lock them.
pub const LANGUAGES: &str = "customise.languages";

/// The language a campus speaks to whoever has chosen none it has installed.
pub const DEFAULT_LANGUAGE: &str = "customise.default_language";

/// The time zone of a campus: where its days start for what is counted by days, and the one of whoever chose none.
pub const TIME_ZONE: &str = "customise.time_zone";

/// The sizes of page a list offers when it sets none of its own, separated by commas; All is added to lists short
/// enough for it.
pub const PAGE_SIZES: &str = "customise.page_sizes";

/// The name a campus goes by where it speaks for itself, as at the top of its mail.
pub const NAME: &str = "customise.name";

/// The name of a campus that sets none.
pub const PRODUCT: &str = "Kampus";

/// The sizes of page lists offer when they set none of their own.
pub const DEFAULT_PAGE_SIZES: &[u32] = &[12, 24, 48, 96];

/// The largest size of page a list may offer.
pub const LARGEST_PAGE_SIZE: u32 = 500;

/// The sizes of page a value of [`PAGE_SIZES`] offers: its whole numbers from 1 to [`LARGEST_PAGE_SIZE`], smallest
/// first and once each, or [`DEFAULT_PAGE_SIZES`] when none is.
#[must_use]
pub fn page_sizes(value: &serde_json::Value) -> Vec<u32> {
    let mut sizes: Vec<u32> = value
        .as_str()
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse::<u32>().ok())
        .filter(|size| (1..=LARGEST_PAGE_SIZE).contains(size))
        .collect();
    sizes.sort_unstable();
    sizes.dedup();
    if sizes.is_empty() {
        sizes = DEFAULT_PAGE_SIZES.to_vec();
    }
    sizes
}

/// The settings of customisation: the languages of the site, managed from their own page of the administration, and
/// the sizes of page of lists.
pub const SETTINGS: &[SettingDeclaration] = &[
    SettingDeclaration {
        key: NAME,
        summary: "The name of the campus, as its mail and its pages tell it",
        group: "page.theme",
        kind: ValueKind::Text {
            max: 80,
            default: PRODUCT,
        },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: THEME_MANAGE,
        restart_required: false,
    },
    SettingDeclaration {
        key: PAGE_SIZES,
        summary: "The sizes of page lists offer, separated by commas, when they set none of their own",
        group: "lists",
        kind: ValueKind::Text {
            max: 60,
            default: "12, 24, 48, 96",
        },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: LAYOUT_MANAGE,
        restart_required: false,
    },
    SettingDeclaration {
        key: LANGUAGES,
        summary: "The languages installed, separated by commas",
        group: "page.languages",
        kind: ValueKind::Text {
            max: 500,
            default: "en",
        },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: LANGUAGE_MANAGE,
        restart_required: false,
    },
    SettingDeclaration {
        key: DEFAULT_LANGUAGE,
        summary: "The language spoken to whoever has chosen none of the installed ones",
        group: "page.languages",
        kind: ValueKind::Text {
            max: 16,
            default: "en",
        },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: LANGUAGE_MANAGE,
        restart_required: false,
    },
    SettingDeclaration {
        key: TIME_ZONE,
        summary: "The time zone of the campus: when its days start, and the one of whoever has chosen none",
        group: "page.languages",
        kind: ValueKind::TimeZone { default: UTC },
        levels: &[ScopeKind::Platform, ScopeKind::Campus],
        permission: LANGUAGE_MANAGE,
        restart_required: false,
    },
];

/// The time zone of a campus that sets none.
const UTC: &str = "UTC";

/// The time zone of the campus a scope is in, UTC while nobody chose one.
///
/// # Errors
///
/// `not_found` for an unknown scope.
pub async fn time_zone(settings: &Settings, scope: ScopeId) -> Result<String> {
    Ok(chosen_time_zone(settings, scope)
        .await?
        .unwrap_or_else(|| UTC.to_owned()))
}

/// The time zone chosen for the campus a scope is in, there or for the whole platform; none while nobody chose one.
///
/// # Errors
///
/// `not_found` for an unknown scope.
pub async fn chosen_time_zone(settings: &Settings, scope: ScopeId) -> Result<Option<String>> {
    let zone = settings.resolve(TIME_ZONE, scope).await?;
    Ok(match zone.origin {
        Origin::Default => None,
        Origin::Scope { .. } => zone.value.as_str().map(str::to_owned),
    })
}

/// The page kind of the home of a site: what every person sees first, arranged with widgets per scope.
pub const DASHBOARD: &str = "customise.dashboard";

/// The page kinds of this module.
pub const PAGE_KINDS: &[PageKindDeclaration] = &[PageKindDeclaration {
    code: DASHBOARD,
    summary: "The home of the site",
    grid: Grid::STANDARD,
    personal: true,
}];

/// The kinds of menu of every site.
pub const MENU_KINDS: &[MenuKindDeclaration] = &[
    MenuKindDeclaration {
        code: "customise.main",
        summary: "The main navigation of the site",
    },
    MenuKindDeclaration {
        code: "customise.footer",
        summary: "The links at the foot of every page",
    },
];
