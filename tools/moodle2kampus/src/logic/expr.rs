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

//! The expressions of a function: each with its code and its type, or the reason why they are not certain.

use super::body::{Body, Done, Fields, Held, stop};
use super::calls::MEANWHILE;
use super::condition::{nothing, path};
use super::form::denied;
use super::out::{ASKS, unnamed, uses};
use super::value::{Absent, Code, Fixed, How, Seen, Ty, simple};
use crate::model::name;
use crate::php::{ArrayItem, Expr, ExprKind, Part};

/// What is known of a list nobody put anything in.
const EMPTY: Seen = Seen {
    keyed: true,
    lone: true,
    ..Seen::EXACT
};

/// The seconds of each constant of the platform that counts them.
const SECONDS: &[(&str, i64)] = &[
    ("MINSECS", 60),
    ("HOURSECS", 3_600),
    ("DAYSECS", 86_400),
    ("WEEKSECS", 604_800),
    ("YEARSECS", 31_536_000),
];

impl Body<'_, '_> {
    /// What an expression gives, records that are being put together included.
    pub(super) fn hold(&mut self, e: &Expr, wanted: Option<&Ty>) -> Done<Held> {
        match &e.kind {
            ExprKind::Var(php) => {
                if let Some(code) = self.known.there.get(php) {
                    return Ok(Held::Value(code.clone()));
                }
                let Some(variable) = self.known.variables.get(php) else {
                    return stop(e, format!("what `{}` holds is not known here", name::snake(php)));
                };
                let mut held = variable.held.clone();
                if let (Held::Value(code), Some(slot)) =
                    (&mut held, variable.number.and_then(|n| self.types.get(n)))
                {
                    code.ty = slot.ty.clone();
                    *code = code.clone().with(slot.seen);
                }
                Ok(held)
            }
            ExprKind::New(class, arguments) => match class.as_str() {
                "stdClass" if arguments.is_empty() => Ok(Held::Fields(Fields::default())),
                "core\\message\\message" => Ok(Held::Message(Fields::default())),
                _ => stop(e, format!("it makes an object of `{}`", short(class))),
            },
            ExprKind::Cast(to, inner) if matches!(to.as_str(), "object" | "array") => {
                self.hold(inner, wanted)
            }
            ExprKind::Array(items) => self.array(e, items, wanted),
            ExprKind::Property(..) | ExprKind::Index(..) => self.inside(e),
            ExprKind::StaticCall(class, method, arguments) => {
                match self.made_by_class(e, class, method, arguments)? {
                    Some(held) => Ok(held),
                    None => self.value(e).map(Held::Value),
                }
            }
            _ => match self.expression(e, wanted) {
                Ok(code) => Ok(Held::Value(code)),
                Err(stop) => Err(stop),
            },
        }
    }

    /// A list or a record written with its values.
    fn array(&mut self, e: &Expr, items: &[ArrayItem], wanted: Option<&Ty>) -> Done<Held> {
        if items.iter().any(|i| i.spread) {
            return stop(e, "it puts the elements of a list inside another one");
        }
        if items.is_empty() {
            return Ok(match wanted {
                Some(Ty::Object(..)) => Held::Fields(Fields::default()),
                Some(Ty::List(of)) => Held::Value(
                    Code::free(format!("Vec::<{}>::new()", of.name()), Ty::List(of.clone())).with(EMPTY),
                ),
                _ => Held::Value(Code::free("Vec::new()", Ty::List(Box::new(Ty::Unknown))).with(EMPTY)),
            });
        }
        let before = self.so_far();
        if items.iter().all(|i| i.key.is_none()) {
            let of = match wanted {
                Some(Ty::List(of)) => Some((**of).clone()),
                _ => None,
            };
            let mut values = Vec::with_capacity(items.len());
            let mut ty = of.clone().unwrap_or(Ty::Unknown);
            for item in items {
                let held = self.hold(&item.value, of.as_ref())?;
                let value = self.settle(&item.value, &held, of.as_ref())?;
                ty = match ty.both(&value.ty) {
                    Some(both) if of.is_none() => both,
                    Some(_) => ty,
                    None => return stop(&item.value, "a list has elements of different types"),
                };
                values.push((&item.value, value));
            }
            if self.so_far() != before && values.len() > 1 {
                return stop(e, MEANWHILE);
            }
            let mut written = Vec::with_capacity(values.len());
            for (at, value) in values {
                written.push(self.fitted(at, &value, &ty)?.own());
            }
            return Ok(Held::Value(Code::free(
                format!("vec![{}]", written.join(", ")),
                Ty::List(Box::new(ty)),
            )));
        }
        let mut fields = Fields::default();
        for item in items {
            let key = item.key.as_ref().and_then(|k| self.program.fixed(self.class, k));
            let Some(Fixed::Text(key)) = key else {
                return stop(&item.value, "a record has a key that is worked out or a number");
            };
            let ty = match wanted {
                Some(Ty::Object(_, fields)) => fields
                    .iter()
                    .find(|f| f.source == key)
                    .map(|f| Ty::of_field(f, false)),
                _ => None,
            };
            let ty = match ty {
                Some(Ty::Opt(inner)) => Some(*inner),
                other => other,
            };
            let held = self.hold(&item.value, ty.as_ref())?;
            fields.set(&key, held);
        }
        if self.so_far() != before && fields.list.len() > 1 {
            return stop(e, MEANWHILE);
        }
        Ok(Held::Fields(fields))
    }

    /// What is inside something: a field of a record, a column of a row or an element with a name.
    fn inside(&mut self, e: &Expr) -> Done<Held> {
        if let Some(code) = path(e).and_then(|p| self.known.there.get(&p)) {
            return Ok(Held::Value(code.clone()));
        }
        let (base, field) = match &e.kind {
            ExprKind::Property(base, field) => (base, field.clone()),
            ExprKind::Index(base, Some(index)) => match self.program.fixed(self.class, index) {
                Some(Fixed::Text(key)) => (base, key),
                _ => return stop(e, "it looks for an element by a key that is worked out"),
            },
            _ => return stop(e, "it looks for an element of a list that is being filled"),
        };
        if let ExprKind::Var(php) = &base.kind {
            match (php.as_str(), field.as_str()) {
                ("USER", "id") => return self.person(e).map(Held::Value),
                ("USER", _) => return stop(e, format!("it reads `{field}` of who is asking")),
                ("this", _) => return stop(e, format!("it uses `{field}`, which its object keeps")),
                ("CFG", _) => return stop(e, format!("it reads `{field}` of the installation")),
                ("PAGE" | "OUTPUT" | "SESSION" | "SITE" | "COURSE" | "DB" | "SCRIPT" | "FULLME", _) => {
                    return stop(
                        e,
                        format!("it uses the page or the session, `{}`", php.to_lowercase()),
                    );
                }
                _ => {}
            }
        }
        match self.hold(base, None)? {
            Held::Fields(fields) | Held::Message(fields) => {
                if let Some(held) = fields.get(&field).filter(|h| **h != Held::Unsure) {
                    return Ok(held.clone());
                }
                stop(e, format!("whether a record has `{field}` is not known here"))
            }
            Held::Thing(code) if field == "id" => Ok(Held::Value(code)),
            Held::Heard(carried) => self.heard(e, &carried, &field).map(Held::Value),
            Held::Value(base) => self.part(e, &base, &field).map(Held::Value),
            _ => stop(e, format!("it reads `{field}` of something that is not a row")),
        }
    }

    /// A part of a value.
    fn part(&self, e: &Expr, base: &Code, field: &str) -> Done<Code> {
        let piece = base.piece();
        let held = |name: &str, ty: Ty| {
            Ok(Code {
                how: if base.how == How::Free {
                    How::Free
                } else {
                    How::Held
                },
                ..Code::held(format!("{piece}.{name}"), ty)
            })
        };
        match &base.ty {
            Ty::Row(table) => match self.program.column(table, field) {
                Some((column, ty)) => {
                    held(&column, ty).map(|code| code.with(self.program.read(table, field)))
                }
                None => stop(e, format!("`{field}` is not a column of `{table}` any more")),
            },
            Ty::Object(name, fields) => match fields.iter().find(|f| f.source == field) {
                Some(found) => {
                    let ty = Ty::of_field(found, self.program.is_read(name));
                    let mut seen = Ty::seen_of_field(found);
                    if !matches!(ty, Ty::Opt(_)) {
                        seen.absent = Absent::Never;
                    }
                    held(&found.name, ty).map(|code| code.with(seen))
                }
                None => stop(e, format!("`{field}` is not one of the fields it takes")),
            },
            Ty::Course => match field {
                "id" => Ok(Code::free(format!("{piece}.id.as_uuid()"), Ty::Uuid)),
                "fullname" => held("full_name", Ty::Text).map(Code::exact),
                "shortname" => held("short_name", Ty::Text).map(Code::exact),
                "summary" => held("summary", Ty::Opt(Box::new(Ty::Text))),
                "idnumber" => {
                    held("code", Ty::Opt(Box::new(Ty::Text))).map(|code| code.missing(Absent::Zero))
                }
                "startdate" => {
                    held("starts_at", Ty::Opt(Box::new(Ty::Instant))).map(|code| code.missing(Absent::Zero))
                }
                "enddate" => {
                    held("ends_at", Ty::Opt(Box::new(Ty::Instant))).map(|code| code.missing(Absent::Zero))
                }
                "category" => Ok(Code::free(format!("{piece}.category.as_uuid()"), Ty::Uuid)),
                _ => stop(e, format!("it reads `{field}` of a course")),
            },
            Ty::Opt(_) | Ty::Null => stop(
                e,
                format!("it reads `{field}` of something that may not be there"),
            ),
            other => stop(e, format!("it reads `{field}` of {}", other.words())),
        }
    }

    /// Who asks.
    pub(super) fn person(&mut self, e: &Expr) -> Done<Code> {
        if !self.actor {
            return stop(e, "it uses who is asking, and nobody asks here");
        }
        self.errors
            .insert("`unauthenticated` for somebody who is not signed in".to_owned());
        Ok(Code::free("person(actor)?", Ty::Uuid).missing(Absent::Several))
    }

    /// Something of the event a listener received.
    fn heard(&mut self, e: &Expr, carried: &[(String, String)], property: &str) -> Done<Code> {
        let field = carried
            .iter()
            .find(|(had, _)| had == property)
            .map(|(_, field)| field);
        match (field, property) {
            (Some(field), _) if field.is_empty() => {
                Ok(Code::free("event.object", Ty::Opt(Box::new(Ty::Uuid))))
            }
            (Some(field), _) => {
                self.errors
                    .insert("`internal` for an event without what it should carry".to_owned());
                Ok(Code::free(format!("carried(event, {field:?})?"), Ty::Uuid))
            }
            (None, "userid") => Ok(Code::free("event.actor", Ty::Opt(Box::new(Ty::Uuid)))),
            (None, "timecreated") => Ok(Code::free("event.occurred_at", Ty::Instant)),
            _ => stop(e, format!("the event does not say its `{property}` now")),
        }
    }

    /// A value from what an expression gives: a record that was being put together becomes an object of its type.
    pub(super) fn settle(&mut self, e: &Expr, held: &Held, wanted: Option<&Ty>) -> Done<Code> {
        match held {
            Held::Value(code) | Held::Thing(code) => Ok(code.clone()),
            Held::Fields(fields) => {
                if !fields.sure() {
                    return stop(e, "what a record has depends on something that happened before");
                }
                let Some(Ty::Object(name, declared)) = wanted else {
                    return stop(e, "it gives a record that has no type");
                };
                let mut written = Vec::with_capacity(declared.len());
                for field in declared {
                    let ty = Ty::of_field(field, false);
                    let code = match fields.get(&field.source) {
                        Some(held) => {
                            let inner = match &ty {
                                Ty::Opt(inner) => inner,
                                other => other,
                            };
                            let code = self.settle(e, held, Some(inner))?;
                            self.fitted(e, &code, &ty)?.own()
                        }
                        None if field.optional => "None".to_owned(),
                        None => return stop(e, format!("the answer has no `{}`", field.source)),
                    };
                    written.push(if code == field.name {
                        code
                    } else {
                        format!("{}: {code}", field.name)
                    });
                }
                Ok(Code::free(
                    format!("messages::{name} {{ {} }}", written.join(", ")),
                    Ty::Object(name.clone(), declared.clone()),
                ))
            }
            Held::Unsure => stop(e, "what a record has depends on something that happened before"),
            _ => stop(e, "it gives something the platform made"),
        }
    }

    /// A value.
    pub(super) fn value(&mut self, e: &Expr) -> Done<Code> {
        self.value_as(e, None)
    }

    /// A value, where one of a type is wanted.
    pub(super) fn value_as(&mut self, e: &Expr, wanted: Option<&Ty>) -> Done<Code> {
        match &e.kind {
            ExprKind::Var(_)
            | ExprKind::New(..)
            | ExprKind::Array(_)
            | ExprKind::Property(..)
            | ExprKind::Index(..) => {
                let held = self.hold(e, wanted)?;
                self.settle(e, &held, wanted)
            }
            _ => self.expression(e, wanted),
        }
    }

    /// The value of an expression that is not a name.
    fn expression(&mut self, e: &Expr, wanted: Option<&Ty>) -> Done<Code> {
        if !matches!(e.kind, ExprKind::Template(_) | ExprKind::Float(_))
            && let Some(fixed) = self.program.fixed(self.class, e)
        {
            if matches!(&fixed, Fixed::Text(text) if is_statement(text)) {
                return stop(e, STATEMENT);
            }
            return match fixed {
                Fixed::Text(text) => match self.program.renamed(text) {
                    Ok(text) => Ok(Code::fixed(Fixed::Text(text))),
                    Err(why) => stop(e, why),
                },
                fixed => Ok(Code::fixed(fixed)),
            };
        }
        match &e.kind {
            ExprKind::Float(text) => decimal(e, text),
            ExprKind::Template(parts) => self.template(e, parts),
            ExprKind::Const(constant) => match SECONDS.iter().find(|(name, _)| name == constant) {
                Some((_, seconds)) => Ok(Code::fixed(Fixed::Int(*seconds))),
                None if self.program.constants.contains_key(constant) => stop(
                    e,
                    format!("what the constant `{constant}` holds depends on something"),
                ),
                None => stop(e, format!("it uses the constant `{constant}` of the platform")),
            },
            ExprKind::Binary(operator, left, right) => match operator.as_str() {
                "&&" | "||" => self.truth_value(e),
                "??" => self.otherwise(e, left, right, true),
                "." => self.template(e, &joined(e).into_iter().map(Part::Value).collect::<Vec<_>>()),
                "==" | "===" | "!=" | "!==" | "<" | ">" | "<=" | ">=" => {
                    self.compare(e, operator, left, right)
                }
                "+" | "-" | "*" | "%" | "/" => self.arithmetic(e, operator, left, right),
                _ => stop(e, format!("it uses the operator `{operator}`")),
            },
            ExprKind::Unary(operator, inner) => match operator.as_str() {
                "!" => self.truth_value(e),
                "-" => {
                    let value = self.value(inner)?;
                    match (&value.ty, &value.fixed) {
                        (Ty::Int, Some(Fixed::Int(number))) => {
                            Ok(Code::fixed(Fixed::Int(number.saturating_neg())))
                        }
                        (Ty::Int, _) => {
                            let opposite = format!("{}.saturating_neg()", value.piece());
                            Ok(Code::free(opposite, Ty::Int).exact())
                        }
                        (Ty::Decimal, _) => {
                            Ok(Code::operation(format!("-{}", value.piece()), Ty::Decimal).exact())
                        }
                        _ => stop(e, "it takes the opposite of something that is not a number"),
                    }
                }
                _ => stop(e, format!("it uses the operator `{operator}`")),
            },
            ExprKind::Ternary(condition, Some(then), otherwise) => {
                self.ternary(e, condition, then, otherwise, wanted)
            }
            ExprKind::Ternary(condition, None, otherwise) => self.otherwise(e, condition, otherwise, false),
            ExprKind::Cast(to, inner) => self.cast(e, to, inner),
            ExprKind::Call(function, arguments) => self.call(e, function, arguments),
            ExprKind::StaticCall(class, method, arguments) => self.static_call(e, class, method, arguments),
            ExprKind::MethodCall(object, method, arguments) => self.method_call(e, object, method, arguments),
            ExprKind::Assign(target, None, value) => {
                self.assign(target, None, value)?;
                self.assigned += 1;
                self.value_as(target, wanted)
            }
            ExprKind::Match(..) => stop(e, "it chooses among values with `match`"),
            ExprKind::Closure(_) => stop(e, "it gives a function to another one"),
            ExprKind::ClassConst(class, constant) if class.eq_ignore_ascii_case("static") => stop(
                e,
                format!("what `static::{constant}` holds depends on the class of the object"),
            ),
            ExprKind::ClassConst(class, constant) => stop(
                e,
                format!("it uses `{}::{constant}` of the platform", short(class)),
            ),
            ExprKind::StaticProperty(..) => stop(e, "it keeps something in a class"),
            ExprKind::Throw(_) => stop(e, "it fails in the middle of an expression"),
            ExprKind::Include(_) => stop(e, "it runs another file"),
            _ => stop(e, "the converter does not read this expression"),
        }
    }

    /// A text with values inside.
    fn template(&mut self, e: &Expr, parts: &[Part]) -> Done<Code> {
        let mut pattern = String::new();
        let mut given = String::new();
        let before = self.so_far();
        for part in parts {
            let (at, code) = match part {
                Part::Text(text) if is_statement(text) => return stop(e, STATEMENT),
                Part::Text(text) => {
                    pattern.push_str(&escaped(text));
                    continue;
                }
                Part::Value(value) => (value, self.value(value)?),
            };
            if code.seen().shown {
                return stop(at, super::calls::FOR_A_PAGE);
            }
            match (&code.fixed, &code.ty) {
                (Some(Fixed::Text(text)), _) => pattern.push_str(&escaped(text)),
                (Some(Fixed::Int(number)), _) => pattern.push_str(&number.to_string()),
                (_, Ty::Text | Ty::Int | Ty::Uuid) => {
                    let is_name = code.text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                    if is_name {
                        pattern.push_str(&format!("{{{}}}", code.text));
                    } else {
                        pattern.push_str("{}");
                        given.push_str(&format!(", {}", code.text));
                    }
                }
                (_, ty) => return stop(at, format!("it puts {} inside a text", ty.words())),
            }
        }
        if given.is_empty() && !pattern.contains('{') {
            return stop(e, "a text is made of nothing");
        }
        if self.so_far() != before {
            return stop(e, MEANWHILE);
        }
        Ok(Code::free(format!("format!(\"{pattern}\"{given})"), Ty::Text).exact())
    }

    /// A value, or another one when it is not there; without `null_only`, also when it counts as false.
    fn otherwise(&mut self, e: &Expr, left: &Expr, right: &Expr, null_only: bool) -> Done<Code> {
        if null_only
            && let Some((name, field)) = path(left).as_deref().and_then(|p| p.split_once("->"))
            && let Some(Held::Fields(fields)) = self.known.variables.get(name).map(|v| &v.held)
            && fields.get(field).is_none()
        {
            return self.value(right);
        }
        let value = self.value(left)?;
        let absent = value.seen().absent;
        if null_only {
            match absent {
                Absent::Never | Absent::False | Absent::Zero => return Ok(value),
                Absent::Null => {}
                Absent::Several | Absent::Unsaid => {
                    return stop(e, "it is not known whether something may not be there");
                }
            }
        }
        let Ty::Opt(inner) = value.ty.clone() else {
            return match value.ty {
                Ty::Null => self.value(right),
                Ty::Uuid | Ty::Instant | Ty::Row(_) | Ty::Course if absent == Absent::Never => Ok(value),
                _ => stop(e, "it takes another value when this one is empty or zero"),
            };
        };
        if !null_only && !matches!(*inner, Ty::Uuid | Ty::Instant | Ty::Row(_) | Ty::Course) {
            return stop(e, "it takes another value when this one is empty or zero");
        }
        let before = std::mem::replace(&mut self.unsettled, true);
        let other = self.value_as(right, Some(&inner));
        self.unsettled = before;
        let other = other?;
        if other.ty == Ty::Null {
            return Ok(value);
        }
        if matches!(other.ty, Ty::Opt(_)) {
            let other = self.fitted(right, &other, &value.ty)?;
            return if waits(&other.text) {
                stop(e, "the other value is asked for only when the first is not there")
            } else {
                let seen = Seen {
                    absent: other.seen().absent,
                    exact: value.seen().exact && other.seen().exact,
                    ..Seen::default()
                };
                Ok(Code::free(format!("{}.or({})", piece_of(&value), other.own()), value.ty).with(seen))
            };
        }
        let other = self.fitted(right, &other, &inner)?;
        let seen = Seen {
            absent: Absent::Never,
            exact: value.seen().exact && other.seen().exact,
            ..Seen::default()
        };
        let borrowed = value.lend();
        let is_lent = !inner.is_copy() && value.how != How::Free;
        if is_lent && other.fixed.is_some() && *inner == Ty::Text {
            let text = if other.fixed == Some(Fixed::Text(String::new())) {
                format!("{borrowed}.unwrap_or_default()")
            } else {
                format!("{borrowed}.unwrap_or({})", other.text)
            };
            return Ok(Code::lent(text, *inner).with(seen));
        }
        let holder = if value.how == How::Free || inner.is_copy() {
            value.piece()
        } else {
            value.own()
        };
        let text = if waits(&other.text) {
            let name = self.made("there");
            return Ok(Code::operation(
                format!(
                    "if let Some({name}) = {holder} {{ {name} }} else {{ {} }}",
                    other.own()
                ),
                *inner,
            )
            .with(seen));
        } else if other.fixed == Some(Fixed::Bool(false))
            || other.fixed == Some(Fixed::Int(0))
            || other.fixed == Some(Fixed::Text(String::new()))
            || other.text.starts_with("Vec::")
        {
            format!("{holder}.unwrap_or_default()")
        } else if other.fixed.is_some() && other.ty.is_copy() || other.how != How::Free && other.ty.is_copy()
        {
            format!("{holder}.unwrap_or({})", other.text)
        } else {
            format!("{holder}.unwrap_or_else(|| {})", other.own())
        };
        Ok(Code::free(text, *inner).with(seen))
    }

    /// One of two values.
    fn ternary(
        &mut self,
        e: &Expr,
        condition: &Expr,
        then: &Expr,
        otherwise: &Expr,
        wanted: Option<&Ty>,
    ) -> Done<Code> {
        let test = self.test(condition)?;
        match test.always() {
            Some(true) => return self.value_as(then, wanted),
            Some(false) => return self.value_as(otherwise, wanted),
            None => {}
        }
        let before = std::mem::replace(&mut self.unsettled, true);
        let known = self.known.clone();
        self.holds(&test);
        let first = self.value_as(then, wanted);
        self.known.clone_from(&known);
        if let Some(asked) = test.alone() {
            self.absent(&asked);
        }
        let turned = if let super::condition::Test::Absent(asked) = &test {
            Some(asked.clone())
        } else {
            None
        };
        if let Some(asked) = &turned {
            self.known.there.insert(asked.path.clone(), asked.found());
        }
        let second = self.value_as(otherwise, wanted);
        self.known = known;
        self.unsettled = before;
        let (first, second) = (first?, second?);
        if first.fixed == Some(Fixed::Bool(true)) && second.fixed == Some(Fixed::Bool(false)) {
            return self.truth_value(condition);
        }
        let Some(ty) = wanted.cloned().or_else(|| widest(&first, &second)) else {
            return stop(e, "it chooses between values of different types");
        };
        let first = self.fitted(then, &first, &ty)?;
        let second = self.fitted(otherwise, &second, &ty)?;
        let lent = !ty.is_copy() && first.how == How::Lent && second.how == How::Lent;
        let give = |code: &Code| if lent { code.text.clone() } else { code.own() };
        let (mut condition, mut then, mut otherwise) = match turned {
            Some(asked) => (
                format!("let Some({}) = {}", asked.name, asked.source),
                give(&second),
                give(&first),
            ),
            None => (test.code(), give(&first), give(&second)),
        };
        unnamed(&mut condition, |name| uses(&then, name));
        if let Some(holds) = denied(&condition) {
            condition = holds.to_owned();
            std::mem::swap(&mut then, &mut otherwise);
        }
        if ty == Ty::Int && !condition.contains("let ") && [then.as_str(), &otherwise] == ["1", "0"] {
            return Ok(Code::free(format!("i64::from({condition})"), ty));
        }
        let chosen = format!("if {condition} {{ {then} }} else {{ {otherwise} }}");
        let seen = Seen {
            lone: false,
            ..first.seen().or(second.seen())
        };
        let mut code = Code::operation(chosen, ty).with(seen);
        if lent {
            code.how = How::Lent;
        }
        Ok(code)
    }

    /// A comparison.
    fn compare(&mut self, e: &Expr, operator: &str, left: &Expr, right: &Expr) -> Done<Code> {
        let against_nothing = nothing(left).is_some() || nothing(right).is_some();
        if against_nothing && matches!(operator, "==" | "===" | "!=" | "!==") {
            return self.truth_value(e);
        }
        let a = self.value(left)?;
        let before = self.so_far();
        let b = self.value(right)?;
        if self.is_meanwhile(before, left, &a) {
            return stop(e, MEANWHILE);
        }
        let strict = matches!(operator, "===" | "!==");
        if strict && !is_same_kind(&a, &b) {
            return stop(
                e,
                "it compares two values with their types, and one of them is not certain",
            );
        }
        let operator = match operator {
            "===" => "==",
            "!==" => "!=",
            other => other,
        };
        let found = match with_zero(e, operator, strict, &a, &b)?.or_else(|| with_yes(operator, &a, &b)) {
            None if !strict => loosely(e, operator, &a, &b)?,
            found => found,
        };
        if let Some(code) = found {
            return Ok(code);
        }
        let Some((a, b)) = self.alike(&a, &b) else {
            return stop(e, format!("it compares {} with {}", a.ty.words(), b.ty.words()));
        };
        let orders = matches!(operator, "<" | ">" | "<=" | ">=");
        let base = match &a.ty {
            Ty::Opt(inner) => (**inner).clone(),
            other => other.clone(),
        };
        let fits = match base {
            Ty::Uuid | Ty::Text | Ty::Bool => !orders,
            Ty::Int | Ty::Decimal | Ty::Instant => true,
            _ => false,
        };
        if !fits || orders && matches!(a.ty, Ty::Opt(_)) && base != Ty::Instant {
            return stop(e, format!("it compares {} with {}", a.ty.words(), b.ty.words()));
        }
        let contrary = match operator {
            "==" => "!=",
            "!=" => "==",
            "<" => ">=",
            ">" => "<=",
            "<=" => ">",
            _ => "<",
        };
        let side = |code: &Code| {
            let text = if code.ty.is_copy() || code.ty == Ty::Text {
                code.text.clone()
            } else {
                code.lend()
            };
            if code.whole { text } else { format!("({text})") }
        };
        let is_lent = |one: &Code, other: &Code| {
            let is_text = one.ty == Ty::Text && one.fixed.is_none() && other.fixed.is_none();
            is_text && one.how == How::Lent && other.how != How::Lent
        };
        let empty = |code: &Code| matches!(&code.fixed, Some(Fixed::Text(text)) if text.is_empty());
        for (value, other) in [(&a, &b), (&b, &a)] {
            if empty(other) && value.ty == Ty::Text {
                let value = value.piece();
                let (is, is_not) = (format!("{value}.is_empty()"), format!("!{value}.is_empty()"));
                return Ok(if operator == "==" {
                    Code::condition(is, is_not)
                } else {
                    Code::condition(is_not, is)
                });
            }
        }
        let first = if is_lent(&a, &b) { "*" } else { "" }.to_owned() + &side(&a);
        let second = if is_lent(&b, &a) { "*" } else { "" }.to_owned() + &side(&b);
        Ok(Code::condition(
            format!("{first} {operator} {second}"),
            format!("{first} {contrary} {second}"),
        ))
    }

    /// Two values with one type.
    fn alike(&self, a: &Code, b: &Code) -> Option<(Code, Code)> {
        if a.ty == b.ty {
            return Some((a.clone(), b.clone()));
        }
        let optional = |code: &Code, ty: &Ty| -> Option<Code> {
            let Ty::Opt(inner) = ty else { return None };
            let inside = self.program.shaped(code, inner).ok()?;
            Some(Code::free(
                format!(
                    "Some({})",
                    if inner.is_copy() {
                        inside.text
                    } else {
                        inside.lend()
                    }
                ),
                ty.clone(),
            ))
        };
        if matches!(a.ty, Ty::Opt(_)) && !matches!(b.ty, Ty::Opt(_)) {
            return Some((a.clone(), optional(b, &a.ty)?));
        }
        if matches!(b.ty, Ty::Opt(_)) && !matches!(a.ty, Ty::Opt(_)) {
            return Some((optional(a, &b.ty)?, b.clone()));
        }
        match (&a.ty, &b.ty) {
            (Ty::Int, Ty::Decimal) => Some((self.program.shaped(a, &b.ty).ok()?, b.clone())),
            (Ty::Decimal, Ty::Int) => Some((a.clone(), self.program.shaped(b, &a.ty).ok()?)),
            _ => None,
        }
    }

    /// An operation of two numbers, or of an instant and some seconds. What is worked out may come from outside: it stays
    /// at the end of its range in place of leaving it.
    fn arithmetic(&mut self, e: &Expr, operator: &str, left: &Expr, right: &Expr) -> Done<Code> {
        let a = self.value(left)?;
        let before = self.so_far();
        let b = self.value(right)?;
        if self.is_meanwhile(before, left, &a) {
            return stop(e, MEANWHILE);
        }
        let divides = matches!(operator, "/" | "%");
        if divides {
            let safe = matches!(b.fixed, Some(Fixed::Int(number)) if number > 0);
            if operator == "/" || a.ty != Ty::Int || !safe {
                return stop(e, "it divides, which gives a number with decimals");
            }
            return Ok(Code::operation(format!("{} % {}", a.piece(), b.text), Ty::Int).exact());
        }
        match (&a.ty, &b.ty) {
            (Ty::Int, Ty::Int) | (Ty::Decimal, Ty::Decimal) => Ok(worked_out(operator, &a, &b)),
            (Ty::Int, Ty::Decimal) => {
                let a = self.fitted(left, &a, &Ty::Decimal)?;
                Ok(worked_out(operator, &a, &b))
            }
            (Ty::Decimal, Ty::Int) => {
                let b = self.fitted(right, &b, &Ty::Decimal)?;
                Ok(worked_out(operator, &a, &b))
            }
            (Ty::Instant, Ty::Int) if matches!(operator, "+" | "-") => {
                let seconds = match (operator, &b.fixed) {
                    ("+", _) => b.text.clone(),
                    (_, Some(_)) => format!("-{}", b.piece()),
                    _ => format!("{}.saturating_neg()", b.piece()),
                };
                Ok(Code::free(format!("later({}, {seconds})", a.text), Ty::Instant).exact())
            }
            (Ty::Int, Ty::Instant) if operator == "+" => {
                Ok(Code::free(format!("later({}, {})", b.text, a.text), Ty::Instant).exact())
            }
            (Ty::Instant, Ty::Instant) if operator == "-" => {
                Ok(Code::free(format!("between({}, {})", b.text, a.text), Ty::Int).exact())
            }
            _ => stop(
                e,
                format!(
                    "it works out something with {} and {}",
                    a.ty.words(),
                    b.ty.words()
                ),
            ),
        }
    }

    /// A value with another type.
    fn cast(&mut self, e: &Expr, to: &str, inner: &Expr) -> Done<Code> {
        if to == "bool" {
            return self.truth_value(inner);
        }
        let value = self.value(inner)?;
        match (to, &value.ty) {
            ("int", Ty::Int | Ty::Uuid | Ty::Instant) | ("string", Ty::Text) | ("float", Ty::Decimal) => {
                Ok(value.exact())
            }
            ("int", Ty::Bool) => self.fitted(inner, &value, &Ty::Int).map(Code::exact),
            ("string", Ty::Int | Ty::Uuid) => self.fitted(inner, &value, &Ty::Text).map(Code::exact),
            ("float", Ty::Int) => self.fitted(inner, &value, &Ty::Decimal).map(Code::exact),
            _ => stop(e, format!("it makes `{to}` of {}", value.ty.words())),
        }
    }
}

/// An addition, a subtraction or a multiplication of two numbers of the same type. The one of two fixed numbers is worked
/// out here.
fn worked_out(operator: &str, a: &Code, b: &Code) -> Code {
    if let (Some(Fixed::Int(first)), Some(Fixed::Int(second))) = (&a.fixed, &b.fixed) {
        return Code::fixed(Fixed::Int(match operator {
            "+" => first.saturating_add(*second),
            "-" => first.saturating_sub(*second),
            _ => first.saturating_mul(*second),
        }));
    }
    let name = match operator {
        "+" => "add",
        "-" => "sub",
        _ => "mul",
    };
    let (first, second) = if a.fixed.is_some() && operator != "-" {
        (b, a)
    } else {
        (a, b)
    };
    let first_text = if first.ty == Ty::Int && first.fixed.is_some() {
        Code::free(format!("{}_i64", first.text), Ty::Int).piece()
    } else {
        first.piece()
    };
    Code::free(
        format!("{first_text}.saturating_{name}({})", second.text),
        a.ty.clone(),
    )
    .exact()
}

/// The type that holds two values, a `false` beside something else being its absence.
fn widest(first: &Code, second: &Code) -> Option<Ty> {
    let none = Ty::Null;
    let of = |code: &Code, other: &Code| {
        if code.fixed == Some(Fixed::Bool(false)) && other.ty != Ty::Bool {
            none.clone()
        } else {
            code.ty.clone()
        }
    };
    of(first, second)
        .both(&of(second, first))
        .filter(|ty| !ty.is_open())
}

/// Whether two values had in the plugin the same type for certain, and the same when they were not there.
fn is_same_kind(a: &Code, b: &Code) -> bool {
    let kind = |ty: &Ty| match ty {
        Ty::Opt(inner) => simple(inner),
        other => simple(other),
    };
    let (one, another) = (a.seen(), b.seen());
    let absent = match (one.absent, another.absent) {
        (Absent::Never, _) | (_, Absent::Never) => true,
        (one, another) => one == another && one != Absent::Several,
    };
    one.exact && another.exact && absent && kind(&a.ty).is_some() && kind(&a.ty) == kind(&b.ty)
}

/// Whether a text says a number, which makes two of them equal when their numbers are.
fn is_number(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty()
        && (text.parse::<f64>().is_ok() || text.starts_with(|c: char| c.is_ascii_digit() || c == '.'))
}

/// The last part of the name of a class.
pub(super) fn short(class: &str) -> &str {
    class.rsplit('\\').next().unwrap_or(class)
}

/// Whether some code waits for something or may fail.
fn waits(text: &str) -> bool {
    super::out::awaits(text) || super::out::may_fail(text) || text.contains(ASKS)
}

/// A comparison of what may not be there with zero, which is what it was then; nothing when it is not that.
fn with_zero(e: &Expr, operator: &str, strict: bool, a: &Code, b: &Code) -> Done<Option<Code>> {
    let zero = |code: &Code| code.fixed == Some(Fixed::Int(0));
    for (value, other, turned) in [(a, b, false), (b, a, true)] {
        let may_not_be = matches!(&value.ty, Ty::Opt(inner) if matches!(**inner, Ty::Uuid | Ty::Instant));
        if may_not_be && zero(other) {
            if strict && value.seen().absent != Absent::Zero {
                return stop(
                    e,
                    "it tells nothing, no and zero apart, and what this had is not known",
                );
            }
            let probe = value.piece();
            let there = match (operator, turned) {
                (">", false) | ("<", true) | ("!=", _) => true,
                ("==", _) | ("<=", false) | (">=", true) => false,
                _ => return stop(e, "it compares an instant with zero in a way that is not certain"),
            };
            let mut code = Code::condition(format!("{probe}.is_some()"), format!("{probe}.is_none()"));
            if !there {
                code = Code::condition(format!("{probe}.is_none()"), format!("{probe}.is_some()"));
            }
            code.whole = true;
            return Ok(Some(code));
        }
    }
    Ok(None)
}

/// A comparison with yes or no; nothing when it is not that.
fn with_yes(operator: &str, a: &Code, b: &Code) -> Option<Code> {
    if a.ty == Ty::Bool || b.ty == Ty::Bool {
        let (value, fixed) = if a.fixed.is_some() { (b, a) } else { (a, b) };
        let on = match &fixed.fixed {
            Some(Fixed::Bool(on)) => Some(*on),
            Some(Fixed::Int(number @ (0 | 1))) => Some(*number == 1),
            _ => None,
        };
        if let (Some(on), Ty::Bool, true) = (on, &value.ty, matches!(operator, "==" | "!=")) {
            let same = on == (operator == "==");
            let contrary = value
                .contrary
                .clone()
                .unwrap_or_else(|| format!("!{}", value.piece()));
            return Some(if same {
                value.clone()
            } else {
                Code::condition(contrary, value.text.clone())
            });
        }
    }
    None
}

/// A comparison that does not look at the types, where one of its values is a text or may not be there; nothing when
/// the types of both say it all.
fn loosely(e: &Expr, operator: &str, a: &Code, b: &Code) -> Done<Option<Code>> {
    let base = |ty: &Ty| match ty {
        Ty::Opt(inner) => (**inner).clone(),
        other => other.clone(),
    };
    let is_text = base(&a.ty) == Ty::Text && base(&b.ty) == Ty::Text;
    let is_open = |code: &Code| matches!(&code.ty, Ty::Opt(inner) if matches!(**inner, Ty::Text | Ty::Int | Ty::Decimal | Ty::Bool));
    if !is_text && !is_open(a) && !is_open(b) {
        return Ok(None);
    }
    let (value, fixed) = if a.fixed.is_some() { (b, a) } else { (a, b) };
    let same = match operator {
        "==" => true,
        "!=" => false,
        _ => return stop(e, "it puts in order values that may not be there, or texts"),
    };
    let is_nothing = match (&fixed.fixed, base(&value.ty)) {
        (Some(Fixed::Text(text)), Ty::Text) if !is_number(text) => text.is_empty(),
        (Some(Fixed::Int(number)), Ty::Int | Ty::Decimal) => *number == 0,
        (Some(Fixed::Text(_)) | None, Ty::Text) => {
            return stop(
                e,
                "it compares texts that may be numbers without looking at their types",
            );
        }
        (Some(Fixed::Bool(_) | Fixed::Int(0 | 1)), Ty::Bool) => {
            return stop(e, "it compares yes, no and nothing");
        }
        _ => return stop(e, "it compares two values that may not be there"),
    };
    if !is_nothing {
        return Ok(None);
    }
    let piece = value.piece();
    let (is, is_not) = match (&value.ty, base(&value.ty)) {
        (Ty::Opt(_), Ty::Text) => {
            let is = format!("{}.is_none_or(str::is_empty)", value.lend());
            (is.clone(), format!("!{is}"))
        }
        (Ty::Opt(_), Ty::Decimal) => (
            format!("{piece}.is_none_or(|n| n.is_zero())"),
            format!("{piece}.is_some_and(|n| !n.is_zero())"),
        ),
        (Ty::Opt(_), _) => (
            format!("{piece}.is_none_or(|n| n == 0)"),
            format!("{piece}.is_some_and(|n| n != 0)"),
        ),
        _ => return Ok(None),
    };
    Ok(Some(if same {
        Code::condition(is, is_not)
    } else {
        Code::condition(is_not, is)
    }))
}

/// A value to be used up before a dot.
fn piece_of(value: &Code) -> String {
    if value.ty.is_copy() || value.how == How::Free {
        value.piece()
    } else {
        value.own()
    }
}

/// A fixed text inside a pattern.
fn escaped(text: &str) -> String {
    let quoted = format!("{text:?}");
    quoted[1..quoted.len() - 1].replace('{', "{{").replace('}', "}}")
}

/// The pieces of a text that is put together.
fn joined(e: &Expr) -> Vec<Expr> {
    match &e.kind {
        ExprKind::Binary(operator, left, right) if operator == "." => {
            let mut pieces = joined(left);
            pieces.extend(joined(right));
            pieces
        }
        ExprKind::Template(parts) => parts
            .iter()
            .map(|part| match part {
                Part::Text(text) => Expr {
                    kind: ExprKind::Text(text.clone()),
                    span: e.span,
                },
                Part::Value(value) => value.clone(),
            })
            .collect(),
        _ => vec![e.clone()],
    }
}

/// A number with decimals, exact.
fn decimal(e: &Expr, text: &str) -> Done<Code> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits = format!("{whole}{part}");
    match digits.parse::<i64>() {
        Ok(number) if part.len() <= 18 && !text.contains(['e', 'E']) => Ok(Code::free(
            format!(
                "Decimal::new({}, {})",
                crate::write::text::whole(&number),
                part.len()
            ),
            Ty::Decimal,
        )),
        _ => stop(e, "it uses a number that is not exact"),
    }
}

/// Why a text that is part of a statement is not one to keep: it names the tables and the columns of before.
const STATEMENT: &str = "it puts together a statement of the database";

/// Whether a text is part of a statement of the database.
fn is_statement(text: &str) -> bool {
    const STARTS: [&str; 13] = [
        "SELECT ",
        "INSERT INTO ",
        "UPDATE {",
        "DELETE FROM ",
        "FROM {",
        "JOIN {",
        "INNER JOIN ",
        "LEFT JOIN ",
        "ORDER BY ",
        "GROUP BY ",
        "CASE WHEN ",
        "UNION ",
        "WHERE ",
    ];
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ") + " ";
    let words = words.trim_start_matches(|c: char| !c.is_alphanumeric());
    STARTS.iter().any(|start| words.starts_with(start))
        || ["FROM {", "JOIN {", "INTO {", "UPDATE {"]
            .iter()
            .any(|part| words.contains(part))
}
