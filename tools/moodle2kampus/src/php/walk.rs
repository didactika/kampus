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

//! Walks every expression of a piece of code, those inside others included.

use super::{Block, Expr, ExprKind, Part, StmtKind};

/// Calls `visit` with every expression of a block, in the order they are written.
pub fn expressions<'e>(block: &'e Block, visit: &mut dyn FnMut(&'e Expr)) {
    for statement in block {
        match &statement.kind {
            StmtKind::Expr(e) | StmtKind::Return(Some(e)) => expressions_of(e, visit),
            StmtKind::Echo(list) | StmtKind::Unset(list) => {
                for e in list {
                    expressions_of(e, visit);
                }
            }
            StmtKind::If(choice) => {
                for (condition, inside) in &choice.branches {
                    expressions_of(condition, visit);
                    expressions(inside, visit);
                }
                if let Some(inside) = &choice.otherwise {
                    expressions(inside, visit);
                }
            }
            StmtKind::Foreach(subject, key, value, inside) => {
                expressions_of(subject, visit);
                if let Some(key) = key {
                    expressions_of(key, visit);
                }
                expressions_of(value, visit);
                expressions(inside, visit);
            }
            StmtKind::While(condition, inside, _) => {
                expressions_of(condition, visit);
                expressions(inside, visit);
            }
            StmtKind::For(before, condition, after, inside) => {
                for e in before.iter().chain(condition).chain(after) {
                    expressions_of(e, visit);
                }
                expressions(inside, visit);
            }
            StmtKind::Switch(subject, cases) => {
                expressions_of(subject, visit);
                for (value, inside) in cases {
                    if let Some(value) = value {
                        expressions_of(value, visit);
                    }
                    expressions(inside, visit);
                }
            }
            StmtKind::Try(inside, catches, finally) => {
                expressions(inside, visit);
                for (_, _, inside) in catches {
                    expressions(inside, visit);
                }
                if let Some(inside) = finally {
                    expressions(inside, visit);
                }
            }
            StmtKind::Static(variables) => {
                for value in variables.iter().filter_map(|(_, v)| v.as_ref()) {
                    expressions_of(value, visit);
                }
            }
            StmtKind::Const(constants) => {
                for (_, e) in constants {
                    expressions_of(e, visit);
                }
            }
            StmtKind::Block(inside) => expressions(inside, visit),
            StmtKind::Return(None)
            | StmtKind::Global(_)
            | StmtKind::Break
            | StmtKind::Continue
            | StmtKind::Page(_)
            | StmtKind::Nothing
            | StmtKind::Unknown(_) => {}
        }
    }
}

/// Calls `visit` with every expression of a block of which the code asks whether it counts as true: what a condition looks
/// at, what is denied, and the sides of those joined.
pub fn truths<'e>(block: &'e Block, visit: &mut dyn FnMut(&'e Expr)) {
    conditions(block, visit);
    expressions(block, &mut |e| match &e.kind {
        ExprKind::Unary(operator, inner) if operator == "!" => visit(inner),
        ExprKind::Cast(to, inner) if to == "bool" => visit(inner),
        ExprKind::Binary(operator, left, right) if matches!(operator.as_str(), "&&" | "||") => {
            visit(left);
            visit(right);
        }
        ExprKind::Ternary(condition, ..) => visit(condition),
        ExprKind::Call(function, arguments) if function == "empty" => {
            for argument in arguments {
                visit(&argument.value);
            }
        }
        _ => {}
    });
}

/// Calls `visit` with the condition of every statement that has one.
fn conditions<'e>(block: &'e Block, visit: &mut dyn FnMut(&'e Expr)) {
    for statement in block {
        match &statement.kind {
            StmtKind::If(choice) => {
                for (condition, inside) in &choice.branches {
                    visit(condition);
                    conditions(inside, visit);
                }
                if let Some(inside) = &choice.otherwise {
                    conditions(inside, visit);
                }
            }
            StmtKind::While(condition, inside, _) => {
                visit(condition);
                conditions(inside, visit);
            }
            StmtKind::Foreach(_, _, _, inside) | StmtKind::For(_, _, _, inside) | StmtKind::Block(inside) => {
                conditions(inside, visit);
            }
            StmtKind::Switch(_, cases) => {
                for (_, inside) in cases {
                    conditions(inside, visit);
                }
            }
            StmtKind::Try(inside, catches, finally) => {
                conditions(inside, visit);
                for (_, _, inside) in catches {
                    conditions(inside, visit);
                }
                if let Some(inside) = finally {
                    conditions(inside, visit);
                }
            }
            _ => {}
        }
    }
}

/// Calls `visit` with an expression and every one inside it.
pub fn expressions_of<'e>(expression: &'e Expr, visit: &mut dyn FnMut(&'e Expr)) {
    visit(expression);
    match &expression.kind {
        ExprKind::Template(parts) => {
            for part in parts {
                if let Part::Value(value) = part {
                    expressions_of(value, visit);
                }
            }
        }
        ExprKind::Array(items) => {
            for item in items {
                if let Some(key) = &item.key {
                    expressions_of(key, visit);
                }
                expressions_of(&item.value, visit);
            }
        }
        ExprKind::Property(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::Step(inner, _)
        | ExprKind::Cast(_, inner)
        | ExprKind::Throw(inner)
        | ExprKind::Include(inner) => expressions_of(inner, visit),
        ExprKind::Index(base, index) => {
            expressions_of(base, visit);
            if let Some(index) = index {
                expressions_of(index, visit);
            }
        }
        ExprKind::Call(_, arguments)
        | ExprKind::StaticCall(_, _, arguments)
        | ExprKind::New(_, arguments) => {
            for a in arguments {
                expressions_of(&a.value, visit);
            }
        }
        ExprKind::CallValue(object, arguments) | ExprKind::MethodCall(object, _, arguments) => {
            expressions_of(object, visit);
            for a in arguments {
                expressions_of(&a.value, visit);
            }
        }
        ExprKind::Binary(_, left, right) | ExprKind::Assign(left, _, right) => {
            expressions_of(left, visit);
            expressions_of(right, visit);
        }
        ExprKind::Ternary(condition, then, otherwise) => {
            expressions_of(condition, visit);
            if let Some(then) = then {
                expressions_of(then, visit);
            }
            expressions_of(otherwise, visit);
        }
        ExprKind::Match(subject, arms) => {
            expressions_of(subject, visit);
            for (taken, value) in arms {
                for e in taken {
                    expressions_of(e, visit);
                }
                expressions_of(value, visit);
            }
        }
        ExprKind::Closure(closure) => expressions(&closure.body, visit),
        ExprKind::Unknown(_, inside) => inside.iter().for_each(|e| expressions_of(e, visit)),
        ExprKind::Null
        | ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Text(_)
        | ExprKind::Var(_)
        | ExprKind::Const(_)
        | ExprKind::ClassConst(..)
        | ExprKind::StaticProperty(..) => {}
    }
}
