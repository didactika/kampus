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

//! What customisation asks the modules that own what its scopes stand for: the audiences of page templates in course
//! groups and system groups, on its own connection, and whether someone sees the page of a scope.

use async_trait::async_trait;
use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, FieldError, Result};
use sqlx::PgConnection;

use crate::{AudienceLabel, TemplateId};

/// The audiences of a template that other modules keep, by the ids of their targets.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudienceGroups {
    /// Course groups.
    pub groups: Vec<uuid::Uuid>,
    /// Group sets.
    pub group_sets: Vec<uuid::Uuid>,
    /// System groups.
    pub system_groups: Vec<uuid::Uuid>,
}

impl AudienceGroups {
    /// Whether it names no target.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty() && self.group_sets.is_empty() && self.system_groups.is_empty()
    }
}

/// The audiences of a template with their names, for its editor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudienceView {
    /// The accounts picked, named.
    pub accounts: Vec<AudienceLabel>,
    /// The places, named.
    pub places: Vec<AudienceLabel>,
    /// The course groups, with their course.
    pub groups: Vec<AudienceLabel>,
    /// The group sets, with their course.
    pub group_sets: Vec<AudienceLabel>,
    /// The system groups.
    pub system_groups: Vec<AudienceLabel>,
}

/// The audiences other modules keep for page templates.
#[async_trait]
pub trait Audiences: Send + Sync + std::fmt::Debug {
    /// Whether someone may read the pages of what a scope stands for, such as a course they are not let into; they may
    /// unless the module that owns it says otherwise.
    async fn enters(&self, _reader: &Actor, _scope: ScopeId) -> Result<bool> {
        Ok(true)
    }

    /// Among some templates, those whose groups hold a person.
    async fn reaching_in(
        &self,
        conn: &mut PgConnection,
        person: PrincipalId,
        templates: &[TemplateId],
    ) -> Result<Vec<TemplateId>>;

    /// Replaces the groups a template reaches, each of which must exist and lie in the owner of the template.
    async fn set_groups_in(
        &self,
        conn: &mut PgConnection,
        template: TemplateId,
        owner: ScopeId,
        groups: &AudienceGroups,
    ) -> Result<()>;

    /// The audiences of a template with their names: its groups, and the accounts and places customisation keeps.
    async fn describe_in(
        &self,
        conn: &mut PgConnection,
        template: TemplateId,
        accounts: &[PrincipalId],
        places: &[ScopeId],
    ) -> Result<AudienceView>;

    /// The people the groups of a template hold, in order of id after `after`, at most `limit` of them.
    async fn people_in(
        &self,
        conn: &mut PgConnection,
        template: TemplateId,
        after: Option<PrincipalId>,
        limit: u32,
    ) -> Result<Vec<PrincipalId>>;
}

/// No module keeps groups: templates reach no group, and naming one is refused.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoAudiences;

#[async_trait]
impl Audiences for NoAudiences {
    async fn reaching_in(
        &self,
        _conn: &mut PgConnection,
        _person: PrincipalId,
        _templates: &[TemplateId],
    ) -> Result<Vec<TemplateId>> {
        Ok(Vec::new())
    }

    async fn set_groups_in(
        &self,
        _conn: &mut PgConnection,
        _template: TemplateId,
        _owner: ScopeId,
        groups: &AudienceGroups,
    ) -> Result<()> {
        if groups.is_empty() {
            Ok(())
        } else {
            Err(Error::validation(
                "customise.audience_kind",
                vec![FieldError::new("groups", "one_of")],
            ))
        }
    }

    async fn describe_in(
        &self,
        _conn: &mut PgConnection,
        _template: TemplateId,
        accounts: &[PrincipalId],
        places: &[ScopeId],
    ) -> Result<AudienceView> {
        let unnamed = |id: uuid::Uuid| AudienceLabel {
            id,
            label: String::new(),
            detail: None,
        };
        Ok(AudienceView {
            accounts: accounts.iter().map(|a| unnamed(a.as_uuid())).collect(),
            places: places.iter().map(|p| unnamed(p.as_uuid())).collect(),
            ..AudienceView::default()
        })
    }

    async fn people_in(
        &self,
        _conn: &mut PgConnection,
        _template: TemplateId,
        _after: Option<PrincipalId>,
        _limit: u32,
    ) -> Result<Vec<PrincipalId>> {
        Ok(Vec::new())
    }
}
