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

//! Which rows a page is laid out from along its path: the layout each scope sets, except where a page template of
//! that scope reaches the person or the page and stands in for it; among them the highest that locks wins, or else
//! the nearest.

use std::collections::{BTreeMap, BTreeSet};

use kampus_access::{PathScope, PrincipalId, RoleId, ScopeId, ScopeKind};
use kampus_common::Result;
use sqlx::{PgConnection, Row};

use crate::{Customise, Origin, TemplateId, sql};

/// A row a page may be laid out from.
#[derive(Debug, Clone, Copy)]
pub(super) struct Effective {
    /// The layout.
    pub(super) layout: uuid::Uuid,
    /// How far above the page its scope is.
    pub(super) depth: i32,
    /// The scope it is set in, or that owns the template.
    pub(super) scope: ScopeId,
    /// The template, when it is the body of one.
    pub(super) template: Option<TemplateId>,
    /// Whether it locks the whole page for the scopes below.
    pub(super) locked: bool,
}

/// A layout set along the path, or the body of a template that may stand in for one.
#[derive(Debug, Clone)]
struct Candidate {
    /// The row it would be.
    row: Effective,
    /// Whether some of its widgets are locked.
    holds: bool,
    /// Its place in the order of the templates of its owner.
    position: i32,
    /// When it was created, which breaks ties.
    created_at: time::OffsetDateTime,
    /// The roles it reaches, each within a scope.
    roles: Vec<(RoleId, ScopeId)>,
    /// The places it reaches.
    places: Vec<ScopeId>,
}

/// How a page resolves: its path, the rows that apply at each scope of it, and the person whose page it is.
#[derive(Debug, Clone)]
pub(super) struct Resolution {
    /// The scopes from the page up to the root.
    pub(super) path: Vec<PathScope>,
    /// At most one row for each scope of the path, nearest first.
    pub(super) rows: Vec<Effective>,
    /// The person a personal page belongs to.
    pub(super) person: Option<PrincipalId>,
}

impl Resolution {
    /// The row that applies: the highest one that locks the whole page, or else the nearest.
    pub(super) fn chosen(&self) -> Option<Effective> {
        self.rows
            .iter()
            .filter(|r| r.locked)
            .max_by_key(|r| r.depth)
            .or_else(|| self.rows.iter().min_by_key(|r| r.depth))
            .copied()
    }

    /// Where the page comes from.
    pub(super) fn origin(&self) -> Origin {
        match self.chosen() {
            None => Origin::Declared,
            Some(Effective {
                template: Some(template),
                scope,
                locked,
                ..
            }) => Origin::Template {
                template,
                scope,
                locked,
            },
            Some(row) => Origin::Scope {
                scope: row.scope,
                locked: row.locked,
            },
        }
    }

    /// Whether a row above the page locks it whole.
    pub(super) fn locked_above(&self) -> bool {
        self.chosen().is_some_and(|r| r.depth > 0 && r.locked)
    }

    /// The layouts of the rows strictly above a depth, with their depths.
    pub(super) fn above(&self, depth: i32) -> BTreeMap<uuid::Uuid, i32> {
        self.rows
            .iter()
            .filter(|r| r.depth > depth)
            .map(|r| (r.layout, r.depth))
            .collect()
    }

    /// Whether the page's own scope holds others arranging the same pages: a platform, a tenant, a campus or a
    /// category; a course, a section or a person has no such scopes below.
    pub(super) fn gathers(&self) -> bool {
        self.path
            .iter()
            .find(|s| s.depth == 0)
            .is_some_and(|s| gathers(s.kind))
    }
}

/// Whether a kind of scope holds others arranging the same pages.
pub(super) const fn gathers(kind: ScopeKind) -> bool {
    matches!(
        kind,
        ScopeKind::Platform | ScopeKind::Tenant | ScopeKind::Campus | ScopeKind::Category
    )
}

/// The first candidate of each depth that reaches, given which of them reach: their positions in the list.
fn winners(candidates: &[Candidate], reached: &[bool]) -> BTreeMap<i32, usize> {
    let mut won = BTreeMap::new();
    for (at, candidate) in candidates.iter().enumerate() {
        if reached[at] {
            won.entry(candidate.row.depth).or_insert(at);
        }
    }
    won
}

/// The candidates that may still win: those before the first that reaches at their depth, not yet known to reach.
fn open(candidates: &[Candidate], reached: &[bool]) -> Vec<usize> {
    let won = winners(candidates, reached);
    (0..candidates.len())
        .filter(|at| !reached[*at] && won.get(&candidates[*at].row.depth).is_none_or(|first| at < first))
        .collect()
}

impl Customise {
    /// How a page kind resolves in a scope, read on the caller's connection.
    pub(super) async fn resolve_in(
        &self,
        conn: &mut PgConnection,
        page_kind: &str,
        scope: ScopeId,
    ) -> Result<Resolution> {
        let path = self.access.path(&mut *conn, scope).await?;
        let depth_of: BTreeMap<uuid::Uuid, i32> = path.iter().map(|s| (s.id.as_uuid(), s.depth)).collect();
        let ids: Vec<uuid::Uuid> = depth_of.keys().copied().collect();
        let rows = sqlx::query(sql(format!(
            "select l.id, l.scope_id, l.locked,
                    exists (select 1 from {placement} p where p.layout_id = l.id and p.locked) as holds
             from {layout} l where l.page_kind_code = $1 and l.scope_id = any($2)",
            placement = self.table("placement"),
            layout = self.table("layout")
        )))
        .bind(page_kind)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let own: Vec<(Effective, bool)> = rows
            .iter()
            .map(|r| {
                let at: uuid::Uuid = r.get("scope_id");
                (
                    Effective {
                        layout: r.get("id"),
                        depth: depth_of.get(&at).copied().unwrap_or(i32::MAX),
                        scope: ScopeId::from_uuid(at),
                        template: None,
                        locked: r.get("locked"),
                    },
                    r.get("holds"),
                )
            })
            .collect();
        let personal = self.personal(page_kind);
        let person = if personal {
            self.owners.owner_of_in(&mut *conn, scope).await?
        } else {
            None
        };
        let candidates = self.candidates_in(conn, page_kind, &depth_of).await?;
        let mut won = BTreeMap::new();
        // When the page has a row of its own and no template nor any row they could stand in for locks anything, the
        // page's own row applies whoever the templates reach.
        let shortcut = own.iter().any(|(r, _)| r.depth == 0)
            && candidates.iter().all(|c| !c.row.locked && !c.holds)
            && own
                .iter()
                .filter(|(r, _)| candidates.iter().any(|c| c.row.depth == r.depth))
                .all(|(r, holds)| !r.locked && !holds);
        if !candidates.is_empty() && !shortcut {
            if personal {
                if let Some(person) = person {
                    won = self.reached_in(conn, person, &candidates).await?;
                }
            } else {
                let reached: Vec<bool> = candidates
                    .iter()
                    .map(|c| c.places.iter().any(|p| depth_of.contains_key(&p.as_uuid())))
                    .collect();
                won = winners(&candidates, &reached);
            }
        }
        let mut effective: BTreeMap<i32, Effective> = own.into_iter().map(|(r, _)| (r.depth, r)).collect();
        for (depth, at) in won {
            effective.insert(depth, candidates[at].row);
        }
        Ok(Resolution {
            path,
            rows: effective.into_values().collect(),
            person,
        })
    }

    /// The templates of a page kind owned by the scopes strictly above the page, each depth in its order.
    async fn candidates_in(
        &self,
        conn: &mut PgConnection,
        page_kind: &str,
        depth_of: &BTreeMap<uuid::Uuid, i32>,
    ) -> Result<Vec<Candidate>> {
        let above: Vec<uuid::Uuid> = depth_of
            .iter()
            .filter(|(_, depth)| **depth > 0)
            .map(|(id, _)| *id)
            .collect();
        if above.is_empty() {
            return Ok(Vec::new());
        }
        let rows = sqlx::query(sql(format!(
            "select t.id, t.scope_id, t.position, t.created_at, l.id as layout_id, l.locked,
                    exists (select 1 from {placement} p where p.layout_id = l.id and p.locked) as holds,
                    coalesce((select array_agg(r.role_id order by r.role_id, r.scope_id) from {role} r where r.template_id = t.id), '{{}}') as role_ids,
                    coalesce((select array_agg(r.scope_id order by r.role_id, r.scope_id) from {role} r where r.template_id = t.id), '{{}}') as role_scopes,
                    coalesce((select array_agg(p.scope_id) from {place} p where p.template_id = t.id), '{{}}') as places
             from {template} t join {layout} l on l.template_id = t.id
             where t.page_kind_code = $1 and t.scope_id = any($2)",
            placement = self.table("placement"),
            role = self.table("page_template_role"),
            place = self.table("page_template_place"),
            template = self.table("page_template"),
            layout = self.table("layout")
        )))
        .bind(page_kind)
        .bind(&above)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut candidates: Vec<Candidate> = rows
            .iter()
            .map(|r| {
                let owner: uuid::Uuid = r.get("scope_id");
                let role_ids: Vec<uuid::Uuid> = r.get("role_ids");
                let role_scopes: Vec<uuid::Uuid> = r.get("role_scopes");
                Candidate {
                    row: Effective {
                        layout: r.get("layout_id"),
                        depth: depth_of.get(&owner).copied().unwrap_or(i32::MAX),
                        scope: ScopeId::from_uuid(owner),
                        template: Some(TemplateId::from_uuid(r.get("id"))),
                        locked: r.get("locked"),
                    },
                    holds: r.get("holds"),
                    position: r.get("position"),
                    created_at: r.get("created_at"),
                    roles: role_ids
                        .into_iter()
                        .zip(role_scopes)
                        .map(|(role, within)| (RoleId::from_uuid(role), ScopeId::from_uuid(within)))
                        .collect(),
                    places: r
                        .get::<Vec<uuid::Uuid>, _>("places")
                        .into_iter()
                        .map(ScopeId::from_uuid)
                        .collect(),
                }
            })
            .collect();
        candidates.sort_by_key(|c| {
            (
                c.row.depth,
                c.position,
                c.created_at,
                c.row.template.as_ref().map(TemplateId::as_uuid),
            )
        });
        Ok(candidates)
    }

    /// The first template of each depth that reaches a person, by the cheapest audiences first and only for the
    /// templates that may still win.
    async fn reached_in(
        &self,
        conn: &mut PgConnection,
        person: PrincipalId,
        candidates: &[Candidate],
    ) -> Result<BTreeMap<i32, usize>> {
        let template_of = |at: usize| {
            candidates[at]
                .row
                .template
                .as_ref()
                .map_or(uuid::Uuid::nil(), TemplateId::as_uuid)
        };
        let mut reached = vec![false; candidates.len()];
        let ids: Vec<uuid::Uuid> = (0..candidates.len()).map(template_of).collect();
        let picked: BTreeSet<uuid::Uuid> = sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select template_id from {} where principal_id = $1 and template_id = any($2)",
            self.table("page_template_account")
        )))
        .bind(person.as_uuid())
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .collect();
        for (at, id) in ids.iter().enumerate() {
            reached[at] = picked.contains(id);
        }
        let mut pairs: Vec<(Option<RoleId>, ScopeId)> = Vec::new();
        let mut owners: Vec<usize> = Vec::new();
        for at in open(candidates, &reached) {
            for (role, within) in &candidates[at].roles {
                pairs.push((Some(*role), *within));
                owners.push(at);
            }
            for place in &candidates[at].places {
                pairs.push((None, *place));
                owners.push(at);
            }
        }
        if !pairs.is_empty() {
            let answers = self.access.reaches_in(&mut *conn, person, &pairs).await?;
            for (at, yes) in owners.into_iter().zip(answers) {
                reached[at] |= yes;
            }
        }
        let still = open(candidates, &reached);
        if !still.is_empty() {
            let asked: Vec<TemplateId> = still
                .iter()
                .map(|at| TemplateId::from_uuid(template_of(*at)))
                .collect();
            let found: BTreeSet<TemplateId> = self
                .audiences
                .reaching_in(&mut *conn, person, &asked)
                .await?
                .into_iter()
                .collect();
            for at in still {
                reached[at] |= found.contains(&TemplateId::from_uuid(template_of(at)));
            }
        }
        Ok(winners(candidates, &reached))
    }
}
