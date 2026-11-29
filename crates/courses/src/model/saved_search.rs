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

//! Saved searches: named queries of the catalogue that a campus or a category offers, which pages and widgets open by
//! their code.

use std::collections::BTreeMap;

use kampus_access::ScopeId;
use serde::{Deserialize, Serialize};

use crate::{CategoryId, CourseState};

kampus_common::define_id! {
    /// Identifies a saved search.
    pub struct SavedSearchId;
}

/// A saved search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct SavedSearch {
    /// The saved search.
    pub id: SavedSearchId,
    /// The campus or category it belongs to.
    pub scope: ScopeId,
    /// Its code, unique in its scope, which pages and widgets name it by.
    pub code: String,
    /// What it is called in each language, by language tag.
    pub labels: BTreeMap<String, String>,
    /// The text it searches.
    pub q: String,
    /// The categories it narrows to, each with its subcategories; those deleted since are gone.
    pub categories: Vec<CategoryId>,
    /// The choices of custom fields it narrows to, by field code; those deleted since are gone.
    pub fields: BTreeMap<String, Vec<String>>,
    /// The states it narrows to.
    pub states: Vec<CourseState>,
    /// The code of the order it uses, one the catalogue offers; the default when absent.
    pub sort: Option<String>,
    /// Whether that order goes the other way.
    pub descending: bool,
    /// How it lays courses out; as the catalogue when absent.
    pub view: Option<String>,
    /// Its size of page; as the catalogue when absent.
    pub size: Option<u32>,
    /// Its place among the saved searches of its scope.
    pub position: u32,
    /// The version, for `If-Match`.
    pub version: i32,
}

/// What a manager writes of a saved search.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
pub struct SavedSearchFields {
    /// Its code: lowercase letters, digits and `_`.
    pub code: String,
    /// What it is called in each language, at least one.
    pub labels: BTreeMap<String, String>,
    /// The text it searches.
    #[serde(default)]
    pub q: String,
    /// The categories it narrows to, of its campus and inside its category.
    #[serde(default)]
    pub categories: Vec<CategoryId>,
    /// The choices it narrows to, by the code of a public choice field of courses.
    #[serde(default)]
    pub fields: BTreeMap<String, Vec<String>>,
    /// The states it narrows to.
    #[serde(default)]
    pub states: Vec<CourseState>,
    /// The code of an order the catalogue offers.
    #[serde(default)]
    pub sort: Option<String>,
    /// Whether that order goes the other way.
    #[serde(default)]
    pub descending: bool,
    /// `grid` or `list`.
    #[serde(default)]
    pub view: Option<String>,
    /// A size of page from 1 to 500.
    #[serde(default)]
    pub size: Option<u32>,
}
