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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The objects of a function that two names may have. An object that is given to another variable is the same one in a
//! plugin and a copy in Rust, so a change of one of them would not reach the other.

use std::collections::{BTreeMap, BTreeSet};

use crate::php::{Block, Expr, ExprKind, Stmt, StmtKind, expressions};

/// What the statements of a function say of its objects before they are translated.
#[derive(Debug, Default)]
pub(super) struct Objects {
    /// The variables whose fields change while something else may hold the same object.
    pub(super) shared: BTreeSet<String>,
    /// How many times each variable is named.
    pub(super) counts: BTreeMap<String, usize>,
}

/// Reads the objects of a function.
pub(super) fn objects(block: &Block) -> Objects {
    let mut counts = BTreeMap::new();
    let (mut changed, mut kept) = (BTreeSet::new(), BTreeSet::new());
    expressions(block, &mut |e| match &e.kind {
        ExprKind::Var(php) => *counts.entry(php.clone()).or_default() += 1,
        ExprKind::Assign(target, _, value) => {
            changes(target, &mut changed);
            keeps(value, &mut kept);
            if let ExprKind::Var(php) = &target.kind
                && !is_own(value)
            {
                kept.insert(php.clone());
            }
        }
        ExprKind::Step(target, _) => changes(target, &mut changed),
        ExprKind::Array(items) => {
            for item in items {
                keeps(&item.value, &mut kept);
            }
        }
        _ => {}
    });
    forgotten(block, &mut changed);
    Objects {
        shared: changed.intersection(&kept).cloned().collect(),
        counts,
    }
}

/// The variable of an object a statement changes.
fn changes(target: &Expr, found: &mut BTreeSet<String>) {
    let mut target = target;
    let mut is_object = false;
    loop {
        match &target.kind {
            ExprKind::Property(inner, _) => {
                is_object = true;
                target = inner;
            }
            ExprKind::Index(inner, _) => target = inner,
            ExprKind::Var(php) if is_object => {
                found.insert(php.clone());
                return;
            }
            _ => return,
        }
    }
}

/// The variables whose value is in another one once it is kept.
fn keeps(value: &Expr, found: &mut BTreeSet<String>) {
    match &value.kind {
        ExprKind::Var(php) => {
            found.insert(php.clone());
        }
        ExprKind::Ternary(condition, then, otherwise) => {
            keeps(then.as_deref().unwrap_or(condition), found);
            keeps(otherwise, found);
        }
        ExprKind::Binary(operator, left, right) if operator == "??" => {
            keeps(left, found);
            keeps(right, found);
        }
        ExprKind::Assign(target, _, value) => {
            keeps(target, found);
            keeps(value, found);
        }
        ExprKind::Cast(_, inner) => keeps(inner, found),
        ExprKind::MethodCall(object, ..) if matches!(&object.kind, ExprKind::Var(php) if php == "DB") => {}
        ExprKind::Call(_, arguments)
        | ExprKind::StaticCall(_, _, arguments)
        | ExprKind::New(_, arguments)
        | ExprKind::MethodCall(_, _, arguments) => {
            for argument in arguments {
                keeps(&argument.value, found);
            }
        }
        _ => {}
    }
}

/// Whether what an expression gives may be an object of its own; for a call, its function says it.
fn is_own(value: &Expr) -> bool {
    match &value.kind {
        ExprKind::Var(_)
        | ExprKind::Property(..)
        | ExprKind::Index(..)
        | ExprKind::Ternary(..)
        | ExprKind::Assign(..) => false,
        ExprKind::Binary(operator, ..) => operator != "??",
        ExprKind::Cast(_, inner) => is_own(inner),
        _ => true,
    }
}

/// The variables of the objects a field is taken out of.
fn forgotten(block: &[Stmt], found: &mut BTreeSet<String>) {
    for statement in block {
        match &statement.kind {
            StmtKind::Unset(list) => {
                for e in list {
                    changes(e, found);
                }
            }
            StmtKind::If(choice) => {
                for (_, inside) in &choice.branches {
                    forgotten(inside, found);
                }
                forgotten(choice.otherwise.as_deref().unwrap_or_default(), found);
            }
            StmtKind::Foreach(_, _, _, inside) | StmtKind::Block(inside) => forgotten(inside, found),
            StmtKind::Switch(_, cases) => {
                for (_, inside) in cases {
                    forgotten(inside, found);
                }
            }
            _ => {}
        }
    }
}
