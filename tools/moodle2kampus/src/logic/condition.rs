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

//! The conditions of a function: what each says of the values it looks at, so that what may not be there has a name of its
//! own once it is known to be.

use super::body::{Body, Done, Held, stop};
use super::out::{awaits, may_fail};
use super::value::{Absent, Code, Fixed, How, Seen, Ty};
use crate::model::name;
use crate::php::{Expr, ExprKind};

/// Something that may not be there and that a condition looks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Asked {
    /// What it is in the plugin: a variable, or one and its field.
    pub(super) path: String,
    /// The name it has when it is there.
    pub(super) name: String,
    /// The expression that holds it or not, to look at it.
    pub(super) source: String,
    /// The same, before a dot.
    probe: String,
    /// Its type when it is there.
    pub(super) ty: Ty,
    /// How the name holds it.
    how: How,
    /// What is known of it.
    pub(super) seen: Seen,
}

impl Asked {
    /// It, when it is there.
    pub(super) fn found(&self) -> Code {
        let code = Code {
            how: self.how,
            ..Code::held(self.name.clone(), self.ty.clone())
        };
        code.with(Seen {
            absent: Absent::Never,
            ..self.seen
        })
    }

    /// Itself, given to the name and not lent, where nothing uses it after.
    pub(super) fn given(&self) -> Self {
        let mut given = self.clone();
        if let Some(source) = self.source.strip_prefix('&')
            && !source.contains('.')
        {
            source.clone_into(&mut given.source);
            given.how = How::Held;
        }
        given
    }
}

/// A part of a condition, which holds when they all do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Part {
    /// Something is so.
    Is(Code),
    /// Something is there.
    There(Asked),
}

/// A condition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Test {
    /// All its parts hold; with its contrary, when it is not that of each part.
    All(Vec<Part>, Option<String>),
    /// Something is not there.
    Absent(Asked),
}

impl Test {
    /// A condition that is only a value.
    fn is(code: Code) -> Self {
        Self::All(vec![Part::Is(code)], None)
    }

    /// A condition with one answer.
    fn sure(answer: bool) -> Self {
        Self::is(Code::fixed(Fixed::Bool(answer)))
    }

    /// Its answer, when it is always the same.
    pub(super) fn always(&self) -> Option<bool> {
        let Self::All(parts, _) = self else { return None };
        let fixed = |part: &Part| match part {
            Part::Is(Code {
                fixed: Some(Fixed::Bool(value)),
                ..
            }) => Some(*value),
            _ => None,
        };
        if parts.iter().any(|p| fixed(p) == Some(false)) {
            return Some(false);
        }
        parts.iter().all(|p| fixed(p) == Some(true)).then_some(true)
    }

    /// Its code after `if`, which gives a name to what is there.
    pub(super) fn code(&self) -> String {
        match self {
            Self::Absent(asked) => format!("{}.is_none()", asked.probe),
            Self::All(parts, _) => {
                let parts: Vec<&Part> = parts
                    .iter()
                    .filter(|p| !matches!(p, Part::Is(c) if c.fixed == Some(Fixed::Bool(true))))
                    .collect();
                let single = parts.len() == 1;
                let written: Vec<String> = parts
                    .iter()
                    .map(|part| match part {
                        Part::Is(code) if single || !code.text.contains("||") => code.text.clone(),
                        Part::Is(code) => format!("({})", code.text),
                        Part::There(asked) => format!("let Some({}) = {}", asked.name, asked.source),
                    })
                    .collect();
                written.join(" && ")
            }
        }
    }

    /// Its value as an expression, which gives no name to anything; none when a part needs the name of another.
    fn value(&self) -> Option<Code> {
        let Self::All(parts, contrary) = self else {
            let Self::Absent(asked) = self else { return None };
            return Some(is_there(&asked.probe).turned());
        };
        if let ([Part::There(_), Part::Is(_)], Some(contrary)) = (parts.as_slice(), contrary) {
            return Some(Code::condition(opposite(contrary), contrary.clone()));
        }
        if let Some(code) = Self::of_what_is_there(parts) {
            return Some(code);
        }
        let mut pieces: Vec<Code> = Vec::new();
        for part in parts {
            match part {
                Part::Is(code) => {
                    let named = parts.iter().any(
                        |p| matches!(p, Part::There(a) if super::out::uses(&code.text, &a.name) && a.probe != a.name),
                    );
                    if named {
                        return None;
                    }
                    pieces.push(code.clone());
                }
                Part::There(asked) => pieces.push(is_there(&asked.probe)),
            }
        }
        let names: Vec<&str> = self.there().iter().map(|a| a.name.as_str()).collect();
        let hidden = parts.iter().any(
            |p| matches!(p, Part::Is(code) if names.iter().any(|name| super::out::uses(&code.text, name))),
        );
        if hidden {
            return None;
        }
        if let [only] = pieces.as_slice() {
            return Some(only.clone());
        }
        let text = pieces.iter().map(|p| beside(p, "||")).collect::<Vec<_>>();
        let contrary = pieces
            .iter()
            .map(|p| beside(&p.turned(), "&&"))
            .collect::<Vec<_>>();
        Some(Code::condition(text.join(" && "), contrary.join(" || ")))
    }

    /// Something that is there and what is so of it, as a value; none when it is another thing.
    fn of_what_is_there(parts: &[Part]) -> Option<Code> {
        let [Part::There(asked), others @ ..] = parts else {
            return None;
        };
        let mut found: Vec<&Code> = Vec::new();
        for part in others {
            match part {
                Part::Is(code) if !may_fail(&code.text) && !awaits(&code.text) => found.push(code),
                _ => return None,
            }
        }
        if !found.iter().any(|code| super::out::uses(&code.text, &asked.name)) {
            return None;
        }
        let lent = if asked.source.starts_with('&') {
            ".as_ref()"
        } else {
            ""
        };
        let on = format!("{}{lent}", asked.probe);
        let all: Vec<String> = found.iter().map(|c| beside(c, "||")).collect();
        let any: Vec<String> = found.iter().map(|c| beside(&c.turned(), "&&")).collect();
        let mut code = Code::condition(
            format!("{on}.is_some_and(|{}| {})", asked.name, all.join(" && ")),
            format!("{on}.is_none_or(|{}| {})", asked.name, any.join(" || ")),
        );
        code.whole = true;
        Some(code)
    }

    /// The contrary; none when it cannot be said without the name of something.
    fn not(self) -> Option<Self> {
        match self {
            Self::Absent(asked) => Some(Self::All(vec![Part::There(asked)], None)),
            Self::All(parts, contrary) => {
                if let [Part::There(asked)] = parts.as_slice() {
                    return Some(Self::Absent(asked.clone()));
                }
                if let Some(contrary) = contrary {
                    let turned = opposite(&contrary);
                    return Some(Self::is(Code::condition(contrary, turned)));
                }
                let code = Self::All(parts, None).value()?;
                Some(Self::is(code.turned()))
            }
        }
    }

    /// What it says to be there.
    pub(super) fn there(&self) -> Vec<&Asked> {
        match self {
            Self::All(parts, _) => parts
                .iter()
                .filter_map(|p| match p {
                    Part::There(asked) => Some(asked),
                    Part::Is(_) => None,
                })
                .collect(),
            Self::Absent(_) => Vec::new(),
        }
    }

    /// What is not there when it does not hold.
    pub(super) fn alone(&self) -> Option<Asked> {
        match self {
            Self::All(parts, None) => match parts.as_slice() {
                [Part::There(asked)] => Some(asked.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    /// Its parts, to go with others.
    fn parts(self) -> Vec<Part> {
        match self {
            Self::All(parts, _) => parts,
            Self::Absent(asked) => vec![Part::Is(is_there(&asked.probe).turned())],
        }
    }
}

/// The contrary of a call, or what is denied.
fn opposite(text: &str) -> String {
    text.strip_prefix('!')
        .map_or_else(|| format!("!{text}"), ToOwned::to_owned)
}

/// Whether something is there, as a value.
fn is_there(probe: &str) -> Code {
    let mut code = Code::condition(format!("{probe}.is_some()"), format!("{probe}.is_none()"));
    code.whole = true;
    code
}

/// A condition beside others, between parentheses when an operator inside it would mix with theirs.
fn beside(code: &Code, operator: &str) -> String {
    if code.text.contains(operator) {
        format!("({})", code.text)
    } else {
        code.text.clone()
    }
}

impl Code {
    /// The contrary of a condition.
    fn turned(&self) -> Self {
        match (&self.fixed, &self.contrary) {
            (Some(Fixed::Bool(value)), _) => Self::fixed(Fixed::Bool(!value)),
            (_, Some(contrary)) => Self::condition(contrary.clone(), self.text.clone()),
            _ => Self::condition(format!("!{}", self.piece()), self.text.clone()),
        }
    }
}

/// What an expression names, when it is a variable or a field of one.
pub(super) fn path(e: &Expr) -> Option<String> {
    let of = |object: &Expr, field: &str| match &object.kind {
        ExprKind::Var(name) => Some(format!("{name}->{field}")),
        _ => None,
    };
    match &e.kind {
        ExprKind::Var(name) => Some(name.clone()),
        ExprKind::Property(object, field) => of(object, field),
        ExprKind::Index(base, Some(index)) => match &index.kind {
            ExprKind::Text(key) => of(base, key),
            _ => None,
        },
        _ => None,
    }
}

/// What an expression is when it is `null` or `false`.
pub(super) const fn nothing(e: &Expr) -> Option<Absent> {
    match e.kind {
        ExprKind::Null => Some(Absent::Null),
        ExprKind::Bool(false) => Some(Absent::False),
        _ => None,
    }
}

/// The contrary of the condition of an expression.
fn contrary(e: &Expr, test: Test) -> Done<Test> {
    test.not().map_or_else(
        || stop(e, "a condition is the contrary of several that go together"),
        Ok,
    )
}

/// Why a condition cannot be read.
const NOT_KNOWN: &str = "it is not known whether something may not be there";

/// Why a question with one answer cannot be read: somebody asked it because there was another one.
const ALWAYS: &str = "it asks whether something is there that always is now";

/// Why a comparison with nothing cannot be read.
const NOT_WHICH: &str = "it tells nothing, no and zero apart, and what this had is not known";

/// Why the truth of a number of a table cannot be read.
const AS_TEXT: &str = "a number with decimals counts as true or not by how it was written";

impl Body<'_, '_> {
    /// Reads a condition.
    pub(super) fn test(&mut self, e: &Expr) -> Done<Test> {
        match &e.kind {
            ExprKind::Unary(operator, inner) if operator == "!" => {
                let test = self.test(inner)?;
                contrary(e, test)
            }
            ExprKind::Binary(operator, left, right) if operator == "&&" => self.both(left, right),
            ExprKind::Binary(operator, left, right) if operator == "||" => self.either(e, left, right),
            ExprKind::Binary(operator, left, right)
                if matches!(operator.as_str(), "===" | "==" | "!==" | "!=")
                    && (nothing(left).is_some() || nothing(right).is_some()) =>
            {
                let (looked, nothing) = match (nothing(left), nothing(right)) {
                    (_, Some(nothing)) => (left, nothing),
                    (Some(nothing), None) => (right, nothing),
                    (None, None) => return stop(e, NOT_KNOWN),
                };
                let test = self.is_there(looked, nothing, operator.len() == 3)?;
                if operator.starts_with('!') {
                    Ok(test)
                } else {
                    contrary(e, test)
                }
            }
            ExprKind::Call(name, arguments) if name == "isset" => {
                let mut parts = Vec::new();
                for argument in arguments {
                    parts.extend(self.is_there(&argument.value, Absent::Null, true)?.parts());
                }
                Ok(Test::All(parts, None))
            }
            ExprKind::Call(name, arguments) if name == "is_null" && arguments.len() == 1 => {
                let test = self.is_there(&arguments[0].value, Absent::Null, true)?;
                contrary(e, test)
            }
            ExprKind::Call(name, arguments) if name == "empty" && arguments.len() == 1 => {
                let test = self.test(&arguments[0].value)?;
                contrary(e, test)
            }
            ExprKind::Assign(target, None, value) => {
                self.assign(target, None, value)?;
                self.test(target)
            }
            ExprKind::Cast(to, inner) if to == "bool" => self.test(inner),
            _ => {
                let held = self.hold(e, None)?;
                if let Held::Fields(fields) = &held {
                    if fields.list.is_empty() || !fields.sure() {
                        return stop(e, NOT_KNOWN);
                    }
                    return Ok(Test::sure(true));
                }
                let value = self.settle(e, &held, None)?;
                self.truth(e, &value)
            }
        }
    }

    /// Two conditions that hold together.
    fn both(&mut self, left: &Expr, right: &Expr) -> Done<Test> {
        let left = self.test(left)?;
        if left.always() == Some(false) {
            return Ok(left);
        }
        let known = self.known.clone();
        self.holds(&left);
        let before = std::mem::replace(&mut self.unsettled, true);
        let done = self.test(right);
        self.unsettled = before;
        self.known = known;
        let right = done?;
        if left.always() == Some(true) {
            return Ok(right);
        }
        if right.always() == Some(true) {
            return Ok(left);
        }
        let mut parts = left.parts();
        parts.extend(right.parts());
        Ok(Test::All(parts, None))
    }

    /// Two conditions of which one holds.
    fn either(&mut self, e: &Expr, left: &Expr, right: &Expr) -> Done<Test> {
        let left = self.test(left)?;
        if left.always() == Some(true) {
            return Ok(left);
        }
        let known = self.known.clone();
        if let Some(asked) = left.alone() {
            self.absent(&asked);
        }
        let before = std::mem::replace(&mut self.unsettled, true);
        let done = self.test(right);
        self.unsettled = before;
        self.known = known;
        let right = done?;
        match (left.always(), right.always()) {
            (Some(false), _) | (_, Some(true)) => return Ok(right),
            (_, Some(false)) => return Ok(left),
            _ => {}
        }
        let (Some(left), Some(right)) = (left.value(), right.value()) else {
            return stop(
                e,
                "one of several conditions looks at a value that may not be there",
            );
        };
        let text = format!("{} || {}", beside(&left, "&&"), beside(&right, "&&"));
        let turned = format!(
            "{} && {}",
            beside(&left.turned(), "||"),
            beside(&right.turned(), "||")
        );
        Ok(Test::is(Code::condition(text, turned)))
    }

    /// Whether something is not `null`, or not `false`: with `strict`, that very value; without it, anything that counts
    /// as the same.
    fn is_there(&mut self, looked: &Expr, nothing: Absent, strict: bool) -> Done<Test> {
        let looked = if let ExprKind::Assign(target, None, value) = &looked.kind {
            self.assign(target, None, value)?;
            &**target
        } else {
            looked
        };
        if let Some(path) = path(looked) {
            let (name, field) = path.split_once("->").unwrap_or((&path, ""));
            if let Some(Held::Fields(fields)) = self.known.variables.get(name).map(|v| &v.held) {
                match fields.get(field) {
                    _ if field.is_empty() && strict => return Ok(Test::sure(true)),
                    None if nothing == Absent::Null && !field.is_empty() => return Ok(Test::sure(false)),
                    Some(Held::Unsure) | None => return stop(looked, NOT_KNOWN),
                    Some(_) => {}
                }
            }
        }
        let value = self.value(looked)?;
        if strict {
            return self.is_not_that(looked, &value, nothing);
        }
        if nothing == Absent::False {
            return self.truth(looked, &value);
        }
        self.is_not_null(looked, &value)
    }

    /// Whether a value is not `null`, or not `false`, and nothing else counts as it.
    fn is_not_that(&mut self, looked: &Expr, value: &Code, nothing: Absent) -> Done<Test> {
        let seen = value.seen();
        match &value.ty {
            Ty::Unknown | Ty::Json | Ty::Nothing => return stop(looked, NOT_KNOWN),
            Ty::Bool if nothing == Absent::False => {
                return if seen.exact {
                    Ok(Test::is(value.clone()))
                } else {
                    stop(looked, NOT_WHICH)
                };
            }
            Ty::Opt(inner) if **inner == Ty::Bool && nothing == Absent::False => {
                return stop(looked, NOT_WHICH);
            }
            _ => {}
        }
        match (seen.absent, &value.ty) {
            (Absent::Several | Absent::Unsaid, _) => stop(looked, NOT_WHICH),
            (absent, Ty::Null) => Ok(Test::sure(absent != nothing)),
            (absent, _) if absent != nothing => stop(looked, ALWAYS),
            (_, Ty::Opt(inner)) if !inner.is_open() => Ok(self.there(looked, value, inner)),
            _ => stop(looked, NOT_KNOWN),
        }
    }

    /// Whether a value does not count as `null`, for which an empty text does and the text of a zero does not.
    fn is_not_null(&mut self, looked: &Expr, value: &Code) -> Done<Test> {
        let seen = value.seen();
        let base = match &value.ty {
            Ty::Opt(inner) => &**inner,
            other => other,
        };
        match base {
            Ty::Text => {
                if let Some(Fixed::Text(text)) = &value.fixed {
                    return Ok(Test::sure(!text.is_empty()));
                }
                let piece = value.piece();
                let contrary = if matches!(value.ty, Ty::Opt(_)) {
                    format!("{}.is_none_or(str::is_empty)", value.lend())
                } else {
                    format!("{piece}.is_empty()")
                };
                Ok(Test::is(Code::condition(format!("!{contrary}"), contrary)))
            }
            Ty::Uuid | Ty::Instant
                if !seen.exact && !matches!(seen.absent, Absent::Never | Absent::Null | Absent::False) =>
            {
                stop(looked, NOT_WHICH)
            }
            Ty::Int | Ty::Decimal | Ty::Bool if !seen.exact => stop(looked, NOT_WHICH),
            _ => self.truth(looked, value),
        }
    }

    /// The condition that looks for something, with a name for it when it has a path.
    fn there(&mut self, e: &Expr, value: &Code, inner: &Ty) -> Test {
        let probe = value.piece();
        let Some(path) = path(e).filter(|_| value.how != How::Free) else {
            return Test::is(is_there(&probe));
        };
        let of = path.rsplit("->").next().unwrap_or(&path).to_owned();
        let is_name = value.text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        let name = if is_name {
            value.text.clone()
        } else {
            let wanted = match inner {
                Ty::Uuid if name::is_reference(&of) => name::reference(&of),
                _ => name::column(&of),
            };
            self.found_at(&path, &wanted)
        };
        let (source, how) = match (inner.is_copy(), value.how) {
            (true, _) => (value.text.clone(), How::Held),
            (false, How::Lent) => (value.text.clone(), How::Lent),
            (false, _) => (format!("&{probe}"), How::Lent),
        };
        let asked = Asked {
            path,
            name,
            source,
            probe,
            ty: inner.clone(),
            how,
            seen: value.seen(),
        };
        Test::All(vec![Part::There(asked)], None)
    }

    /// Whether a value counts as true.
    fn truth(&mut self, e: &Expr, value: &Code) -> Done<Test> {
        let text = value.piece();
        let is = |yes: String, no: String| Ok(Test::is(Code::condition(yes, no)));
        if let Some(fixed) = &value.fixed {
            return Ok(Test::sure(match fixed {
                Fixed::Null => false,
                Fixed::Bool(on) => *on,
                Fixed::Int(number) => *number != 0,
                Fixed::Text(text) => !text.is_empty() && text != "0",
            }));
        }
        let seen = value.seen();
        match &value.ty {
            Ty::Bool => Ok(Test::is(value.clone())),
            Ty::Int => is(format!("{text} != 0"), format!("{text} == 0")),
            Ty::Decimal if !seen.exact => stop(e, AS_TEXT),
            Ty::Decimal => is(format!("!{text}.is_zero()"), format!("{text}.is_zero()")),
            Ty::Text => {
                let full = format!("filled({})", value.lend());
                let empty = format!("!{full}");
                is(full, empty)
            }
            Ty::List(_) => is(format!("!{text}.is_empty()"), format!("{text}.is_empty()")),
            Ty::Uuid | Ty::Instant if seen.absent != Absent::Never => stop(e, NOT_KNOWN),
            Ty::Uuid | Ty::Instant | Ty::Scope | Ty::Course | Ty::Row(_) | Ty::Object(..) | Ty::Key => {
                stop(e, ALWAYS)
            }
            Ty::Null => Ok(Test::sure(false)),
            Ty::Nothing | Ty::Json | Ty::Unknown => {
                stop(e, "a condition looks at something whose type is not known")
            }
            Ty::Opt(inner) => match &**inner {
                Ty::Bool => is(format!("{text} == Some(true)"), format!("{text} != Some(true)")),
                Ty::Int => is(
                    format!("{text}.is_some_and(|n| n != 0)"),
                    format!("{text}.is_none_or(|n| n == 0)"),
                ),
                Ty::Decimal if !seen.exact => stop(e, AS_TEXT),
                Ty::Decimal => is(
                    format!("{text}.is_some_and(|n| !n.is_zero())"),
                    format!("{text}.is_none_or(|n| n.is_zero())"),
                ),
                Ty::Text | Ty::List(_) => {
                    let is_text = **inner == Ty::Text;
                    let contrary = if is_text {
                        format!("!{}.is_some_and(filled)", value.lend())
                    } else {
                        format!("{}.is_none_or(<[_]>::is_empty)", value.lend())
                    };
                    let Test::All(mut parts, _) = self.there(e, value, inner) else {
                        return stop(e, NOT_KNOWN);
                    };
                    let Some(Part::There(asked)) = parts.first() else {
                        return is(opposite(&contrary), contrary);
                    };
                    let name = &asked.name;
                    let full = if is_text {
                        Code::condition(format!("filled({name})"), format!("!filled({name})"))
                    } else {
                        Code::condition(format!("!{name}.is_empty()"), format!("{name}.is_empty()"))
                    };
                    parts.push(Part::Is(full));
                    Ok(Test::All(parts, Some(contrary)))
                }
                Ty::Unknown | Ty::Null | Ty::Json => stop(e, NOT_KNOWN),
                _ => Ok(self.there(e, value, inner)),
            },
        }
    }

    /// A condition as a value.
    pub(super) fn truth_value(&mut self, e: &Expr) -> Done<Code> {
        let test = self.test(e)?;
        if let Some(always) = test.always() {
            return Ok(Code::fixed(Fixed::Bool(always)));
        }
        test.value().map_or_else(
            || {
                stop(
                    e,
                    "one of several conditions looks at a value that may not be there",
                )
            },
            Ok,
        )
    }
}
