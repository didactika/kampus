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

//! Customisation of Kampus: what a campus changes without code, kept as data per scope and resolved from
//! the nearest scope up, with locks: the words of the domain, feature flags, and typed custom fields of the
//! entities modules declare.

pub mod db;
pub mod events;
pub mod http;
pub mod jobs;
pub mod model;
pub mod module;
pub mod observers;
pub mod permissions;
pub mod ports;
pub mod privacy;
pub mod service;
pub mod settings;

use kampus_access::Access;
use kampus_db::Database;
use kampus_module::{Modules, RuleActionDeclaration};

pub use model::layout::{
    AvailableWidget, Layout, Menu, MenuItem, PageGrid, Placement, Resize, RowHeight, Size, SizeBand,
    WidgetSizes,
};
pub use model::package::{
    Difference, Exported, Import, ImportId, NotApplicable, Package, PackageField, PackageFile, PackageFlag,
    PackageKind, PackageLayout, PackageMenu, PackageTerm, PackageTheme,
};
pub use model::rule::{Comparison, Condition, Operator, Rule, RuleAction, RuleId, RuleRun, RuleSpec};
pub use model::template::{
    AudienceLabel, AudienceSpec, NewTemplate, Reach, RoleAudience, Template, TemplateAudiences, TemplateId,
    TemplateSummary,
};
pub use model::theme::Theme;
pub use model::value::{ChoiceId, FieldChoice, FieldValueView};
pub use model::{
    Choice, Field, FieldEntry, FieldId, FieldSpec, FieldType, FieldValueId, FieldVisibility, Flag, Origin,
    Term, Wording,
};
pub use module::MODULE;
pub use ports::audiences::{AudienceGroups, AudienceView, Audiences, NoAudiences};
pub use ports::owners::{NoOwners, ScopeOwners};
pub use service::brand::{BrandAsset, BrandKind};
pub use service::vocabulary::{
    FieldKindInfo, RuleActionInfo, RuleActionParameter, RuleTrigger, RuleVocabulary,
};

/// The customisation of an installation.
#[derive(Debug, Clone)]
pub struct Customise {
    /// The database of the installation.
    db: Database,
    /// Access, for the scope tree and the checks.
    access: Access,
    /// The modules of the campus, for the actions of rules.
    modules: Modules,
    /// Files, for the logo and the mark of a scope; without it there are none.
    files: Option<kampus_files::Files>,
    /// Who owns the scopes of people, for their personal pages.
    owners: std::sync::Arc<dyn ScopeOwners>,
    /// The audiences of page templates that other modules keep.
    audiences: std::sync::Arc<dyn Audiences>,
}

impl Customise {
    /// The customisation of an installation, whose rules run no action until it knows the modules.
    #[must_use]
    pub fn new(db: Database, access: Access) -> Self {
        Self {
            db,
            access,
            modules: Modules::default(),
            files: None,
            owners: std::sync::Arc::new(NoOwners),
            audiences: std::sync::Arc::new(NoAudiences),
        }
    }

    /// The customisation with the modules of the build, whose actions rules run.
    #[must_use]
    pub fn with_modules(self, modules: impl Into<Modules>) -> Self {
        Self {
            modules: modules.into(),
            ..self
        }
    }

    /// The customisation that keeps the logo and the mark of scopes as files.
    #[must_use]
    pub fn with_files(self, files: kampus_files::Files) -> Self {
        Self {
            files: Some(files),
            ..self
        }
    }

    /// The customisation that knows who owns the scopes of people, so each arranges their personal pages.
    #[must_use]
    pub fn with_owners(self, owners: std::sync::Arc<dyn ScopeOwners>) -> Self {
        Self { owners, ..self }
    }

    /// The customisation whose page templates reach the groups other modules keep.
    #[must_use]
    pub fn with_audiences(self, audiences: std::sync::Arc<dyn Audiences>) -> Self {
        Self { audiences, ..self }
    }

    /// Whether a kind of page of the build is arranged by each person for themselves.
    fn personal(&self, page_kind: &str) -> bool {
        self.modules
            .iter()
            .flat_map(|m| m.page_kinds.iter())
            .any(|p| p.code == page_kind && p.personal)
    }

    /// The rule action a module of the build declares with a code.
    fn rule_action(&self, code: &str) -> Option<&'static RuleActionDeclaration> {
        self.modules
            .iter()
            .flat_map(|m| m.rule_actions.iter())
            .find(|a| a.code == code)
    }

    /// The quoted name of a table of this module.
    fn table(&self, name: &str) -> String {
        format!("{}.\"{name}\"", self.db.prefix().schema(module::NAME))
    }
}

/// Wraps SQL built by this module as audited: only quoted, prefixed table names are interpolated, and
/// every value is bound.
fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}
