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

//! The catalogue of a campus as a client asks for it and reads it: the query, read from the parameters of the
//! address, and the answer, a page of courses with the facets, the fields of a card and the orders its campus or
//! category configures.

use std::collections::BTreeMap;

use kampus_access::ScopeId;
use kampus_common::{Error, FieldError, Result, Timestamp};
use serde::Serialize;

use crate::{CategoryId, CourseId, CourseState};

/// The longest text searched, in characters.
const MAX_SEARCH: usize = 500;

/// The most values of one parameter.
const MAX_VALUES: usize = 200;

/// What a client asks of a catalogue. What it leaves out comes from the saved search it names, and then from the
/// catalogue's settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogueQuery {
    /// The text searched: every word, ignoring case and accents, in the names, codes and summary of a course or the
    /// names of its categories.
    pub q: Option<String>,
    /// The categories, each with its subcategories.
    pub categories: Vec<CategoryId>,
    /// The states.
    pub states: Vec<CourseState>,
    /// The languages a course is given in.
    pub languages: Vec<String>,
    /// The choices of custom fields, by field code: any choice of a field, every field.
    pub fields: BTreeMap<String, Vec<String>>,
    /// The code of one of the orders the catalogue offers.
    pub sort: Option<String>,
    /// The page, from 1.
    pub page: Option<u32>,
    /// The size of page, 0 for every course.
    pub size: Option<u32>,
    /// The code of a saved search the query starts from.
    pub search: Option<String>,
    /// The language of the reader, which names are ordered and saved searches named in.
    pub locale: Option<String>,
}

impl CatalogueQuery {
    /// The query in the parameters of an address: `q`, `category`, `state` and `language` (repeated), `field.<code>`
    /// (repeated), `sort`, `page`, `size`, `search` and `locale`; others are left out.
    ///
    /// # Errors
    ///
    /// `validation` (`courses.catalogue_query_invalid`) naming every parameter that is not what it says.
    pub fn parse(pairs: &[(String, String)]) -> Result<Self> {
        let mut query = Self::default();
        let mut problems = Vec::new();
        let number = |name: &str, value: &str, problems: &mut Vec<FieldError>| {
            value.trim().parse::<u32>().ok().or_else(|| {
                problems.push(FieldError::new(name.to_owned(), "number"));
                None
            })
        };
        for (name, value) in pairs {
            match name.as_str() {
                "q" => {
                    if value.chars().count() > MAX_SEARCH {
                        problems.push(FieldError::new("q", "length"));
                    }
                    query.q = Some(value.clone());
                }
                "category" => match uuid::Uuid::parse_str(value.trim()) {
                    Ok(id) => query.categories.push(CategoryId::from_uuid(id)),
                    Err(_) => problems.push(FieldError::new("category", "uuid")),
                },
                "state" => match value.trim().parse::<CourseState>() {
                    Ok(state) => query.states.push(state),
                    Err(_) => problems.push(FieldError::new("state", "one_of")),
                },
                "language" => query.languages.push(value.trim().to_owned()),
                "sort" => query.sort = Some(value.trim().to_owned()),
                "page" => query.page = number("page", value, &mut problems),
                "size" => query.size = number("size", value, &mut problems),
                "search" => query.search = Some(value.trim().to_owned()).filter(|s| !s.is_empty()),
                "locale" => query.locale = Some(value.trim().to_owned()).filter(|s| !s.is_empty()),
                other => {
                    if let Some(code) = other.strip_prefix("field.") {
                        query
                            .fields
                            .entry(code.to_owned())
                            .or_default()
                            .push(value.trim().to_owned());
                    }
                }
            }
        }
        if query.page == Some(0) {
            problems.push(FieldError::new("page", "from_one"));
        }
        let too_many = query.categories.len() > MAX_VALUES
            || query.languages.len() > MAX_VALUES
            || query.fields.len() > MAX_VALUES
            || query.fields.values().any(|v| v.len() > MAX_VALUES);
        if too_many {
            problems.push(FieldError::new("query", "length"));
        }
        if problems.is_empty() {
            Ok(query)
        } else {
            Err(Error::validation("courses.catalogue_query_invalid", problems))
        }
    }
}

/// A code with what it says: a facet, an order or a field of a card. Own attributes are named by their code, which
/// the client says in the reader's language; custom fields by their name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Labelled {
    /// Its code: an attribute such as `name`, or `field.<code>` for a custom field.
    pub code: String,
    /// What it says.
    pub label: String,
}

/// What a facet counts by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FacetKind {
    /// The categories, as a tree.
    Category,
    /// The lifecycle states.
    State,
    /// The languages courses are given in.
    Language,
    /// The choices of a custom field, or yes and no for a boolean one.
    Field,
}

/// One value of a facet, with how many courses of the result have it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct FacetValue {
    /// The value, as the parameter of the facet takes it: the id of a category, a state, a language, the code of a
    /// choice, or `true` and `false`.
    pub code: String,
    /// What it says.
    pub label: String,
    /// How many courses have it, among those that match every other facet (a category counts its subcategories).
    pub count: usize,
    /// Whether the query asks for it.
    pub selected: bool,
    /// The subcategories of a category, in their order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<FacetValue>,
}

/// A facet of the catalogue: the values courses can be narrowed by, with their counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Facet {
    /// Its code, which is also its parameter: `category`, `state`, `language` or `field.<code>`.
    pub code: String,
    /// What it says.
    pub label: String,
    /// What it counts by.
    pub kind: FacetKind,
    /// Its values; those no course of the result has are left out unless asked for.
    pub values: Vec<FacetValue>,
}

/// The category a course is in, with the names from the top of its campus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ItemCategory {
    /// The category.
    pub id: CategoryId,
    /// The names of the categories from the top down to it.
    pub path: Vec<String>,
}

/// A course of a page of the catalogue.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct CatalogueItem {
    /// The course.
    pub id: CourseId,
    /// Its scope.
    pub scope: ScopeId,
    /// Its short name.
    pub short_name: String,
    /// Its full name.
    pub full_name: String,
    /// Its code.
    pub code: Option<String>,
    /// Its summary.
    pub summary: Option<String>,
    /// When it starts.
    pub starts_at: Option<Timestamp>,
    /// When it ends.
    pub ends_at: Option<Timestamp>,
    /// Its lifecycle state.
    pub state: CourseState,
    /// The language it is given in, when forced.
    pub language_code: Option<String>,
    /// Whether learners do not see it: it or a category above it is hidden now, or it is a draft or scheduled for
    /// deletion; only who may see it so gets it.
    pub hidden: bool,
    /// Its category.
    pub category: ItemCategory,
    /// What it shows for each field of the card, by the code of the field of the card; null when it has nothing.
    pub fields: BTreeMap<String, serde_json::Value>,
}

/// A page of the catalogue of a campus or a category.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Catalogue {
    /// How many courses match.
    pub total: usize,
    /// Whether more courses match than one search resolves (50 000): the total, the facets and the pages then cover
    /// only the first of them, and the query needs narrowing.
    pub truncated: bool,
    /// The page, from 1.
    pub page: u32,
    /// The size of page; 0 when every course is on it.
    pub size: u32,
    /// How the courses are laid out: `grid` or `list`.
    pub view: String,
    /// The sizes of page offered, smallest first; 0 (every course) is also taken when at most 500 match.
    pub sizes: Vec<u32>,
    /// The code of the order used.
    pub sort: String,
    /// The orders offered, the first the default.
    pub sorts: Vec<Labelled>,
    /// The facets, with counts over the courses that match.
    pub facets: Vec<Facet>,
    /// The fields of a card, in order.
    pub card: Vec<Labelled>,
    /// The courses of the page, in order.
    pub items: Vec<CatalogueItem>,
    /// The code of the saved search the page started from, when it exists.
    pub search: Option<String>,
    /// The saved searches offered, from the campus down.
    pub searches: Vec<Labelled>,
}
