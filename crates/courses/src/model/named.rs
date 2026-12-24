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

//! A course or a category told by its name, for whoever only knows its scope.

use kampus_access::ScopeId;
use serde::Serialize;

use super::{CategoryId, CourseId};

/// A course or a category, by its scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Named {
    /// Its scope.
    pub scope: ScopeId,
    /// The course, for a course.
    pub course: Option<CourseId>,
    /// The category, for a category.
    pub category: Option<CategoryId>,
    /// Its name: the full name of a course, the name of a category.
    pub name: String,
}

/// Where a scope is: itself or the nearest course or category above it, such as the course of an activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Whereabouts {
    /// The scope that was asked for.
    pub scope: ScopeId,
    /// The course it is in, for one inside a course.
    pub course: Option<CourseId>,
    /// The category it is in, for one outside every course.
    pub category: Option<CategoryId>,
    /// The name of that course or category.
    pub name: String,
}

/// The course or the category of a scope, as a page names where somebody is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct NamedPlace {
    /// The course or the category.
    #[serde(flatten)]
    pub named: Named,
    /// Whether the caller sees it; false only for whoever looks at it as a role that does not.
    pub seen: bool,
    /// Whether the caller is let into it, which for a category is seeing it.
    pub enters: bool,
}
