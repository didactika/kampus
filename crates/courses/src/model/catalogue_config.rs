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

//! The configuration of a catalogue: the facets, the fields of a card and the orders a campus or a category offers,
//! each list replacing the one of the scopes above it.

use kampus_access::ScopeId;
use kampus_customise::FieldId;
use serde::{Deserialize, Serialize};

/// An entry of a list of a catalogue: a public custom field of courses or an own attribute of a course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CatalogueEntry {
    /// The custom field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<FieldId>,
    /// The attribute: `category`, `state` or `language` as facets; `code`, `starts`, `ends` or `language` on a card;
    /// `name`, `code`, `starts` or `newest` as orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<String>,
    /// For an order, whether it goes the other way: Z to A, latest first, oldest first.
    #[serde(default)]
    pub descending: bool,
}

/// The lists a scope sets for its catalogue; a list left empty is the one of the scopes above.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
pub struct CatalogueConfigFields {
    /// The facets, in order.
    #[serde(default)]
    pub facets: Vec<CatalogueEntry>,
    /// The fields of a card, in order.
    #[serde(default)]
    pub card: Vec<CatalogueEntry>,
    /// The orders, the first the default.
    #[serde(default)]
    pub sorts: Vec<CatalogueEntry>,
}

/// An entry of a list as the catalogue uses it, with its code and what it says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ConfiguredEntry {
    /// Its code: the attribute, or `field.<code>`.
    pub code: String,
    /// What it says: the code of an attribute, the name of a field.
    pub label: String,
    /// The entry.
    #[serde(flatten)]
    pub entry: CatalogueEntry,
}

/// A list of a catalogue and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ConfiguredList {
    /// The entries, in order.
    pub entries: Vec<ConfiguredEntry>,
    /// The scope that sets it; absent when no scope does and the default applies.
    pub from: Option<ScopeId>,
}

/// The configuration of a catalogue as it applies in a campus or a category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct CatalogueConfig {
    /// The facets.
    pub facets: ConfiguredList,
    /// The fields of a card.
    pub card: ConfiguredList,
    /// The orders, the first the default.
    pub sorts: ConfiguredList,
}
