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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Access conditions: a tree of `all`, `any` and `not` over leaves of kinds that modules provide, on a course
//! module or on a section (and so on everything inside it). Each kind keeps its leaves in its own table; a
//! leaf of an unknown kind, or one that lost what it depends on, never holds, so a course module is never
//! opened by mistake.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::future::Future;
use std::pin::Pin;

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_courses::{CourseId, SectionId};
use kampus_module::{
    ConditionCheck, ConditionKindDeclaration, ConditionRead, ConditionTarget, ConditionWrite, ServiceContext,
};
use serde_json::json;
use sqlx::{PgConnection, Row};

use crate::permissions::{CONDITIONS_IGNORE, CONDITIONS_MANAGE};
use crate::{
    Activities, Availability, ConditionNode, Conditions, Module, ModuleId, ModuleState, Operator,
    Requirement, Restricted, events, sql,
};

/// The most nodes a tree may have.
const MAX_NODES: usize = 100;

/// The deepest a tree may go.
const MAX_DEPTH: usize = 10;

/// A future of this module that borrows the service.
type Boxed<'a, T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>>;

/// A stored node, before the tree is built.
#[derive(Debug, Clone)]
struct Stored {
    /// The node.
    id: uuid::Uuid,
    /// How it combines its children.
    operator: Operator,
    /// The kind of a leaf.
    kind: Option<String>,
    /// For the root: whether people who miss it still see what it is on.
    show_when_unmet: bool,
}

/// A stored tree: its root, and the children of each node in their order.
#[derive(Debug, Clone)]
struct Tree {
    /// The root.
    root: Stored,
    /// The children of each node.
    children: HashMap<uuid::Uuid, Vec<Stored>>,
}

impl Tree {
    /// The children of a node.
    fn of(&self, node: &Stored) -> &[Stored] {
        self.children.get(&node.id).map_or(&[], Vec::as_slice)
    }

    /// Whether a node holds, given which leaves are met: `None` when a leaf that is broken, or of a kind the build does
    /// not have, leaves it undecided, so `not` never turns a broken leaf into an open door.
    fn holds(&self, node: &Stored, met: &HashMap<uuid::Uuid, bool>) -> Option<bool> {
        let children = self.of(node);
        match node.operator {
            Operator::Leaf => met.get(&node.id).copied(),
            Operator::All => {
                let held: Vec<Option<bool>> = children.iter().map(|c| self.holds(c, met)).collect();
                if held.contains(&Some(false)) {
                    Some(false)
                } else if held.contains(&None) {
                    None
                } else {
                    Some(!held.is_empty())
                }
            }
            Operator::Any => {
                let held: Vec<Option<bool>> = children.iter().map(|c| self.holds(c, met)).collect();
                if held.contains(&Some(true)) {
                    Some(true)
                } else if held.contains(&None) {
                    None
                } else {
                    Some(false)
                }
            }
            Operator::Not => match children {
                [only] => self.holds(only, met).map(|held| !held),
                _ => None,
            },
        }
    }
}

/// The person behind an actor; none for a visitor.
const fn principal_of(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(p) | Actor::ViewAs(p, _) => Some(*p),
        Actor::Visitor(_) => None,
    }
}

/// A problem with the shape of a tree.
fn shape(rule: &str) -> Error {
    Error::validation(
        "activities.conditions_invalid",
        vec![FieldError::new("tree", rule)],
    )
}

/// Checks the shape of a tree: leaves name a kind and have no children, `not` has one child, `all` and `any`
/// at least one, and the tree stays within its limits.
fn check_shape(node: &ConditionNode, depth: usize, count: &mut usize) -> Result<()> {
    *count += 1;
    if *count > MAX_NODES || depth > MAX_DEPTH {
        return Err(shape("too_large"));
    }
    match node.operator {
        Operator::Leaf if node.kind.is_none() || !node.children.is_empty() => Err(shape("leaf")),
        Operator::Leaf => Ok(()),
        Operator::Not if node.children.len() != 1 => Err(shape("not")),
        Operator::All | Operator::Any if node.children.is_empty() => Err(shape("empty")),
        _ => {
            for child in &node.children {
                check_shape(child, depth + 1, count)?;
            }
            Ok(())
        }
    }
}

impl Activities {
    /// The declaration of a kind of condition of the build.
    fn condition_kind(&self, code: &str) -> Option<&'static ConditionKindDeclaration> {
        self.modules
            .iter()
            .flat_map(|m| m.condition_kinds.iter())
            .find(|k| k.code == code)
    }

    /// The scope and the course of what conditions are on.
    async fn restricted(&self, target: Restricted) -> Result<(ScopeId, CourseId)> {
        match target {
            Restricted::Module(id) => {
                let module = self.stored(id).await?;
                let course = self.course_of_module(id).await?;
                Ok((module.scope, course))
            }
            Restricted::Section(id) => {
                let section = self.courses.section(id).await?;
                Ok((section.scope, section.course))
            }
        }
    }

    /// The column that ties a root to what it is on, with the id.
    fn root_of(target: Restricted) -> (&'static str, uuid::Uuid) {
        match target {
            Restricted::Module(id) => ("course_module_id", id.as_uuid()),
            Restricted::Section(id) => ("section_id", id.as_uuid()),
        }
    }

    /// Replaces the access conditions of a course module or a section, or removes them with `None`; needs
    /// `activities.conditions.manage` there. Each leaf is kept by its kind, in the same transaction.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` (`activities.conditions_invalid`) for a tree
    /// of the wrong shape, (`activities.condition_kind_unknown`) for a kind the build does not have, and the
    /// errors of each kind for its parameters.
    pub async fn set_conditions(
        &self,
        actor: &Actor,
        target: Restricted,
        conditions: Option<Conditions>,
        services: &ServiceContext,
    ) -> Result<Option<Conditions>> {
        let (scope, course) = self.restricted(target).await?;
        self.access.require(actor, CONDITIONS_MANAGE, scope).await?;
        if let Some(conditions) = &conditions {
            check_shape(&conditions.tree, 1, &mut 0)?;
        }
        let (column, id) = Self::root_of(target);
        let mut tx = self.db.begin().await?;
        // Of two people who set the conditions of the same thing at once, the second waits and replaces the first.
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("conditions:{id}"))
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "delete from {} where {column} = $1",
            self.table("condition")
        )))
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if let Some(conditions) = &conditions {
            self.write_tree_in(&mut tx, target, conditions, course, services)
                .await?;
        }
        let (module, section) = match target {
            Restricted::Module(m) => (Some(m.as_uuid()), None),
            Restricted::Section(s) => (None, Some(s.as_uuid())),
        };
        let mut event = kampus_events::Publish::new(
            events::CONDITIONS_CHANGED,
            Some(id),
            json!({ "module": module, "section": section }),
        );
        event.scope = Some(scope.as_uuid());
        event.actor = principal_of(actor).map(|p| p.as_uuid());
        event.summary = Some(format!("{} {id}", events::CONDITIONS_CHANGED));
        kampus_events::Events::new(self.db.clone())
            .publish_in(&mut tx, event)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.stored_conditions(target, services).await
    }

    /// Writes the access conditions of something that has none.
    pub(super) async fn write_tree_in(
        &self,
        conn: &mut PgConnection,
        target: Restricted,
        conditions: &Conditions,
        course: CourseId,
        services: &ServiceContext,
    ) -> Result<()> {
        let (column, id) = Self::root_of(target);
        let root = uuid::Uuid::now_v7();
        sqlx::query(sql(format!(
            "insert into {} (id, {column}, operator, kind, show_when_unmet) values ($1, $2, $3, $4, $5)",
            self.table("condition")
        )))
        .bind(root)
        .bind(id)
        .bind(conditions.tree.operator.as_str())
        .bind(conditions.tree.kind.as_deref())
        .bind(conditions.show_when_unmet)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.write_node(conn, root, &conditions.tree, course, services)
            .await
    }

    /// Writes the children of a node, or the leaf it is, depth first.
    fn write_node<'a>(
        &'a self,
        conn: &'a mut PgConnection,
        id: uuid::Uuid,
        node: &'a ConditionNode,
        course: CourseId,
        services: &'a ServiceContext,
    ) -> Boxed<'a, ()> {
        Box::pin(async move {
            if node.operator == Operator::Leaf {
                let code = node.kind.as_deref().unwrap_or_default();
                let kind = self.condition_kind(code).ok_or_else(|| {
                    Error::validation(
                        "activities.condition_kind_unknown",
                        vec![FieldError::new("kind", "one_of")],
                    )
                    .with_param("kind", code.to_owned())
                })?;
                let params = node.params.clone().unwrap_or_else(|| json!({}));
                return (kind.store)(ConditionWrite {
                    condition: id,
                    course: course.as_uuid(),
                    params: &params,
                    conn: &mut *conn,
                    services,
                })
                .await;
            }
            for (position, child) in node.children.iter().enumerate() {
                let child_id = uuid::Uuid::now_v7();
                sqlx::query(sql(format!(
                    "insert into {} (id, parent_id, position, operator, kind) values ($1, $2, $3, $4, $5)",
                    self.table("condition")
                )))
                .bind(child_id)
                .bind(id)
                .bind(i32::try_from(position).unwrap_or(i32::MAX))
                .bind(child.operator.as_str())
                .bind(child.kind.as_deref())
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
                self.write_node(&mut *conn, child_id, child, course, services)
                    .await?;
            }
            Ok(())
        })
    }

    /// The access conditions of a course module or a section, for whoever may manage them there.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `activities.conditions.manage`.
    pub async fn conditions(
        &self,
        actor: &Actor,
        target: Restricted,
        services: &ServiceContext,
    ) -> Result<Option<Conditions>> {
        let (scope, _) = self.restricted(target).await?;
        self.access
            .require_while_frozen(actor, CONDITIONS_MANAGE, scope)
            .await?;
        self.stored_conditions(target, services).await
    }

    /// The trees on some course modules and sections, by the identifier of what each is on, in one query.
    async fn trees(&self, targets: &[Restricted]) -> Result<HashMap<uuid::Uuid, Tree>> {
        let ids = |wanted: &str| -> Vec<uuid::Uuid> {
            targets
                .iter()
                .map(|t| Self::root_of(*t))
                .filter(|(column, _)| *column == wanted)
                .map(|(_, id)| id)
                .collect()
        };
        let rows = sqlx::query(sql(format!(
            "with recursive t as (
                 select coalesce(course_module_id, section_id) as target, id, parent_id, position, operator, kind,
                     show_when_unmet, 0 as depth
                 from {c} where course_module_id = any($1) or section_id = any($2)
                 union all
                 select t.target, c.id, c.parent_id, c.position, c.operator, c.kind, c.show_when_unmet, t.depth + 1
                 from {c} c join t on c.parent_id = t.id where t.depth < {MAX_DEPTH}
             ) select * from t order by target, depth, position",
            c = self.table("condition")
        )))
        .bind(ids("course_module_id"))
        .bind(ids("section_id"))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut trees: HashMap<uuid::Uuid, Tree> = HashMap::new();
        for row in &rows {
            let node = Stored {
                id: row.get("id"),
                operator: Operator::read(row.get("operator")),
                kind: row.get("kind"),
                show_when_unmet: row.get("show_when_unmet"),
            };
            let target: uuid::Uuid = row.get("target");
            match (
                row.get::<Option<uuid::Uuid>, _>("parent_id"),
                trees.get_mut(&target),
            ) {
                (Some(parent), Some(tree)) => tree.children.entry(parent).or_default().push(node),
                (None, None) => {
                    trees.insert(
                        target,
                        Tree {
                            root: node,
                            children: HashMap::new(),
                        },
                    );
                }
                _ => {}
            }
        }
        Ok(trees)
    }

    /// The tree on something as it would be given again, with the leaves that broke marked.
    pub(super) async fn stored_conditions(
        &self,
        target: Restricted,
        services: &ServiceContext,
    ) -> Result<Option<Conditions>> {
        let trees = self.trees(&[target]).await?;
        let Some(tree) = trees.values().next() else {
            return Ok(None);
        };
        Ok(Some(Conditions {
            show_when_unmet: tree.root.show_when_unmet,
            tree: self.build(&tree.root, tree, services).await?,
        }))
    }

    /// Builds a node and its children, asking each kind for the parameters of its leaves.
    fn build<'a>(
        &'a self,
        node: &'a Stored,
        tree: &'a Tree,
        services: &'a ServiceContext,
    ) -> Boxed<'a, ConditionNode> {
        Box::pin(async move {
            if node.operator == Operator::Leaf {
                let code = node.kind.clone().unwrap_or_default();
                let params = match self.condition_kind(&code) {
                    Some(kind) => {
                        (kind.params)(ConditionRead {
                            condition: node.id,
                            services,
                        })
                        .await?
                    }
                    None => None,
                };
                return Ok(ConditionNode {
                    operator: Operator::Leaf,
                    children: Vec::new(),
                    kind: Some(code),
                    broken: params.is_none(),
                    params,
                });
            }
            let mut built = Vec::new();
            for child in tree.of(node) {
                built.push(self.build(child, tree, services).await?);
            }
            Ok(ConditionNode {
                operator: node.operator,
                children: built,
                kind: None,
                params: None,
                broken: false,
            })
        })
    }

    /// Which leaves of some trees a person meets, each kind asked once; a leaf that is broken or of a kind the build
    /// does not have is left out.
    async fn met_leaves(
        &self,
        trees: &HashMap<uuid::Uuid, Tree>,
        account: uuid::Uuid,
        services: &ServiceContext,
    ) -> Result<HashMap<uuid::Uuid, bool>> {
        let mut leaves: BTreeMap<&str, Vec<uuid::Uuid>> = BTreeMap::new();
        for tree in trees.values() {
            for node in std::iter::once(&tree.root).chain(tree.children.values().flatten()) {
                if let (Operator::Leaf, Some(kind)) = (node.operator, node.kind.as_deref()) {
                    leaves.entry(kind).or_default().push(node.id);
                }
            }
        }
        let mut met = HashMap::new();
        for (code, conditions) in leaves {
            if let Some(kind) = self.condition_kind(code) {
                met.extend(
                    (kind.met)(ConditionCheck {
                        conditions: &conditions,
                        account,
                        services,
                    })
                    .await?,
                );
            }
        }
        Ok(met)
    }

    /// Builds a node and its children with whether a person meets each, so they are told all they miss and not only
    /// the first of it.
    fn required<'a>(
        &'a self,
        node: &'a Stored,
        tree: &'a Tree,
        met: &'a HashMap<uuid::Uuid, bool>,
        services: &'a ServiceContext,
    ) -> Boxed<'a, Requirement> {
        Box::pin(async move {
            let params = match node.kind.as_deref().and_then(|code| self.condition_kind(code)) {
                Some(kind) => {
                    (kind.params)(ConditionRead {
                        condition: node.id,
                        services,
                    })
                    .await?
                }
                None => None,
            };
            let mut children = Vec::new();
            for child in tree.of(node) {
                children.push(self.required(child, tree, met, services).await?);
            }
            Ok(Requirement {
                operator: node.operator,
                children,
                kind: node.kind.clone(),
                params,
                met: tree.holds(node, met) == Some(true),
            })
        })
    }

    /// What the actor must meet to open a course module they see: the tree on it, then those on its section
    /// and on the sections above, each node with whether they meet it now. Empty when nothing restricts it.
    ///
    /// # Errors
    ///
    /// `not_found` when the actor does not see the course module.
    pub async fn requirements(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<Vec<Requirement>> {
        let module = self.available_module(actor, id, services).await?;
        let account = principal_of(actor).map_or_else(uuid::Uuid::nil, |p| p.as_uuid());
        let above = self.courses.sections_above(&[module.section]).await?;
        let targets: Vec<Restricted> = std::iter::once(Restricted::Module(module.id))
            .chain(above.into_values().flatten().map(Restricted::Section))
            .collect();
        let trees = self.trees(&targets).await?;
        let met = self.met_leaves(&trees, account, services).await?;
        let mut found = Vec::new();
        for target in targets {
            if let Some(tree) = trees.get(&Self::root_of(target).1) {
                found.push(self.required(&tree.root, tree, &met, services).await?);
            }
        }
        Ok(found)
    }

    /// Whether the actor may open a course module: the conditions on it and on its section and the sections
    /// above all hold, or they hold `activities.conditions.ignore` there. A visitor meets no condition.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn availability(
        &self,
        actor: &Actor,
        module: &Module,
        services: &ServiceContext,
    ) -> Result<Availability> {
        let found = self
            .availability_among(actor, std::slice::from_ref(module), services)
            .await?;
        found
            .get(&module.id)
            .copied()
            .ok_or_else(|| Error::internal("activities.availability_missing"))
    }

    /// Whether the actor may open each of some course modules, as [`Activities::availability`] answers for one, in a
    /// number of queries that does not grow with how many there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn availability_among(
        &self,
        actor: &Actor,
        modules: &[Module],
        services: &ServiceContext,
    ) -> Result<HashMap<ModuleId, Availability>> {
        if modules.is_empty() {
            return Ok(HashMap::new());
        }
        let sections: BTreeSet<SectionId> = modules.iter().map(|m| m.section).collect();
        let sections: Vec<SectionId> = sections.into_iter().collect();
        let above = self.courses.sections_above(&sections).await?;
        let around: BTreeSet<SectionId> = above.values().flatten().copied().collect();
        let targets: Vec<Restricted> = modules
            .iter()
            .map(|m| Restricted::Module(m.id))
            .chain(around.into_iter().map(Restricted::Section))
            .collect();
        let trees = self.trees(&targets).await?;
        let account = principal_of(actor).map_or_else(uuid::Uuid::nil, |p| p.as_uuid());
        let met = self.met_leaves(&trees, account, services).await?;
        let open = Availability {
            available: true,
            shown: true,
        };
        let mut found: HashMap<ModuleId, Availability> = modules
            .iter()
            .map(|module| {
                let mut availability = open;
                let sections = above.get(&module.section).into_iter().flatten();
                for on in std::iter::once(module.id.as_uuid()).chain(sections.map(SectionId::as_uuid)) {
                    if let Some(tree) = trees.get(&on)
                        && tree.holds(&tree.root, &met) != Some(true)
                    {
                        availability.available = false;
                        availability.shown &= tree.root.show_when_unmet;
                    }
                }
                (module.id, availability)
            })
            .collect();
        let restricted: Vec<ScopeId> = modules
            .iter()
            .filter(|m| found.get(&m.id).is_some_and(|a| !a.available))
            .map(|m| m.scope)
            .collect();
        let ignored = self
            .access
            .allowed_among(actor, CONDITIONS_IGNORE, &restricted)
            .await?;
        for module in modules.iter().filter(|m| ignored.contains(&m.scope)) {
            found.insert(module.id, open);
        }
        Ok(found)
    }

    /// Those, among some people who take part in a course, who may open one of its course modules now, whoever asks, for
    /// what reaches many people at once: nobody while learners do not see it, and one by one only when access conditions
    /// restrict it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn open_to(
        &self,
        module: &Module,
        people: &[PrincipalId],
        services: &ServiceContext,
    ) -> Result<Vec<PrincipalId>> {
        let now = Timestamp::from_offset_date_time(time::OffsetDateTime::now_utc());
        let section = self.courses.section(module.section).await?;
        if module.state != ModuleState::Active
            || !module.visibility.shown_at(now)
            || !self.courses.shown(section.scope).await?
        {
            return Ok(Vec::new());
        }
        let among = people.iter().copied().collect();
        let met = self.meeting(module, among, services).await?;
        Ok(people
            .iter()
            .filter(|person| met.contains(person))
            .copied()
            .collect())
    }

    /// The people, among those given, who meet the conditions on a course module and on the sections around it, or need
    /// not. Nobody is asked about one by one where there are none.
    pub(super) async fn meeting(
        &self,
        module: &Module,
        people: BTreeSet<PrincipalId>,
        services: &ServiceContext,
    ) -> Result<BTreeSet<PrincipalId>> {
        let above = self.courses.sections_above(&[module.section]).await?;
        let targets: Vec<Restricted> = std::iter::once(Restricted::Module(module.id))
            .chain(above.into_values().flatten().map(Restricted::Section))
            .collect();
        let trees = self.trees(&targets).await?;
        if trees.is_empty() {
            return Ok(people);
        }
        let asked: Vec<PrincipalId> = people.iter().copied().collect();
        let mut met = self
            .access
            .holding_among(&asked, CONDITIONS_IGNORE, module.scope)
            .await?;
        for person in people {
            if met.contains(&person) {
                continue;
            }
            let leaves = self.met_leaves(&trees, person.as_uuid(), services).await?;
            if trees
                .values()
                .all(|tree| tree.holds(&tree.root, &leaves) == Some(true))
            {
                met.insert(person);
            }
        }
        Ok(met)
    }

    /// The course modules of a section the actor sees, each with whether they may open it; those whose
    /// conditions hide them are left out, and those they may not open come without their settings.
    ///
    /// # Errors
    ///
    /// As [`Activities::modules`].
    pub async fn available_modules(
        &self,
        actor: &Actor,
        section: SectionId,
        services: &ServiceContext,
    ) -> Result<Vec<Module>> {
        let modules = self.modules(actor, section).await?;
        self.as_available(actor, modules, services).await
    }

    /// The course modules of a course the actor sees, section by section in the order of the course, each as
    /// [`Activities::available_modules`] gives it, in a number of queries that does not grow with its sections.
    ///
    /// # Errors
    ///
    /// `not_found` for a course the actor does not enter.
    pub async fn available_course_modules(
        &self,
        actor: &Actor,
        course: CourseId,
        services: &ServiceContext,
    ) -> Result<Vec<Module>> {
        let modules = self.course_modules(actor, course).await?;
        self.as_available(actor, modules, services).await
    }

    /// A course module the actor sees with whether they may open it: without its settings when they may not,
    /// and not found when its conditions hide it. Its rich text is sanitised again as it is given.
    ///
    /// # Errors
    ///
    /// As [`Activities::module`].
    pub async fn available_module(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<Module> {
        let module = self.module(actor, id).await?;
        let mut module = self
            .as_available(actor, vec![module], services)
            .await?
            .pop()
            .ok_or_else(|| Error::not_found("activities.module_not_found"))?;
        let declared = self
            .modules
            .iter()
            .flat_map(|m| m.activity_types.iter())
            .find(|t| t.code == module.type_code);
        if let Some(declared) = declared {
            super::module::sanitise(declared, &mut module.settings);
        }
        Ok(module)
    }

    /// Course modules as the actor may have them.
    async fn as_available(
        &self,
        actor: &Actor,
        modules: Vec<Module>,
        services: &ServiceContext,
    ) -> Result<Vec<Module>> {
        let availability = self.availability_among(actor, &modules, services).await?;
        Ok(modules
            .into_iter()
            .filter_map(|mut module| {
                let found = availability.get(&module.id).filter(|a| a.shown)?;
                if !found.available {
                    module.available = false;
                    module.settings.clear();
                }
                Some(module)
            })
            .collect())
    }

    /// The leaves of every kind that depend on a course module.
    ///
    /// # Errors
    ///
    /// The errors of the kinds.
    pub async fn conditions_depending_on(
        &self,
        module: ModuleId,
        services: &ServiceContext,
    ) -> Result<Vec<uuid::Uuid>> {
        let mut found = Vec::new();
        for kind in self.modules.iter().flat_map(|m| m.condition_kinds.iter()) {
            found.extend(
                (kind.depending_on)(ConditionTarget {
                    module: module.as_uuid(),
                    services,
                })
                .await?,
            );
        }
        Ok(found)
    }

    /// Moves a course module to the recycle bin, unless access conditions depend on it: then it is refused,
    /// or, with `remove_conditions`, those leaves are removed first, with the nodes they leave empty.
    ///
    /// # Errors
    ///
    /// `conflict` (`activities.module_required_by_conditions`) when conditions depend on it and they are
    /// not to be removed, and the errors of [`Activities::delete_module`].
    pub async fn delete_module_checked(
        &self,
        actor: &Actor,
        id: ModuleId,
        remove_conditions: bool,
        services: &ServiceContext,
    ) -> Result<()> {
        let module = self.stored(id).await?;
        self.access
            .require(actor, crate::permissions::MODULE_MANAGE, module.scope)
            .await?;
        let depending = self.conditions_depending_on(id, services).await?;
        if !depending.is_empty() && !remove_conditions {
            return Err(Error::conflict("activities.module_required_by_conditions")
                .with_param("conditions", depending.len().to_string()));
        }
        self.delete_module_with(actor, id, &depending).await
    }

    /// Removes leaves, and then the nodes that are left with no children, up to the roots.
    pub(super) async fn remove_leaves_in(
        &self,
        conn: &mut PgConnection,
        leaves: &[uuid::Uuid],
    ) -> Result<()> {
        let mut parents: Vec<Option<uuid::Uuid>> = sqlx::query_scalar(sql(format!(
            "delete from {} where id = any($1) returning parent_id",
            self.table("condition")
        )))
        .bind(leaves)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        loop {
            let emptied: Vec<uuid::Uuid> = parents.into_iter().flatten().collect();
            if emptied.is_empty() {
                return Ok(());
            }
            parents = sqlx::query_scalar(sql(format!(
                "delete from {c} n where n.id = any($1)
                 and not exists (select 1 from {c} k where k.parent_id = n.id) returning n.parent_id",
                c = self.table("condition")
            )))
            .bind(&emptied)
            .fetch_all(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
    }
}
