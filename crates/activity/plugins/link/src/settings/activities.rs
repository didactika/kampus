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

//! The type of activity this plugin offers, with what each link keeps.

use kampus_activity::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, ValueKind, feature,
};

use crate::service::address;

/// Where the address of a link is kept.
pub const ADDRESS: &str = "address";

/// Where how it opens is kept.
pub const OPENS: &str = "opens";

/// The type of this plugin.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Material,
    summary: "A link to another site",
    icon: "link",
    features: &[feature::COPY],
    settings: &[
        ActivitySetting {
            key: ADDRESS,
            kind: ValueKind::Text {
                max: 2_000,
                default: "",
            },
        },
        ActivitySetting {
            key: OPENS,
            kind: ValueKind::Choice {
                options: &["new_tab", "same_tab", "inside"],
                default: "new_tab",
            },
        },
        ActivitySetting {
            key: "about",
            kind: ValueKind::Content { max: 20_000 },
        },
    ],
    hooks: CourseModuleHooks {
        created: Some(address::check),
        updated: Some(address::check),
        ..CourseModuleHooks::NONE
    },
    ..ActivityTypeDeclaration::EMPTY
}];
