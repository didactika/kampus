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

//! Page templates: named arrangements of a page kind that a scope gathering others gives to an audience instead of its
//! own layout, and the audiences they reach.

use std::collections::BTreeMap;

use kampus_access::{PrincipalId, RoleId, ScopeId};
use serde::{Deserialize, Serialize};

kampus_common::define_id! {
    /// Identifies a page template.
    pub struct TemplateId;
}

/// A page template as listed: without its audiences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct TemplateSummary {
    /// Its id.
    pub id: TemplateId,
    /// The scope that owns it and gives it to its audience.
    pub scope: ScopeId,
    /// The page kind it arranges.
    pub page_kind: String,
    /// Its code, unique among the templates of the page kind of its scope.
    pub code: String,
    /// Its name in each language, by language tag.
    pub labels: BTreeMap<String, String>,
    /// Its place in the order of the templates of the page kind of its scope: the first that reaches someone wins.
    pub position: u32,
    /// Whether it locks its arrangement over the own arrangements of the scopes below its owner.
    pub locked: bool,
    /// Whether it belongs to a scope above the one it is listed for, which only reads it.
    pub inherited: bool,
    /// Its version, which a change names.
    pub version: i32,
}

/// A page template with its audiences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Template {
    /// What it is.
    #[serde(flatten)]
    pub summary: TemplateSummary,
    /// Whom or what it reaches.
    pub audiences: TemplateAudiences,
}

/// Whom or what a template reaches, as the editor shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct TemplateAudiences {
    /// Accounts picked one by one.
    pub accounts: Vec<AudienceLabel>,
    /// Holders now of a role in a scope or below it.
    pub roles: Vec<RoleAudience>,
    /// Places: categories or courses; for a personal page the people with a role there, otherwise the pages there.
    pub places: Vec<AudienceLabel>,
    /// Course groups.
    pub groups: Vec<AudienceLabel>,
    /// Group sets, whose groups it reaches.
    pub group_sets: Vec<AudienceLabel>,
    /// System groups.
    pub system_groups: Vec<AudienceLabel>,
}

/// A target of an audience with what names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AudienceLabel {
    /// Its id.
    pub id: uuid::Uuid,
    /// Its name; empty when no module names it.
    pub label: String,
    /// What it belongs to, such as the course of a group.
    #[serde(default)]
    pub detail: Option<String>,
}

/// The holders of a role in a scope or below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RoleAudience {
    /// The role.
    pub role: RoleId,
    /// The scope it is held in or below; the owner of the template when absent.
    #[serde(default)]
    pub within: Option<ScopeId>,
}

/// The whole audience a template is given, which replaces the one it had.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
pub struct AudienceSpec {
    /// Accounts picked one by one.
    #[serde(default)]
    pub accounts: Vec<PrincipalId>,
    /// Holders of roles.
    #[serde(default)]
    pub roles: Vec<RoleAudience>,
    /// Categories or courses.
    #[serde(default)]
    pub places: Vec<ScopeId>,
    /// Course groups.
    #[serde(default)]
    pub groups: Vec<uuid::Uuid>,
    /// Group sets.
    #[serde(default)]
    pub group_sets: Vec<uuid::Uuid>,
    /// System groups.
    #[serde(default)]
    pub system_groups: Vec<uuid::Uuid>,
}

/// A template to create.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
pub struct NewTemplate {
    /// The page kind it arranges.
    pub page_kind: String,
    /// Its code.
    pub code: String,
    /// Its name in each language, by language tag; at least one.
    pub labels: BTreeMap<String, String>,
    /// A scope whose page, as it resolves for the creator, it starts as; empty when absent.
    #[serde(default)]
    pub from: Option<ScopeId>,
    /// Whether it locks its arrangement over the own arrangements below its owner.
    #[serde(default)]
    pub locked: bool,
}

/// How far a template reaches, counted before it is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Reach {
    /// The people, or the pages, it reaches.
    pub reached: u64,
    /// How many of them have an arrangement of their own, which applying it discards.
    pub own: u64,
}
