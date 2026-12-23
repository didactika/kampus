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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The audiences of page templates that courses and users keep, which customisation asks for through its port.
//! Customisation is built before them, so the adapter is bound to them once they exist; every copy of customisation
//! shares the binding, and until it is bound the adapter answers as no groups.

use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use kampus_access::{Access, Actor, PrincipalId, ScopeId};
use kampus_common::{Error, FieldError, Result};
use kampus_courses::Courses;
use kampus_customise::{AudienceGroups, AudienceView, Audiences, NoAudiences, TemplateId};
use kampus_users::Users;
use sqlx::PgConnection;

/// The audiences in course groups, group sets and system groups.
#[derive(Clone)]
pub struct GroupAudiences {
    /// Access, to check that the groups lie in the owner of a template.
    access: Access,
    /// Users and courses, once they are built.
    bound: Arc<OnceLock<(Users, Courses)>>,
}

impl std::fmt::Debug for GroupAudiences {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupAudiences")
            .field("bound", &self.bound.get().is_some())
            .finish_non_exhaustive()
    }
}

impl GroupAudiences {
    /// The adapter, not yet bound.
    #[must_use]
    pub fn new(access: Access) -> Self {
        Self {
            access,
            bound: Arc::new(OnceLock::new()),
        }
    }

    /// Binds the adapter, and every copy of it, to users and courses; a second binding is ignored.
    pub fn bind(&self, users: Users, courses: Courses) {
        let _ = self.bound.set((users, courses));
    }

    /// Whether it is bound.
    #[must_use]
    pub fn is_bound(&self) -> bool {
        self.bound.get().is_some()
    }
}

#[async_trait]
impl Audiences for GroupAudiences {
    async fn enters(&self, reader: &Actor, scope: ScopeId) -> Result<bool> {
        match self.bound.get() {
            Some((_, courses)) => courses.enters(reader, scope).await,
            None => NoAudiences.enters(reader, scope).await,
        }
    }

    async fn reaching_in(
        &self,
        conn: &mut PgConnection,
        person: PrincipalId,
        templates: &[TemplateId],
    ) -> Result<Vec<TemplateId>> {
        let Some((users, courses)) = self.bound.get() else {
            return NoAudiences.reaching_in(conn, person, templates).await;
        };
        let ids: Vec<uuid::Uuid> = templates.iter().map(TemplateId::as_uuid).collect();
        let mut found = courses.template_reaching_in(conn, person, &ids).await?;
        found.extend(users.template_reaching_in(conn, person, &ids).await?);
        found.sort_unstable();
        found.dedup();
        Ok(found.into_iter().map(TemplateId::from_uuid).collect())
    }

    async fn set_groups_in(
        &self,
        conn: &mut PgConnection,
        template: TemplateId,
        owner: ScopeId,
        groups: &AudienceGroups,
    ) -> Result<()> {
        let Some((users, courses)) = self.bound.get() else {
            return NoAudiences.set_groups_in(conn, template, owner, groups).await;
        };
        let mut scopes = courses
            .set_template_groups_in(conn, template.as_uuid(), &groups.groups, &groups.group_sets)
            .await?;
        scopes.extend(
            users
                .set_template_groups_in(conn, template.as_uuid(), &groups.system_groups)
                .await?,
        );
        if self.access.within_in(conn, owner, &scopes).await? {
            Ok(())
        } else {
            Err(Error::validation(
                "customise.audience_outside",
                vec![FieldError::new("audiences", "scope")],
            ))
        }
    }

    async fn describe_in(
        &self,
        conn: &mut PgConnection,
        template: TemplateId,
        accounts: &[PrincipalId],
        places: &[ScopeId],
    ) -> Result<AudienceView> {
        let Some((users, courses)) = self.bound.get() else {
            return NoAudiences.describe_in(conn, template, accounts, places).await;
        };
        let (groups, group_sets) = courses.template_groups_in(conn, template.as_uuid()).await?;
        let named = courses.place_labels_in(conn, places).await?;
        let places = places
            .iter()
            .map(|p| {
                named
                    .iter()
                    .find(|n| n.id == p.as_uuid())
                    .cloned()
                    .unwrap_or_else(|| kampus_customise::AudienceLabel {
                        id: p.as_uuid(),
                        label: String::new(),
                        detail: None,
                    })
            })
            .collect();
        Ok(AudienceView {
            accounts: users.labels_in(conn, accounts).await?,
            places,
            groups,
            group_sets,
            system_groups: users.template_groups_in(conn, template.as_uuid()).await?,
        })
    }

    async fn people_in(
        &self,
        conn: &mut PgConnection,
        template: TemplateId,
        after: Option<PrincipalId>,
        limit: u32,
    ) -> Result<Vec<PrincipalId>> {
        let Some((users, courses)) = self.bound.get() else {
            return NoAudiences.people_in(conn, template, after, limit).await;
        };
        let mut people = courses
            .template_people_in(conn, template.as_uuid(), after, limit)
            .await?;
        people.extend(
            users
                .template_people_in(conn, template.as_uuid(), after, limit)
                .await?,
        );
        people.sort_unstable();
        people.dedup();
        people.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        Ok(people)
    }
}
