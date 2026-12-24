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
// @package   kampus-activity-label
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The label as a type of activity.

use kampus_activity::{ActivityKind, ActivitySetting, ActivityTypeDeclaration, ValueKind, feature};

/// The type this plugin adds. What it shows in the content of the course is its first setting with content.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Material,
    summary: "A text among the activities of a course",
    icon: "text_fields",
    features: &[feature::COPY, feature::INLINE],
    settings: &[ActivitySetting {
        key: "content",
        kind: ValueKind::Content { max: 20_000 },
    }],
    ..ActivityTypeDeclaration::EMPTY
}];
