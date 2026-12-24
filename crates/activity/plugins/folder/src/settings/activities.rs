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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The folder as a type of activity.

use kampus_activity::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, ValueKind, feature,
};

use crate::service::life::{self, KEPT};

/// Whether its folders come open.
pub const EXPANDED: &str = "expanded";

/// Whether it is offered whole in one file.
pub const ARCHIVE: &str = "archive";

/// The type this plugin adds.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Material,
    summary: "Files kept together in folders",
    icon: "folder",
    features: &[feature::COPY],
    settings: &[
        ActivitySetting {
            key: "about",
            kind: ValueKind::Content { max: 20_000 },
        },
        ActivitySetting {
            key: EXPANDED,
            kind: ValueKind::Boolean { default: true },
        },
        ActivitySetting {
            key: ARCHIVE,
            kind: ValueKind::Boolean { default: true },
        },
    ],
    hooks: CourseModuleHooks {
        copied: Some(|copy| KEPT.copied(copy)),
        export: Some(|export| KEPT.export(export)),
        import: Some(life::import),
        ..CourseModuleHooks::NONE
    },
    ..ActivityTypeDeclaration::EMPTY
}];
