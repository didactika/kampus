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

//! What a function of the plugin takes and what it says it answers, from the types it declares, its documentation and the
//! names of its parameters.

use super::body::Held;
use super::value::{Absent, Code, Fixed, Seen, Ty};
use super::{Program, filter, parameter_name};
use crate::model::{ColumnKind, Emptied, name};
use crate::php::{Argument, Block, ClassDecl, Expr, ExprKind, Function, expressions, truths};

/// Something a function takes.
#[derive(Debug, Clone)]
pub(super) struct Parameter {
    /// Its name in Rust.
    pub(super) name: String,
    /// Its type.
    pub(super) ty: Ty,
    /// What is known of it.
    pub(super) seen: Seen,
    /// Its value when nobody gives it.
    pub(super) default: Option<Expr>,
    /// Whether it was a whole record and only its identifier is taken now.
    pub(super) thing: bool,
    /// Its place among those the function had.
    pub(super) position: usize,
}

/// The names of the records of the platform of which a function may take only the identifier.
const THINGS: &[&str] = &["user", "course", "cm", "group", "cohort"];

/// The names the code of every function may use.
const TAKEN: &[&str] = &[
    "actor", "asked", "between", "carried", "count", "event", "filled", "kept", "later", "only", "person",
    "row", "self", "trimmed", "tx",
];

/// Whether two names are the same or are told apart by one letter only.
fn are_alike(one: &str, other: &str) -> bool {
    let (short, long) = if one.len() < other.len() {
        (one, other)
    } else {
        (other, one)
    };
    let differ = short.bytes().zip(long.bytes()).position(|(a, b)| a != b);
    match differ {
        None => short.len() == long.len(),
        Some(at) if short.len() == long.len() => {
            let is_word = |name: &str| name.len() > 5 && name.bytes().all(|b| b.is_ascii_alphabetic());
            is_word(short) && is_word(long) && short[at + 1..] == long[at + 1..]
        }
        Some(at) => long.len() - short.len() == 1 && short[at..] == long[at + 1..],
    }
}

/// Why a function cannot be written with what it takes.
pub(super) fn refused(function: &Function) -> Option<&'static str> {
    if function.parameters.iter().any(|p| p.by_reference) {
        Some("it changes a variable of whoever calls it")
    } else if function.parameters.iter().any(|p| p.variadic) {
        Some("it takes as many values as it is given")
    } else {
        None
    }
}

/// Whether a declared type is one PHP makes a value have.
pub(super) fn is_simple(ty: &str) -> bool {
    matches!(ty, "int" | "string" | "float" | "bool")
}

/// The type a function says it answers, when it says it.
pub(super) fn answers(function: &Function) -> Option<Ty> {
    let said = function.returns.clone().filter(|r| !r.is_empty()).or_else(|| {
        function
            .doc
            .as_ref()
            .and_then(|d| d.returns.as_ref())
            .map(|(ty, _)| ty.clone())
    })?;
    match said.trim_start_matches('\\').to_ascii_lowercase().as_str() {
        "void" => Some(Ty::Nothing),
        "bool" | "boolean" if function.returns.is_some() => Some(Ty::Bool),
        "string" => Some(Ty::Text),
        "int" | "integer" => Some(Ty::Int),
        _ => None,
    }
}

/// Whether a function says by its name that it answers those of tables or columns.
fn names_a_column(function: &Function) -> bool {
    name::snake(&function.name).split('_').any(|word| {
        let one = word.strip_suffix('s').unwrap_or(word);
        matches!(
            one,
            "table" | "tablename" | "field" | "fieldname" | "column" | "columnname" | "alia"
        )
    })
}

/// Whether what a function answers has a text the plugin wrote.
fn is_written(code: &Code) -> bool {
    match (&code.fixed, &code.ty) {
        (Some(Fixed::Text(text)), _) => !text.is_empty(),
        (None, Ty::Text) => code.text.contains('"'),
        (None, Ty::Opt(of) | Ty::List(of)) if **of == Ty::Text => code.text.contains('"'),
        _ => false,
    }
}

/// Why what a function answers is another thing now, when it is: the name of a column, or what the type it declares makes
/// of it, where no is an empty text, or zero.
pub(super) fn declared(function: &Function, answers: &[Option<Code>]) -> Option<&'static str> {
    if names_a_column(function) && answers.iter().flatten().any(is_written) {
        return Some("it gives the name of a table or of a column, which is another one now");
    }
    let returns = function.returns.as_deref()?;
    let declared = returns.trim_start_matches('?');
    let base = |code: &Code| match &code.ty {
        Ty::Opt(inner) => (**inner).clone(),
        ty => ty.clone(),
    };
    let given: Vec<Ty> = answers
        .iter()
        .flatten()
        .map(base)
        .filter(|ty| *ty != Ty::Null)
        .collect();
    let is_kept = |ty: &Ty| match declared {
        "string" => matches!(ty, Ty::Text | Ty::Key | Ty::Int | Ty::Uuid),
        "int" => matches!(ty, Ty::Int | Ty::Uuid | Ty::Instant),
        "float" => matches!(ty, Ty::Decimal | Ty::Int),
        "bool" => *ty == Ty::Bool,
        "array" => matches!(ty, Ty::List(_)),
        _ => true,
    };
    let is_number = returns == "int" && given.iter().all(|ty| *ty == Ty::Bool);
    (!is_number && !given.iter().all(is_kept))
        .then_some("the type it declares makes another value of what it answers")
}

/// Whether a function looks at whether one of its parameters is there: with `null` or `false`, and also with anything that
/// counts as false when it is one that has no such value now, as an identifier.
fn asks(function: &Function, variable: &str) -> (bool, bool) {
    let Some(body) = &function.body else {
        return (false, false);
    };
    let is_it = |e: &Expr| matches!(&e.kind, ExprKind::Var(name) if name == variable);
    let is_nothing = |e: &Expr| matches!(e.kind, ExprKind::Null | ExprKind::Bool(false));
    let is_zero = |e: &Expr| match &e.kind {
        ExprKind::Int(0) => true,
        ExprKind::Text(text) => text.is_empty() || text == "0",
        _ => false,
    };
    let (mut nothing, mut any) = (false, false);
    truths(body, &mut |e| any |= is_it(e));
    expressions(body, &mut |e| match &e.kind {
        ExprKind::Binary(operator, left, right) if is_it(left) || is_it(right) => {
            let compares = matches!(operator.as_str(), "==" | "===" | "!=" | "!==" | "<>");
            nothing |= operator == "??" || compares && (is_nothing(left) || is_nothing(right));
            any |= compares && (is_zero(left) || is_zero(right));
        }
        ExprKind::Call(name, arguments) if matches!(name.as_str(), "is_null" | "isset") => {
            nothing |= arguments.iter().any(|a| is_it(&a.value));
        }
        _ => {}
    });
    (nothing, any || nothing)
}

/// What a parameter has when it is given nothing, from the type it says and its default.
fn absent(said: &str, default: Option<&super::Fixed>) -> Absent {
    let nothing = said.starts_with('?') || said.split('|').any(|t| t.trim().eq_ignore_ascii_case("null"));
    let given = match default {
        Some(super::Fixed::Null) => Absent::Null,
        Some(super::Fixed::Int(0)) => Absent::Zero,
        Some(super::Fixed::Bool(false)) => Absent::False,
        _ => Absent::Never,
    };
    if nothing { given.or(Absent::Null) } else { given }
}

/// Whether a function only reads the identifier of a variable, whatever it does with it.
fn only_named(function: &Function, variable: &str) -> bool {
    let Some(body) = &function.body else { return false };
    let is_it = |e: &Expr| matches!(&e.kind, ExprKind::Var(name) if name == variable);
    let (mut all, mut named) = (0, 0);
    expressions(body, &mut |e| {
        all += usize::from(is_it(e));
        if let ExprKind::Property(object, field) = &e.kind {
            named += usize::from(is_it(object) && field == "id");
        }
    });
    all > 0 && all == named
}

/// What an expression is under the types it is made.
fn uncast(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Cast(_, inner) => uncast(inner),
        _ => e,
    }
}

/// Whether an expression is a variable, whatever type it is made.
fn is_variable(e: &Expr, variable: &str) -> bool {
    matches!(&uncast(e).kind, ExprKind::Var(name) if name == variable)
}

impl<'m> Program<'m> {
    /// Whether some column that names a row or an instant had zero for none, among those of some names.
    fn had_zero(&self, is_named: impl Fn(&str) -> bool) -> bool {
        let of = |kind: &ColumnKind| matches!(kind, ColumnKind::Uuid | ColumnKind::Timestamp);
        self.tables
            .iter()
            .flat_map(|t| &t.columns)
            .any(|c| c.nullable && of(&c.kind) && !matches!(c.emptied, Emptied::Null) && is_named(&c.source))
    }

    /// Whether a variable of a function may be zero for none: it is given to a column that had it, compared with one, or
    /// given to a function of the plugin that takes nothing there.
    fn may_be_zero(
        &self,
        class: Option<&'m ClassDecl>,
        function: &Function,
        variable: &str,
        depth: usize,
    ) -> bool {
        let Some(body) = &function.body else { return false };
        let is_it = |e: &Expr| is_variable(e, variable);
        let mut found = self.looks_for_zero(class, body, &is_it);
        expressions(body, &mut |e| {
            found |= match &e.kind {
                ExprKind::Array(items) => items.iter().any(|item| {
                    let key = item.key.as_ref().and_then(|key| self.fixed(class, key));
                    is_it(&item.value)
                        && matches!(key, Some(Fixed::Text(key)) if self.had_zero(|column| column == key))
                }),
                ExprKind::Assign(to, None, value) => {
                    let field =
                        matches!(&to.kind, ExprKind::Property(_, field) if self.had_zero(|c| c == field));
                    field && is_it(value)
                }
                ExprKind::Binary(operator, left, right)
                    if matches!(operator.as_str(), "==" | "===" | "!=" | "!==" | "<>") =>
                {
                    let is_column = |e: &Expr| matches!(&uncast(e).kind, ExprKind::Property(_, field) if self.had_zero(|c| c == field));
                    is_it(left) && is_column(right) || is_it(right) && is_column(left)
                }
                ExprKind::MethodCall(object, method, arguments) => {
                    depth > 0
                        && self
                            .own_method(class, object, method)
                            .is_some_and(|own| self.gives_nothing(own, arguments, &is_it, depth))
                }
                ExprKind::StaticCall(of, method, arguments) if depth > 0 => self
                    .own_static(class, of, method)
                    .is_some_and(|own| self.gives_nothing(own, arguments, &is_it, depth)),
                ExprKind::Call(called, arguments) if depth > 0 => self
                    .own_function(called)
                    .is_some_and(|own| self.gives_nothing(own, arguments, &is_it, depth)),
                _ => false,
            };
        });
        found
    }

    /// Whether a condition written as text looks for a value in a column that had zero for none.
    fn looks_for_zero(
        &self,
        class: Option<&'m ClassDecl>,
        body: &Block,
        is_it: &dyn Fn(&Expr) -> bool,
    ) -> bool {
        let (mut conditions, mut values) = (Vec::new(), Vec::new());
        expressions(body, &mut |e| match &e.kind {
            ExprKind::Text(_) | ExprKind::Binary(..) => {
                if let Some(Fixed::Text(text)) = self.fixed(class, e) {
                    conditions.push(filter::compared(&text));
                }
            }
            ExprKind::Array(items) => {
                for (place, item) in items.iter().enumerate().filter(|(_, item)| is_it(&item.value)) {
                    let key = item.key.as_ref().and_then(|key| self.fixed(class, key));
                    values.push((place, key));
                }
            }
            _ => {}
        });
        conditions.iter().any(|condition| {
            values.iter().any(|(place, key)| {
                let column = match key {
                    Some(Fixed::Text(key)) => {
                        let named = |of: &&(Option<String>, String)| of.0.as_ref() == Some(key);
                        condition.iter().find(named)
                    }
                    _ => condition.iter().filter(|(name, _)| name.is_none()).nth(*place),
                };
                column.is_some_and(|(_, column)| self.had_zero(|had| had == column))
            })
        })
    }

    /// Whether a function of the plugin takes nothing where it is given a value.
    fn gives_nothing(
        &self,
        own: usize,
        arguments: &[Argument],
        is_it: &dyn Fn(&Expr) -> bool,
        depth: usize,
    ) -> bool {
        let (class, function) = (self.owns[own].class, self.owns[own].function);
        arguments
            .iter()
            .zip(&function.parameters)
            .any(|(argument, parameter)| {
                is_it(&argument.value) && {
                    let given = parameter.default.as_ref().and_then(|d| self.fixed(None, d));
                    matches!(given, Some(Fixed::Null | Fixed::Int(0) | Fixed::Bool(false)))
                        || asks(function, &parameter.name).1
                        || self.may_be_zero(class, function, &parameter.name, depth - 1)
                }
            })
    }

    /// What a function takes, with what its body holds of it.
    pub(super) fn taken(
        &self,
        class: Option<&'m ClassDecl>,
        function: &Function,
    ) -> (Vec<Parameter>, Vec<(String, Held)>) {
        let mut parameters: Vec<Parameter> = Vec::new();
        let mut given = Vec::new();
        for (position, parameter) in function.parameters.iter().enumerate() {
            let told = function.doc.as_ref().and_then(|doc| {
                let of = doc.parameters.iter().find(|(name, ..)| *name == parameter.name);
                of.map(|(_, ty, _)| ty.clone())
            });
            let said = match (parameter.ty.clone().filter(|t| !t.is_empty()), told) {
                (Some(ty), Some(told)) if ty == "array" && told.ends_with("[]") => told,
                (ty, told) => ty.or(told).unwrap_or_default(),
            };
            let declared = parameter.ty.as_deref().unwrap_or_default();
            let default = parameter.default.as_ref().and_then(|d| self.fixed(None, d));
            let exact = is_simple(declared.trim_start_matches('?'));
            let (ty, thing) = self.kind_of(function, &parameter.name, &said, parameter.default.as_ref());
            let is_zero = matches!(ty, Ty::Uuid | Ty::Instant)
                && !thing
                && self.may_be_zero(class, function, &parameter.name, 4);
            let ty = if is_zero { Ty::Opt(Box::new(ty)) } else { ty };
            let is_number = matches!(said.as_str(), "int" | "integer");
            let absent = match absent(&said, default.as_ref()) {
                Absent::Never if exact || is_zero && is_number => Absent::Zero,
                Absent::Never => Absent::Several,
                known => known,
            };
            let seen = Seen {
                absent,
                exact,
                ..Seen::default()
            };
            let mut named = parameter_name(&parameter.name, &ty);
            while TAKEN.contains(&named.as_str()) || parameters.iter().any(|p| are_alike(&p.name, &named)) {
                named.push_str("_given");
            }
            if ty != Ty::Json {
                let code = if ty.is_copy() {
                    Code::held(named.clone(), ty.clone())
                } else {
                    Code::lent(named.clone(), ty.clone())
                };
                let code = if matches!(ty, Ty::Opt(_)) {
                    code.with(seen)
                } else {
                    code.with(Seen {
                        absent: Absent::Never,
                        ..seen
                    })
                };
                let held = if thing {
                    Held::Thing(code)
                } else {
                    Held::Value(code)
                };
                given.push((parameter.name.clone(), held));
            }
            parameters.push(Parameter {
                name: named,
                ty,
                seen,
                default: parameter.default.clone(),
                thing,
                position,
            });
        }
        (parameters, given)
    }

    /// The type of a parameter and whether only the identifier of its record is taken; any JSON when nothing says it.
    fn kind_of(&self, function: &Function, named: &str, said: &str, default: Option<&Expr>) -> (Ty, bool) {
        let strict = function
            .parameters
            .iter()
            .any(|p| p.name == named && p.ty.as_deref().is_some_and(is_simple));
        let (nothing, any) = asks(function, named);
        let given = default.and_then(|d| self.fixed(None, d));
        let mut optional = said.starts_with('?') || nothing && !strict;
        let mut types: Vec<String> = said
            .trim_start_matches('?')
            .split('|')
            .map(|t| t.trim().trim_start_matches('\\').to_ascii_lowercase())
            .filter(|t| !t.is_empty())
            .collect();
        types.retain(|t| {
            optional |= t == "null";
            t != "null"
        });
        types.dedup();
        optional |= given == Some(super::Fixed::Bool(false)) && !types.iter().any(|t| t.starts_with("bool"));
        let is_id = name::is_reference(named) || named == "id";
        let whole = || {
            if is_id {
                Ty::Uuid
            } else if name::is_instant(named) {
                Ty::Instant
            } else {
                Ty::Int
            }
        };
        let one = named.strip_suffix('s').unwrap_or(named);
        let ty = match types.as_slice() {
            [only] => match only.as_str() {
                "int" | "integer" if named == "now" => Ty::Instant,
                "int" | "integer" => whole(),
                "string" if !is_id => Ty::Text,
                "bool" | "boolean" => Ty::Bool,
                "float" | "double" => Ty::Decimal,
                "int[]" if name::is_reference(one) => Ty::List(Box::new(Ty::Uuid)),
                "string[]" => Ty::List(Box::new(Ty::Text)),
                "array" if name::is_reference(one) && one != named => Ty::List(Box::new(Ty::Uuid)),
                "context" => Ty::Scope,
                of if of.starts_with("context_") || of.starts_with("core\\context\\") => Ty::Scope,
                "stdclass" | "object" | "mixed" => return self.record(function, named, optional || any),
                _ => Ty::Json,
            },
            [] => match default.and_then(|d| self.fixed(None, d)) {
                _ if named == "context" => Ty::Scope,
                _ if THINGS.contains(&named) => return self.record(function, named, optional || any),
                Some(super::Fixed::Bool(false)) if is_id || name::is_instant(named) => whole(),
                Some(super::Fixed::Bool(_)) => {
                    optional = false;
                    Ty::Bool
                }
                Some(super::Fixed::Text(_)) => Ty::Text,
                Some(super::Fixed::Int(_)) => whole(),
                _ if is_id => Ty::Uuid,
                _ if name::is_instant(named) => Ty::Instant,
                _ => Ty::Json,
            },
            _ => Ty::Json,
        };
        optional |= given == Some(super::Fixed::Null)
            || matches!(ty, Ty::Uuid | Ty::Instant) && (any || given == Some(super::Fixed::Int(0)));
        if optional && ty != Ty::Json {
            (Ty::Opt(Box::new(ty)), false)
        } else {
            (ty, false)
        }
    }

    /// The type of a record: only its identifier, a row of the table it has the name of, or a course.
    fn record(&self, function: &Function, named: &str, optional: bool) -> (Ty, bool) {
        if optional {
            return (Ty::Json, false);
        }
        let short = name::snake(named);
        let row = self.tables.iter().find(|t| {
            t.name == short || t.source == named || t.name.strip_suffix('s') == Some(short.as_str())
        });
        if let Some(table) = row {
            return (Ty::Row(table.name.clone()), false);
        }
        if THINGS.contains(&named) && only_named(function, named) {
            return (Ty::Uuid, true);
        }
        if named == "course" && self.model.needs_courses() {
            return (Ty::Course, false);
        }
        (Ty::Json, false)
    }
}
