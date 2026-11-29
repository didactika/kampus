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

//! The catalogue of a campus, searched in the server. One connection reads the configuration and the saved searches,
//! where the actor sees hidden courses or changes them and where that is refused below, the tree of categories and
//! then every course that matches, its visibility, state and words filtered in the query with the categories, states
//! and languages asked for (all but one of them, which the facets count); facets are counted, choices filtered and
//! custom fields ordered in memory over those, and only the page is read whole.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use kampus_access::{Actor, Granting, ScopeId, ScopeKind};
use kampus_common::{Error, FieldError, Result};
use kampus_customise::settings::customise::{LARGEST_PAGE_SIZE, PAGE_SIZES, page_sizes};
use kampus_customise::{Field, FieldId, FieldType, FieldValueId, FieldValueView, FieldVisibility};
use kampus_settings::Settings;
use serde_json::{Value, json};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::saved_search::{label_in, named};
use super::{instant, visibility_of};
use crate::db::steps::STATES;
use crate::permissions::{COURSE_UPDATE, HIDDEN_VIEW};
use crate::settings::{CATALOGUE_SIZE, CATALOGUE_VIEW, DEFAULT_CATALOGUE_SIZE};
use crate::support::fold::{fold, pattern, words};
use crate::{
    Catalogue, CatalogueConfig, CatalogueEntry, CatalogueItem, CatalogueQuery, CategoryId, ConfiguredEntry,
    CourseId, CourseState, Courses, Facet, FacetKind, FacetValue, ItemCategory, Labelled, SavedSearch, sql,
};

/// The most courses one search resolves; a campus with more needs a search engine.
const MAX_MATCHES: i64 = 50_000;

/// Whether a course is shown now by its own setting, with `$2` the instant.
const OWN_SHOWN: &str = "(k.visibility = 'shown' or (k.visibility = 'scheduled' and (k.visible_from is null \
    or k.visible_from <= $2) and (k.visible_until is null or $2 < k.visible_until)))";

/// A category of the campus as the search sees it.
struct Node {
    /// The category.
    id: uuid::Uuid,
    /// Its parent.
    parent: Option<uuid::Uuid>,
    /// Its name.
    name: String,
    /// Its place among its siblings.
    sort_key: String,
    /// The categories from the top down to it.
    path: Vec<uuid::Uuid>,
    /// The folded texts of those categories.
    path_text: String,
    /// Whether it and every category above it are shown now.
    shown: bool,
    /// Whether the actor sees hidden courses in it.
    hidden: Reach,
    /// Whether the actor changes the courses in it, drafts included.
    update: Reach,
}

/// How far a permission reaches the courses of a category.
#[derive(Debug, Clone, Copy)]
struct Reach {
    /// Whether it holds there: the nearest scope above that allows it, unless a deeper one refuses it.
    holds: bool,
    /// Whether a scope from the top down to the category refuses it.
    refused_above: bool,
}

impl Reach {
    /// The reach of a permission at the end of a chain of scopes from the top.
    fn along(granting: &Granting, chain: &[ScopeId]) -> Self {
        Self {
            holds: granting.holds_along(chain),
            refused_above: granting.refused_along(chain),
        }
    }
}

/// The categories under the root, each found by its id.
struct Tree {
    /// The categories.
    nodes: Vec<Node>,
    /// The place of each in `nodes`, by id.
    index: HashMap<uuid::Uuid, usize>,
}

impl Tree {
    /// The tree of some categories.
    fn new(nodes: Vec<Node>) -> Self {
        let index = nodes.iter().enumerate().map(|(i, n)| (n.id, i)).collect();
        Self { nodes, index }
    }

    /// A category, by id.
    fn get(&self, id: &uuid::Uuid) -> Option<&Node> {
        self.index.get(id).and_then(|i| self.nodes.get(*i))
    }
}

/// A course that matches, as the search reads it before paging.
struct Match {
    /// The course.
    id: uuid::Uuid,
    /// Its scope.
    scope: uuid::Uuid,
    /// Its category.
    category: uuid::Uuid,
    /// Its state.
    state: String,
    /// The language it is forced to.
    language: Option<String>,
    /// Whether learners see it: it and every category above it are shown now.
    visible: bool,
}

/// What a facet or a filter narrows by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dimension {
    /// Categories, with their subcategories.
    Category,
    /// States.
    State,
    /// Languages.
    Language,
    /// A custom field.
    Field(FieldId),
}

/// The query as it applies: the explicit parameters over the saved search, over the settings.
struct Wanted {
    /// The folded words.
    words: Vec<String>,
    /// The categories.
    categories: BTreeSet<uuid::Uuid>,
    /// The states.
    states: BTreeSet<String>,
    /// The languages.
    languages: BTreeSet<String>,
    /// The values asked of each custom field.
    fields: BTreeMap<FieldId, BTreeSet<String>>,
    /// The order.
    sort: ConfiguredEntry,
    /// Whether it goes the other way.
    descending: bool,
    /// The size of page asked for, if any.
    size: Option<u32>,
    /// The layout of the saved search, if any.
    view: Option<String>,
}

/// A value a custom field orders by.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum SortValue {
    /// A number.
    Number(i64),
    /// A text or a date, folded.
    Text(String),
}

/// The values of the custom fields of the courses read, by course and field.
type Values = BTreeMap<(uuid::Uuid, FieldId), FieldValueView>;

/// The values a course has for a custom field, as filters and facets compare them.
fn codes_of(view: Option<&FieldValueView>, field: &Field) -> Vec<String> {
    match (view, field.field_type) {
        (Some(v), FieldType::Boolean) => v.display.as_bool().map(|b| b.to_string()).into_iter().collect(),
        (Some(v), _) => v.choices.clone(),
        (None, _) => Vec::new(),
    }
}

/// The value a course orders by for a custom field.
fn sort_value(view: Option<&FieldValueView>) -> Option<SortValue> {
    match &view?.display {
        Value::Number(n) => n.as_i64().map(SortValue::Number),
        Value::String(s) => Some(SortValue::Text(fold(s))),
        _ => None,
    }
}

/// Whether a custom field can narrow a catalogue: public, of one choice, several or yes and no.
fn narrows(field: &Field) -> bool {
    field.visibility == FieldVisibility::Public
        && matches!(
            field.field_type,
            FieldType::Choice | FieldType::Choices | FieldType::Boolean
        )
}

/// Whether a category is one of those asked for or below one of them; any is when none is asked for.
fn in_categories(node: &Node, asked: &BTreeSet<uuid::Uuid>) -> bool {
    asked.is_empty() || node.path.iter().any(|c| asked.contains(c))
}

/// The order by name, when no order the catalogue offers applies.
fn by_name() -> ConfiguredEntry {
    ConfiguredEntry {
        code: "name".to_owned(),
        label: "name".to_owned(),
        entry: CatalogueEntry {
            field: None,
            attribute: Some("name".to_owned()),
            descending: false,
        },
    }
}

/// The order a query asks for, the one of its saved search or the first offered, and its direction.
fn order_of(
    query: &CatalogueQuery,
    applied: Option<&SavedSearch>,
    sorts: &[ConfiguredEntry],
    problems: &mut Vec<FieldError>,
) -> (ConfiguredEntry, bool) {
    let first = || {
        sorts
            .first()
            .map_or_else(|| (by_name(), false), |e| (e.clone(), e.entry.descending))
    };
    if let Some(code) = &query.sort {
        if let Some(entry) = sorts.iter().find(|e| e.code == *code) {
            return (entry.clone(), entry.entry.descending);
        }
        problems.push(FieldError::new("sort", "one_of"));
        return first();
    }
    match applied.and_then(|s| s.sort.as_ref().map(|code| (code, s.descending))) {
        Some((code, descending)) => sorts
            .iter()
            .find(|e| e.code == *code)
            .map_or_else(first, |entry| (entry.clone(), descending)),
        None => first(),
    }
}

/// The query as it applies, the explicit parameters replacing those of the saved search.
fn wanted(
    query: &CatalogueQuery,
    applied: Option<&SavedSearch>,
    sorts: &[ConfiguredEntry],
    fields: &[Field],
) -> Result<Wanted> {
    let mut problems = Vec::new();
    let q = query
        .q
        .clone()
        .or_else(|| applied.map(|s| s.q.clone()))
        .unwrap_or_default();
    let categories: BTreeSet<uuid::Uuid> = if query.categories.is_empty() {
        applied.map_or_else(BTreeSet::new, |s| {
            s.categories.iter().map(CategoryId::as_uuid).collect()
        })
    } else {
        query.categories.iter().map(CategoryId::as_uuid).collect()
    };
    let states: BTreeSet<String> = if query.states.is_empty() {
        applied.map_or_else(BTreeSet::new, |s| {
            s.states.iter().map(|s| s.as_str().to_owned()).collect()
        })
    } else {
        query.states.iter().map(|s| s.as_str().to_owned()).collect()
    };
    let asked = if query.fields.is_empty() {
        applied.map_or_default(|s| s.fields.clone())
    } else {
        query.fields.clone()
    };
    let mut by_field = BTreeMap::new();
    for (code, values) in asked {
        match fields.iter().find(|f| f.code == code && narrows(f)) {
            Some(field) => {
                by_field.insert(field.id, values.into_iter().collect::<BTreeSet<_>>());
            }
            None => problems.push(FieldError::new(format!("field.{code}"), "field")),
        }
    }
    let (sort, descending) = order_of(query, applied, sorts, &mut problems);
    if !problems.is_empty() {
        return Err(Error::validation("courses.catalogue_query_invalid", problems));
    }
    Ok(Wanted {
        words: words(&q),
        categories,
        states,
        languages: query
            .languages
            .iter()
            .filter(|l| !l.is_empty())
            .cloned()
            .collect(),
        fields: by_field,
        sort,
        descending,
        size: query.size.or_else(|| applied.and_then(|s| s.size)),
        view: applied.and_then(|s| s.view.clone()),
    })
}

/// The SQL order of the own attributes; a custom field is ordered in memory over the order by name.
fn order_by(wanted: &Wanted, collate: &str) -> String {
    let direction = if wanted.descending { "desc" } else { "asc" };
    let newest = if wanted.descending { "asc" } else { "desc" };
    match wanted.sort.entry.attribute.as_deref() {
        Some("code") => format!("coalesce(k.code, k.short_name){collate} {direction}, k.id"),
        Some("starts") => format!("k.starts_at {direction} nulls last, k.full_name{collate}, k.id"),
        Some("newest") => format!("k.created_at {newest}, k.id"),
        _ if wanted.sort.entry.field.is_some() => format!("k.full_name{collate}, k.id"),
        _ => format!("k.full_name{collate} {direction}, k.id"),
    }
}

/// The value of an own attribute a card shows.
fn attribute_value(attribute: &str, item: &CatalogueItem) -> Value {
    match attribute {
        "code" => json!(item.code),
        "starts" => json!(item.starts_at),
        "ends" => json!(item.ends_at),
        "language" => json!(item.language_code),
        _ => Value::Null,
    }
}

/// The values of the category facet under a parent: the categories with courses of the result or asked for, in
/// their order, each with its subcategories.
fn category_values(
    children: &BTreeMap<Option<uuid::Uuid>, Vec<&Node>>,
    parent: Option<uuid::Uuid>,
    counts: &BTreeMap<uuid::Uuid, usize>,
    selected: &BTreeSet<uuid::Uuid>,
) -> Vec<FacetValue> {
    let Some(nodes) = children.get(&parent) else {
        return Vec::new();
    };
    nodes
        .iter()
        .filter_map(|node| {
            let count = counts.get(&node.id).copied().unwrap_or(0);
            let asked = selected.contains(&node.id) && (node.shown || node.hidden.holds);
            let below = category_values(children, Some(node.id), counts, selected);
            (count > 0 || asked || !below.is_empty()).then(|| FacetValue {
                code: node.id.to_string(),
                label: node.name.clone(),
                count,
                selected: selected.contains(&node.id),
                children: below,
            })
        })
        .collect()
}

/// A value of a facet counted from a tally.
fn counted(
    code: &str,
    label: &str,
    tally: &BTreeMap<String, usize>,
    selected: &BTreeSet<String>,
) -> Option<FacetValue> {
    let count = tally.get(code).copied().unwrap_or(0);
    let asked = selected.contains(code);
    (count > 0 || asked).then(|| FacetValue {
        code: code.to_owned(),
        label: label.to_owned(),
        count,
        selected: asked,
        children: Vec::new(),
    })
}

/// The labelled codes of some entries.
fn labelled(entries: &[ConfiguredEntry]) -> Vec<Labelled> {
    entries
        .iter()
        .map(|e| Labelled {
            code: e.code.clone(),
            label: e.label.clone(),
        })
        .collect()
}

/// What the courses that match are narrowed and counted by.
struct Narrowing<'a> {
    /// The query as it applies.
    wanted: &'a Wanted,
    /// The categories.
    tree: &'a Tree,
    /// The custom fields that apply.
    fields: &'a [Field],
    /// The values of the custom fields read.
    values: &'a Values,
}

impl Narrowing<'_> {
    /// A custom field that applies.
    fn field(&self, id: FieldId) -> Option<&Field> {
        self.fields.iter().find(|f| f.id == id)
    }

    /// The dimensions a course of the matches fails.
    fn fails(&self, m: &Match) -> Vec<Dimension> {
        let wanted = self.wanted;
        let mut failed = Vec::new();
        if !wanted.categories.is_empty()
            && !self
                .tree
                .get(&m.category)
                .is_some_and(|n| in_categories(n, &wanted.categories))
        {
            failed.push(Dimension::Category);
        }
        if !wanted.states.is_empty() && !wanted.states.contains(&m.state) {
            failed.push(Dimension::State);
        }
        if !wanted.languages.is_empty() && !m.language.as_ref().is_some_and(|l| wanted.languages.contains(l))
        {
            failed.push(Dimension::Language);
        }
        for (field, asked) in &wanted.fields {
            if asked.is_empty() {
                continue;
            }
            let has = self
                .field(*field)
                .map_or_else(Vec::new, |f| codes_of(self.values.get(&(m.id, *field)), f));
            if !has.iter().any(|c| asked.contains(c)) {
                failed.push(Dimension::Field(*field));
            }
        }
        failed
    }

    /// A facet counted over the courses that match every other facet.
    fn facet(
        &self,
        entry: &ConfiguredEntry,
        counted_in: &[&Match],
        root: Option<uuid::Uuid>,
    ) -> Option<Facet> {
        let wanted = self.wanted;
        let (kind, values) = if let Some(field) = entry.entry.field.and_then(|f| self.field(f)) {
            let mut tally: BTreeMap<String, usize> = BTreeMap::new();
            for m in counted_in {
                for code in codes_of(self.values.get(&(m.id, field.id)), field) {
                    *tally.entry(code).or_default() += 1;
                }
            }
            let asked = wanted.fields.get(&field.id).cloned().unwrap_or_default();
            let values: Vec<FacetValue> = if field.field_type == FieldType::Boolean {
                ["true", "false"]
                    .iter()
                    .filter_map(|b| counted(b, b, &tally, &asked))
                    .collect()
            } else {
                field
                    .choices
                    .iter()
                    .filter_map(|c| counted(&c.code, &c.label, &tally, &asked))
                    .collect()
            };
            (FacetKind::Field, values)
        } else {
            match entry.entry.attribute.as_deref()? {
                "category" => {
                    let mut tally: BTreeMap<uuid::Uuid, usize> = BTreeMap::new();
                    for m in counted_in {
                        for id in self.tree.get(&m.category).map_or_default(|n| n.path.as_slice()) {
                            *tally.entry(*id).or_default() += 1;
                        }
                    }
                    let mut children: BTreeMap<Option<uuid::Uuid>, Vec<&Node>> = BTreeMap::new();
                    for node in &self.tree.nodes {
                        children.entry(node.parent).or_default().push(node);
                    }
                    for list in children.values_mut() {
                        list.sort_by(|a, b| a.sort_key.as_bytes().cmp(b.sort_key.as_bytes()));
                    }
                    (
                        FacetKind::Category,
                        category_values(&children, root, &tally, &wanted.categories),
                    )
                }
                "state" => {
                    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
                    for m in counted_in {
                        *tally.entry(m.state.clone()).or_default() += 1;
                    }
                    let values = STATES
                        .iter()
                        .filter_map(|s| counted(s, s, &tally, &wanted.states))
                        .collect();
                    (FacetKind::State, values)
                }
                "language" => {
                    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
                    for language in counted_in.iter().filter_map(|m| m.language.as_ref()) {
                        *tally.entry(language.clone()).or_default() += 1;
                    }
                    let codes: BTreeSet<&String> = tally.keys().chain(wanted.languages.iter()).collect();
                    let values = codes
                        .into_iter()
                        .filter_map(|l| counted(l, l, &tally, &wanted.languages))
                        .collect();
                    (FacetKind::Language, values)
                }
                _ => return None,
            }
        };
        Some(Facet {
            code: entry.code.clone(),
            label: entry.label.clone(),
            kind,
            values,
        })
    }

    /// The dimension a facet narrows by.
    fn dimension(entry: &ConfiguredEntry) -> Option<Dimension> {
        match (entry.entry.field, entry.entry.attribute.as_deref()) {
            (Some(field), _) => Some(Dimension::Field(field)),
            (None, Some("category")) => Some(Dimension::Category),
            (None, Some("state")) => Some(Dimension::State),
            (None, Some("language")) => Some(Dimension::Language),
            _ => None,
        }
    }

    /// The courses that match every filter, ordered by a custom field when the query asks for one.
    fn ordered<'m>(&self, matches: &'m [Match], failures: &[Vec<Dimension>]) -> Vec<&'m Match> {
        let mut result: Vec<&Match> = matches
            .iter()
            .zip(failures)
            .filter(|(_, f)| f.is_empty())
            .map(|(m, _)| m)
            .collect();
        if let Some(field) = self.wanted.sort.entry.field {
            let descending = self.wanted.descending;
            result.sort_by(|a, b| {
                let x = sort_value(self.values.get(&(a.id, field)));
                let y = sort_value(self.values.get(&(b.id, field)));
                match (x, y) {
                    (Some(x), Some(y)) if descending => y.cmp(&x),
                    (Some(x), Some(y)) => x.cmp(&y),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                }
            });
        }
        result
    }
}

/// The settings a catalogue reads before it takes a connection.
struct Defaults {
    /// Its layout.
    view: String,
    /// Its size of page.
    size: u32,
    /// The sizes of page offered.
    sizes: Vec<u32>,
}

/// What a search found on its connection, before the page is cut.
struct Found {
    /// The custom fields that apply.
    fields: Vec<Field>,
    /// The configuration that applies.
    config: CatalogueConfig,
    /// The saved searches offered.
    searches: Vec<SavedSearch>,
    /// The saved search the query starts from, among them.
    applied: Option<usize>,
    /// The query as it applies.
    wanted: Wanted,
    /// Where the actor sees hidden courses and where that is refused.
    hidden: Granting,
    /// Where the actor changes courses and where that is refused.
    updating: Granting,
    /// The categories under the root.
    nodes: Tree,
    /// The courses that match the query's visibility, words and all but one of its categories, states and languages,
    /// in its order.
    matches: Vec<Match>,
    /// Whether more courses match than one search resolves, so that only the first of them were read.
    truncated: bool,
    /// The values of the custom fields facets, filters and orders need.
    values: Values,
    /// Those custom fields.
    needed: Vec<FieldId>,
}

/// A course of the page, before its row is read.
#[derive(Debug, Clone, Copy)]
struct Paged {
    /// The course.
    id: uuid::Uuid,
    /// Its scope.
    scope: uuid::Uuid,
    /// Its category.
    category: uuid::Uuid,
    /// Whether learners see it.
    visible: bool,
}

impl Found {
    /// The saved search the query starts from.
    fn applied(&self) -> Option<&SavedSearch> {
        self.applied.and_then(|i| self.searches.get(i))
    }

    /// The facets counted over the courses that match every other facet, and the courses that match every filter,
    /// in order.
    fn narrowed(&self, root: Option<uuid::Uuid>) -> (Vec<Facet>, Vec<Paged>) {
        let narrowing = Narrowing {
            wanted: &self.wanted,
            tree: &self.nodes,
            fields: &self.fields,
            values: &self.values,
        };
        let failures: Vec<Vec<Dimension>> = self.matches.iter().map(|m| narrowing.fails(m)).collect();
        let facets = self
            .config
            .facets
            .entries
            .iter()
            .filter_map(|entry| {
                let dimension = Narrowing::dimension(entry);
                let counted_in: Vec<&Match> = self
                    .matches
                    .iter()
                    .zip(&failures)
                    .filter(|(_, f)| f.is_empty() || (f.len() == 1 && dimension == f.first().copied()))
                    .map(|(m, _)| m)
                    .collect();
                narrowing.facet(entry, &counted_in, root)
            })
            .collect();
        let result = narrowing
            .ordered(&self.matches, &failures)
            .into_iter()
            .map(|m| Paged {
                id: m.id,
                scope: m.scope,
                category: m.category,
                visible: m.visible,
            })
            .collect();
        (facets, result)
    }

    /// The names of the categories from the top down to one.
    fn path_of(&self, category: uuid::Uuid) -> Vec<String> {
        self.nodes.get(&category).map_or_default(|n| {
            n.path
                .iter()
                .filter_map(|c| self.nodes.get(c).map(|p| p.name.clone()))
                .collect()
        })
    }

    /// Whether a course is to be checked once more for hidden courses and for changing it: whether the scopes from the
    /// top down to it pass through one where either is refused.
    fn in_doubt(&self, course: &Paged) -> (bool, bool) {
        let scope = ScopeId::from_uuid(course.scope);
        let node = self.nodes.get(&course.category);
        (
            node.is_none_or(|n| n.hidden.refused_above) || self.hidden.denied.contains(&scope),
            node.is_none_or(|n| n.update.refused_above) || self.updating.denied.contains(&scope),
        )
    }
}

/// The page of a result: every course when the size is 0, which only up to 500 may take.
fn page_of(result: Vec<Paged>, size: u32, page: u32, offered: bool) -> Result<Vec<Paged>> {
    let every = usize::try_from(LARGEST_PAGE_SIZE).unwrap_or(usize::MAX);
    if (size == 0 && result.len() > every) || (size != 0 && !offered) {
        return Err(Error::validation(
            "courses.catalogue_query_invalid",
            vec![FieldError::new("size", if size == 0 { "all" } else { "one_of" })],
        ));
    }
    if size == 0 {
        return Ok(result);
    }
    let length = usize::try_from(size).unwrap_or(usize::MAX);
    let skip = usize::try_from(page.saturating_sub(1))
        .unwrap_or(usize::MAX)
        .saturating_mul(length);
    Ok(result.into_iter().skip(skip).take(length).collect())
}

impl Courses {
    /// The catalogue of a campus, or of one of its categories with its subcategories, as the actor sees it: a page of
    /// the courses that match, with the facets counted over them, the fields of a card and the orders its campus or
    /// category configures, and the saved searches it offers.
    ///
    /// A course is in it when it and every category above it are shown now and it is published or archived; a hidden
    /// one only for who holds `courses.hidden.view` over it, and a draft or one scheduled for deletion only for who
    /// holds `courses.hidden.view` over it or may change it; both are marked hidden. When more courses match than
    /// one search resolves, the answer says it is truncated.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown campus, or a category unknown or that the actor does not see, `validation`
    /// (`courses.catalogue_query_invalid`) for an order the catalogue does not offer, a field that cannot narrow it,
    /// or a size of page it does not offer (0, every course, only up to 500).
    pub async fn catalogue(
        &self,
        actor: &Actor,
        campus: ScopeId,
        root: Option<CategoryId>,
        query: CatalogueQuery,
    ) -> Result<Catalogue> {
        let (scope, campus, root) = match root {
            Some(id) => {
                let category = self.category(id).await?;
                if !self.sees(actor, category.scope).await? {
                    return Err(Error::not_found("courses.category_not_found"));
                }
                (category.scope, category.campus, Some(category.id.as_uuid()))
            }
            None => (campus, campus, None),
        };
        let defaults = self.catalogue_defaults(scope).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let found = self
            .found_in(&mut conn, actor, (scope, campus, root), &query)
            .await?;
        let (facets, result) = found.narrowed(root);
        let total = result.len();
        let applied_size = found.applied().and_then(|s| s.size);
        let size = found.wanted.size.unwrap_or(defaults.size);
        let offered = size == defaults.size || defaults.sizes.contains(&size) || applied_size == Some(size);
        let page = query.page.unwrap_or(1);
        let paged = page_of(result, size, page, offered)?;
        let items = self.items_in(&mut conn, actor, &found, &paged).await?;
        drop(conn);
        let sorts = if found.config.sorts.entries.is_empty() {
            labelled(std::slice::from_ref(&found.wanted.sort))
        } else {
            labelled(&found.config.sorts.entries)
        };
        Ok(Catalogue {
            total,
            truncated: found.truncated,
            page: if size == 0 { 1 } else { page },
            size,
            view: found.wanted.view.clone().unwrap_or(defaults.view),
            sizes: defaults.sizes,
            sort: found.wanted.sort.code.clone(),
            sorts,
            facets,
            card: labelled(&found.config.card.entries),
            items,
            search: found.applied().map(|s| s.code.clone()),
            searches: found
                .searches
                .iter()
                .map(|s| Labelled {
                    code: s.code.clone(),
                    label: label_in(&s.labels, query.locale.as_deref()),
                })
                .collect(),
        })
    }

    /// Everything a search reads before the page: the configuration, the saved searches, the scopes where the actor
    /// sees hidden courses or changes them, the categories under the root, the courses that match and the values of
    /// their custom fields.
    async fn found_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        (scope, campus, root): (ScopeId, ScopeId, Option<uuid::Uuid>),
        query: &CatalogueQuery,
    ) -> Result<Found> {
        let kinds = self.access.kinds_in(conn, &[campus]).await?;
        if !matches!(kinds.first(), Some((_, ScopeKind::Campus))) {
            return Err(Error::not_found("access.scope_not_found"));
        }
        let path = self.access.path(conn, scope).await?;
        let fields = self.course_fields_in(conn, scope).await?;
        let config = self.resolved_config_in(conn, &path, &fields).await?;
        let stored = self.stored_searches_in(conn, &path).await?;
        let choices = self.field_choices_in(conn, &fields).await?;
        let searches: Vec<SavedSearch> = stored.into_iter().map(|s| named(s, &fields, &choices)).collect();
        let applied = query
            .search
            .as_ref()
            .and_then(|code| searches.iter().rposition(|s| s.code == *code));
        let wanted = wanted(
            query,
            applied.and_then(|i| searches.get(i)),
            &config.sorts.entries,
            &fields,
        )?;
        let hidden = self.access.granting_in(conn, actor, HIDDEN_VIEW, campus).await?;
        let updating = self
            .access
            .granting_in(conn, actor, COURSE_UPDATE, campus)
            .await?;
        let nodes = Tree::new(
            self.catalogue_tree_in(conn, campus, &hidden, &updating)
                .await?
                .into_iter()
                .filter(|n| root.is_none_or(|r| n.path.contains(&r)))
                .collect(),
        );
        let collate = self.collation_in(conn, query.locale.as_deref()).await?;
        let (matches, truncated) = self
            .matching_in(
                conn,
                campus,
                &nodes.nodes,
                (&hidden, &updating),
                &wanted,
                &collate,
            )
            .await?;
        let mut needed: BTreeSet<FieldId> = wanted.fields.keys().copied().collect();
        needed.extend(config.facets.entries.iter().filter_map(|e| e.entry.field));
        needed.extend(wanted.sort.entry.field);
        let needed: Vec<FieldId> = needed.into_iter().collect();
        let ids: Vec<uuid::Uuid> = matches.iter().map(|m| m.id).collect();
        let values = self.field_values_in(conn, &ids, &needed).await?;
        Ok(Found {
            fields,
            config,
            searches,
            applied,
            wanted,
            hidden,
            updating,
            nodes,
            matches,
            truncated,
            values,
            needed,
        })
    }

    /// The courses of a page, read whole with the values of their cards. A hidden one or a draft is checked once more
    /// only when the scopes from the top down to it pass through one where seeing or changing it is refused.
    async fn items_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        found: &Found,
        paged: &[Paged],
    ) -> Result<Vec<CatalogueItem>> {
        let ids: Vec<uuid::Uuid> = paged.iter().map(|p| p.id).collect();
        let card_fields: Vec<FieldId> = found
            .config
            .card
            .entries
            .iter()
            .filter_map(|e| e.entry.field)
            .filter(|f| !found.needed.contains(f))
            .collect();
        let card_values = self.field_values_in(conn, &ids, &card_fields).await?;
        let rows = self.page_rows_in(conn, &ids).await?;
        let mut items = Vec::with_capacity(paged.len());
        for course in paged {
            let Some(row) = rows.get(&course.id) else {
                continue;
            };
            let state: CourseState = row.get::<String, _>("state").parse()?;
            let draft = !matches!(state, CourseState::Published | CourseState::Archived);
            let scope = ScopeId::from_uuid(course.scope);
            let (hidden_doubt, update_doubt) = found.in_doubt(course);
            let kept = if draft {
                !(hidden_doubt || update_doubt)
                    || self.allows_in(conn, actor, HIDDEN_VIEW, scope).await?
                    || self.allows_in(conn, actor, COURSE_UPDATE, scope).await?
            } else {
                course.visible || !hidden_doubt || self.allows_in(conn, actor, HIDDEN_VIEW, scope).await?
            };
            if !kept {
                continue;
            }
            let mut item = CatalogueItem {
                id: CourseId::from_uuid(course.id),
                scope,
                short_name: row.get("short_name"),
                full_name: row.get("full_name"),
                code: row.get("code"),
                summary: row.get("summary"),
                starts_at: instant(row, "starts_at"),
                ends_at: instant(row, "ends_at"),
                state,
                language_code: row.get("language_code"),
                hidden: !course.visible || draft,
                category: ItemCategory {
                    id: CategoryId::from_uuid(course.category),
                    path: found.path_of(course.category),
                },
                fields: BTreeMap::new(),
            };
            for entry in &found.config.card.entries {
                let value = match (entry.entry.field, entry.entry.attribute.as_deref()) {
                    (Some(field), _) => found
                        .values
                        .get(&(course.id, field))
                        .or_else(|| card_values.get(&(course.id, field)))
                        .map_or(Value::Null, |v| v.display.clone()),
                    (None, Some(attribute)) => attribute_value(attribute, &item),
                    (None, None) => Value::Null,
                };
                item.fields.insert(entry.code.clone(), value);
            }
            items.push(item);
        }
        Ok(items)
    }

    /// The layout and sizes of page the settings give a catalogue, read before it takes a connection.
    async fn catalogue_defaults(&self, scope: ScopeId) -> Result<Defaults> {
        let settings = Settings::new(self.db.clone(), self.access.clone());
        let view = settings
            .resolve(CATALOGUE_VIEW, scope)
            .await?
            .value
            .as_str()
            .unwrap_or("grid")
            .to_owned();
        let size = settings
            .resolve(CATALOGUE_SIZE, scope)
            .await?
            .value
            .as_u64()
            .and_then(|s| u32::try_from(s).ok())
            .unwrap_or(DEFAULT_CATALOGUE_SIZE);
        let sizes = page_sizes(&settings.resolve(PAGE_SIZES, scope).await?.value);
        Ok(Defaults { view, size, sizes })
    }

    /// Whether a check on the caller's connection allows a permission in a scope.
    async fn allows_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scope: ScopeId,
    ) -> Result<bool> {
        Ok(self
            .access
            .check_in(conn, actor, permission, scope)
            .await?
            .allowed)
    }

    /// The categories of a campus with what the search needs of each: the path from the top, its texts, whether it is
    /// shown now, whether the actor sees hidden courses or changes courses in it (the nearest scope above that allows
    /// it, unless a deeper one refuses it) and whether a scope above refuses either.
    async fn catalogue_tree_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        hidden: &Granting,
        updating: &Granting,
    ) -> Result<Vec<Node>> {
        let rows = sqlx::query(sql(format!(
            "select id, scope_id, parent_id, name, sort_key, search_text, visibility, visible_from, visible_until
             from {} where campus_id = $1",
            self.table("category")
        )))
        .bind(campus.as_uuid())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let now = self.now();
        let by_id: HashMap<uuid::Uuid, &PgRow> = rows.iter().map(|r| (r.get("id"), r)).collect();
        let mut nodes = Vec::with_capacity(rows.len());
        for row in &rows {
            let mut chain = vec![row];
            while let Some(parent) = chain
                .last()
                .and_then(|r| r.get::<Option<uuid::Uuid>, _>("parent_id"))
                .and_then(|p| by_id.get(&p))
            {
                if chain.len() > rows.len() {
                    break;
                }
                chain.push(parent);
            }
            chain.reverse();
            let scopes: Vec<ScopeId> = chain
                .iter()
                .map(|r| ScopeId::from_uuid(r.get("scope_id")))
                .collect();
            nodes.push(Node {
                id: row.get("id"),
                parent: row.get("parent_id"),
                name: row.get("name"),
                sort_key: row.get("sort_key"),
                path: chain.iter().map(|r| r.get("id")).collect(),
                path_text: chain
                    .iter()
                    .map(|r| r.get::<String, _>("search_text"))
                    .collect::<Vec<_>>()
                    .join(" "),
                shown: chain.iter().all(|r| visibility_of(r).shown_at(now)),
                hidden: Reach::along(hidden, &scopes),
                update: Reach::along(updating, &scopes),
            });
        }
        Ok(nodes)
    }

    /// The courses of the categories given that match, in the order asked for, and whether there were more than one
    /// search resolves: those the actor sees, in a state the actor may see, with every word, and failing at most one
    /// of the categories, states and languages asked for, so that each of those facets is counted over the others.
    /// A published or archived course needs to be shown now or `courses.hidden.view` over it; a draft or one
    /// scheduled for deletion needs either permission. The scope of the course decides when either list names it,
    /// and its category otherwise.
    async fn matching_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        nodes: &[Node],
        (hidden, updating): (&Granting, &Granting),
        wanted: &Wanted,
        collate: &str,
    ) -> Result<(Vec<Match>, bool)> {
        let ids: Vec<uuid::Uuid> = nodes.iter().map(|n| n.id).collect();
        let texts: Vec<&str> = nodes.iter().map(|n| n.path_text.as_str()).collect();
        let shown: Vec<bool> = nodes.iter().map(|n| n.shown).collect();
        let may_hidden: Vec<bool> = nodes.iter().map(|n| n.hidden.holds).collect();
        let may_update: Vec<bool> = nodes.iter().map(|n| n.update.holds).collect();
        let in_category: Vec<bool> = nodes
            .iter()
            .map(|n| in_categories(n, &wanted.categories))
            .collect();
        let uuids =
            |scopes: &BTreeSet<ScopeId>| -> Vec<uuid::Uuid> { scopes.iter().map(ScopeId::as_uuid).collect() };
        let states: Vec<&str> = wanted.states.iter().map(String::as_str).collect();
        let languages: Vec<&str> = wanted.languages.iter().map(String::as_str).collect();
        let patterns: Vec<String> = wanted.words.iter().map(|w| pattern(w)).collect();
        let order = order_by(wanted, collate);
        let rows = sqlx::query(sql(format!(
            "select k.id, k.scope_id, k.category_id, k.state, k.language_code, a.visible
             from {course} k
             join unnest($3::uuid[], $4::text[], $5::boolean[], $6::boolean[], $7::boolean[], $8::boolean[])
                 as t(id, path_text, shown, may_hidden, may_update, in_category) on t.id = k.category_id
             cross join lateral (select t.shown and {OWN_SHOWN} as visible,
                 k.scope_id = any($9::uuid[]) or (t.may_hidden and k.scope_id <> all($10::uuid[])) as sees_hidden,
                 k.scope_id = any($11::uuid[]) or (t.may_update and k.scope_id <> all($12::uuid[])) as updates) a
             where k.campus_id = $1
                 and case when k.state in ('published', 'archived') then a.visible or a.sees_hidden
                     else a.sees_hidden or a.updates end
                 and (k.search_text || ' ' || t.path_text) like all($13::text[])
                 and (not t.in_category)::int
                     + (cardinality($14::text[]) > 0 and k.state <> all($14::text[]))::int
                     + (cardinality($15::text[]) > 0 and not coalesce(k.language_code = any($15::text[]), false))::int
                     <= 1
             order by {order} limit $16",
            course = self.table("course")
        )))
        .bind(campus.as_uuid())
        .bind(self.now().as_offset_date_time())
        .bind(&ids)
        .bind(&texts)
        .bind(&shown)
        .bind(&may_hidden)
        .bind(&may_update)
        .bind(&in_category)
        .bind(uuids(&hidden.allowed))
        .bind(uuids(&hidden.denied))
        .bind(uuids(&updating.allowed))
        .bind(uuids(&updating.denied))
        .bind(&patterns)
        .bind(&states)
        .bind(&languages)
        .bind(MAX_MATCHES + 1)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let most = usize::try_from(MAX_MATCHES).unwrap_or(usize::MAX);
        let truncated = rows.len() > most;
        Ok((
            rows.iter()
                .take(most)
                .map(|r| Match {
                    id: r.get("id"),
                    scope: r.get("scope_id"),
                    category: r.get("category_id"),
                    state: r.get("state"),
                    language: r.get("language_code"),
                    visible: r.get("visible"),
                })
                .collect(),
            truncated,
        ))
    }

    /// The values some courses have for some custom fields, in two queries: the links of this module, then the
    /// values customisation keeps.
    async fn field_values_in(
        &self,
        conn: &mut PgConnection,
        courses: &[uuid::Uuid],
        fields: &[FieldId],
    ) -> Result<Values> {
        let Some(customise) = &self.customise else {
            return Ok(BTreeMap::new());
        };
        if courses.is_empty() || fields.is_empty() {
            return Ok(BTreeMap::new());
        }
        let field_ids: Vec<uuid::Uuid> = fields.iter().map(FieldId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select course_id, field_value_id from {} where field_id = any($1) and course_id = any($2)",
            self.table("course_field")
        )))
        .bind(&field_ids)
        .bind(courses)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let owner: BTreeMap<uuid::Uuid, uuid::Uuid> = rows
            .iter()
            .map(|r| (r.get("field_value_id"), r.get("course_id")))
            .collect();
        let ids: Vec<FieldValueId> = owner.keys().copied().map(FieldValueId::from_uuid).collect();
        Ok(customise
            .values_in(conn, &ids)
            .await?
            .into_iter()
            .filter_map(|v| owner.get(&v.id.as_uuid()).map(|course| ((*course, v.field), v)))
            .collect())
    }

    /// The rows of the courses of a page, by id.
    async fn page_rows_in(
        &self,
        conn: &mut PgConnection,
        ids: &[uuid::Uuid],
    ) -> Result<BTreeMap<uuid::Uuid, PgRow>> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let rows = sqlx::query(sql(format!(
            "select id, short_name, full_name, code, summary, starts_at, ends_at, state, language_code from {}
             where id = any($1)",
            self.table("course")
        )))
        .bind(ids)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.into_iter().map(|r| (r.get("id"), r)).collect())
    }

    /// The collation names are ordered by in a language: the one of the language and its region, of the language,
    /// or the root one, among those of the database, read once; none when it has none of them.
    async fn collation_in(&self, conn: &mut PgConnection, locale: Option<&str>) -> Result<String> {
        if self.collations.get().is_none() {
            let names: Vec<String> =
                sqlx::query_scalar("select collname::text from pg_collation where collname like '%-x-icu'")
                    .fetch_all(&mut *conn)
                    .await
                    .map_err(kampus_db::classify)?;
            let _ = self.collations.set(names);
        }
        let known = self.collations.get().map_or_default(Vec::as_slice);
        let base = locale.map(|l| l.split('-').next().unwrap_or(l));
        let chosen = [locale, base, Some("und")]
            .into_iter()
            .flatten()
            .map(|l| format!("{l}-x-icu"))
            .find(|name| known.iter().any(|k| k == name))
            .filter(|name| {
                name.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            });
        Ok(chosen.map_or_default(|name| format!(" collate \"{name}\"")))
    }
}
