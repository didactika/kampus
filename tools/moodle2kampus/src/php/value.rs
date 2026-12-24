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

//! The values of declarations that are written as code: lists of fixed values, worked out without running anything.

use std::collections::BTreeMap;

use super::{Block, Expr, ExprKind, Part, StmtKind};

/// A value a declaration holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Nothing.
    Null,
    /// A boolean.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A number, as written.
    Float(String),
    /// A text.
    Text(String),
    /// A list or a map, in order; the elements without a key have their position.
    List(Vec<(String, Value)>),
    /// Something that is known only when the code runs, as it is written.
    Code(String),
}

impl Value {
    /// The element of a key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::List(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The elements, with their keys.
    #[must_use]
    pub fn items(&self) -> &[(String, Self)] {
        match self {
            Self::List(items) => items,
            _ => &[],
        }
    }

    /// Its text, when it is one.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Its number, when it is one or a text that writes one.
    #[must_use]
    pub fn int(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            Self::Bool(value) => Some(i64::from(*value)),
            Self::Text(text) => text.trim().parse().ok(),
            Self::Float(text) => text.split('.').next().and_then(|t| t.parse().ok()),
            _ => None,
        }
    }

    /// Whether it counts as true.
    #[must_use]
    pub fn truthy(&self) -> bool {
        match self {
            Self::Null => false,
            Self::Bool(value) => *value,
            Self::Int(value) => *value != 0,
            Self::Float(text) => text.parse::<f64>().is_ok_and(|v| v != 0.0),
            Self::Text(text) => !text.is_empty() && text != "0",
            Self::List(items) => !items.is_empty(),
            Self::Code(_) => true,
        }
    }

    /// The value as people read it.
    #[must_use]
    pub fn show(&self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Bool(value) => value.to_string(),
            Self::Int(value) => value.to_string(),
            Self::Float(text) | Self::Text(text) | Self::Code(text) => text.clone(),
            Self::List(items) => items.iter().map(|(_, v)| v.show()).collect::<Vec<_>>().join(", "),
        }
    }
}

/// Works out fixed values, with the constants and variables it is told.
#[derive(Debug, Clone, Default)]
pub struct Resolver {
    /// The constants it knows, those of classes as `class::NAME`.
    pub constants: BTreeMap<String, Value>,
    /// The variables given a value so far.
    pub variables: BTreeMap<String, Value>,
}

impl Resolver {
    /// The value of an expression, as far as it is fixed.
    #[must_use]
    pub fn value(&self, expression: &Expr) -> Value {
        let code = || Value::Code(super::unparse(expression));
        match &expression.kind {
            ExprKind::Null => Value::Null,
            ExprKind::Bool(value) => Value::Bool(*value),
            ExprKind::Int(value) => Value::Int(*value),
            ExprKind::Float(value) => Value::Float(value.clone()),
            ExprKind::Text(text) => Value::Text(text.clone()),
            ExprKind::Template(parts) => {
                let mut text = String::new();
                for part in parts {
                    match part {
                        Part::Text(piece) => text.push_str(piece),
                        Part::Value(value) => match self.value(value) {
                            Value::Text(piece) => text.push_str(&piece),
                            Value::Int(number) => text.push_str(&number.to_string()),
                            _ => return code(),
                        },
                    }
                }
                Value::Text(text)
            }
            ExprKind::Var(name) => self.variables.get(name).cloned().unwrap_or_else(code),
            ExprKind::Const(name) => {
                let short = name.rsplit('\\').next().unwrap_or(name);
                self.constants.get(short).cloned().unwrap_or_else(code)
            }
            ExprKind::ClassConst(class, name) => {
                if name == "class" {
                    return Value::Text(class.clone());
                }
                self.constants
                    .get(&format!("{class}::{name}"))
                    .cloned()
                    .unwrap_or_else(code)
            }
            ExprKind::Array(items) => {
                let mut list = Vec::with_capacity(items.len());
                let mut next = 0_i64;
                for item in items {
                    let value = self.value(&item.value);
                    if item.spread {
                        list.extend(value.items().iter().cloned());
                        continue;
                    }
                    let key = match item.key.as_ref().map(|k| self.value(k)) {
                        Some(Value::Int(number)) => {
                            next = number.saturating_add(1);
                            number.to_string()
                        }
                        Some(key) => key.show(),
                        None => {
                            let key = next.to_string();
                            next = next.saturating_add(1);
                            key
                        }
                    };
                    list.push((key, value));
                }
                Value::List(list)
            }
            ExprKind::Index(base, Some(index)) => self
                .value(base)
                .get(&self.value(index).show())
                .cloned()
                .unwrap_or_else(code),
            ExprKind::Binary(operator, left, right) => {
                operate(operator, &self.value(left), &self.value(right)).unwrap_or_else(code)
            }
            ExprKind::Cast(_, inner) => self.value(inner),
            ExprKind::Unary(operator, inner) if operator == "!" => match self.value(inner) {
                Value::Code(_) => code(),
                value => Value::Bool(!value.truthy()),
            },
            _ => code(),
        }
    }

    /// Keeps the variables the statements of a file give a value to; those behind a condition too, the last one wins.
    pub fn follow(&mut self, block: &Block) {
        for statement in block {
            match &statement.kind {
                StmtKind::Expr(Expr {
                    kind: ExprKind::Assign(target, operator, value),
                    ..
                }) if operator.is_none() => {
                    let value = self.value(value);
                    self.keep(target, value);
                }
                StmtKind::Expr(Expr {
                    kind: ExprKind::Call(name, arguments),
                    ..
                }) if name == "define" => {
                    if let [constant, value, ..] = arguments.as_slice()
                        && let Value::Text(constant) = self.value(&constant.value)
                    {
                        let value = self.value(&value.value);
                        self.constants.insert(constant, value);
                    }
                }
                StmtKind::If(choice) => {
                    for (_, inside) in &choice.branches {
                        self.follow(inside);
                    }
                }
                StmtKind::Block(inside) => self.follow(inside),
                StmtKind::Const(constants) => {
                    for (name, value) in constants {
                        let value = self.value(value);
                        self.constants.insert(name.clone(), value);
                    }
                }
                _ => {}
            }
        }
    }

    /// Gives a value to a variable, a property or an element of either; a property is kept as `object->name`.
    fn keep(&mut self, target: &Expr, value: Value) {
        match &target.kind {
            ExprKind::Var(name) => {
                self.variables.insert(name.clone(), value);
            }
            ExprKind::Property(object, name) => {
                if let ExprKind::Var(object) = &object.kind {
                    self.variables.insert(format!("{object}->{name}"), value);
                }
            }
            ExprKind::Index(base, index) => {
                let key = index.as_ref().map(|i| self.value(i).show());
                let name = match &base.kind {
                    ExprKind::Var(name) => name.clone(),
                    ExprKind::Property(object, name) => match &object.kind {
                        ExprKind::Var(object) => format!("{object}->{name}"),
                        _ => return,
                    },
                    _ => return,
                };
                let entry = self.variables.entry(name).or_insert(Value::List(Vec::new()));
                if let Value::List(items) = entry {
                    let key = key.unwrap_or_else(|| items.len().to_string());
                    items.retain(|(k, _)| *k != key);
                    items.push((key, value));
                }
            }
            _ => {}
        }
    }
}

/// The answer of an operation of two fixed values.
fn operate(operator: &str, left: &Value, right: &Value) -> Option<Value> {
    if let (Value::Int(a), Value::Int(b)) = (left, right) {
        let answer = match operator {
            "+" => a.checked_add(*b),
            "-" => a.checked_sub(*b),
            "*" => a.checked_mul(*b),
            "/" => a
                .checked_rem(*b)
                .filter(|r| *r == 0)
                .and_then(|_| a.checked_div(*b)),
            "|" => Some(a | b),
            "&" => Some(a & b),
            _ => None,
        };
        if let Some(answer) = answer {
            return Some(Value::Int(answer));
        }
    }
    let piece = |value: &Value| match value {
        Value::Text(text) => Some(text.clone()),
        Value::Int(number) => Some(number.to_string()),
        _ => None,
    };
    match operator {
        "." => Some(Value::Text(piece(left)? + &piece(right)?)),
        "|" | "+" => match (left, right) {
            (Value::Text(a), Value::Text(b)) => Some(Value::Text(format!("{a}|{b}"))),
            _ => None,
        },
        _ => None,
    }
}
