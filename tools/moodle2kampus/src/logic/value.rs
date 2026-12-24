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

//! The values of a function while it is written in Rust: the code of each, its type and how it is held, and the change of
//! one type into another when it is certain.

use crate::model::{Field, Shape};

/// The type of a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Ty {
    /// Nothing.
    Nothing,
    /// The absence of a value: `null`, or `false` where something else is expected.
    Null,
    /// An identifier.
    Uuid,
    /// A text.
    Text,
    /// The key of a text, which the client writes in the language of each person.
    Key,
    /// A whole number.
    Int,
    /// An exact number.
    Decimal,
    /// Yes or no.
    Bool,
    /// An instant.
    Instant,
    /// A scope.
    Scope,
    /// A course, as its module answers it.
    Course,
    /// Any JSON.
    Json,
    /// A value that may not be there.
    Opt(Box<Ty>),
    /// A list.
    List(Box<Ty>),
    /// A row of a table of the plugin, by its name.
    Row(String),
    /// An object of the messages of the plugin.
    Object(String, Vec<Field>),
    /// What is not known yet: the elements of a list that is still empty.
    Unknown,
}

impl Ty {
    /// The type of a shape of the messages.
    pub(super) fn of(shape: &Shape) -> Self {
        match shape {
            Shape::Nothing => Self::Nothing,
            Shape::Uuid => Self::Uuid,
            Shape::Text => Self::Text,
            Shape::Integer => Self::Int,
            Shape::Decimal => Self::Decimal,
            Shape::Boolean => Self::Bool,
            Shape::Timestamp => Self::Instant,
            Shape::List { of } => Self::List(Box::new(Self::of(of))),
            Shape::Object { name, fields } => Self::Object(name.clone(), fields.clone()),
            Shape::Any => Self::Json,
        }
    }

    /// The type of a field of the messages, which may be left out.
    pub(super) fn of_field(field: &Field, read: bool) -> Self {
        let ty = Self::of(&field.shape);
        let filled = read && field.default.as_ref().is_some_and(|d| takes(&field.shape, d));
        if field.optional && !filled {
            Self::Opt(Box::new(ty))
        } else {
            ty
        }
    }

    /// What is known of a field of the messages, which has the type it says.
    pub(super) fn seen_of_field(field: &Field) -> Seen {
        use serde_json::Value;
        let absent = match &field.default {
            None | Some(Value::Null) => Absent::Null,
            Some(Value::Number(number)) if number.as_f64() == Some(0.0) => Absent::Zero,
            Some(Value::String(text)) if text.is_empty() => Absent::Zero,
            Some(_) => Absent::Several,
        };
        Seen {
            absent: if field.optional { absent } else { Absent::Never },
            ..Seen::EXACT
        }
    }

    /// Whether a value is copied when it is used.
    pub(super) fn is_copy(&self) -> bool {
        match self {
            Self::Nothing
            | Self::Null
            | Self::Uuid
            | Self::Int
            | Self::Decimal
            | Self::Bool
            | Self::Instant
            | Self::Scope => true,
            Self::Opt(inner) => inner.is_copy(),
            _ => false,
        }
    }

    /// Whether something of it is not known.
    pub(super) fn is_open(&self) -> bool {
        match self {
            Self::Unknown | Self::Null => true,
            Self::Opt(inner) | Self::List(inner) => inner.is_open(),
            _ => false,
        }
    }

    /// Its name in Rust, for a value that is held.
    pub(super) fn name(&self) -> String {
        match self {
            Self::Nothing | Self::Null | Self::Unknown => "()".to_owned(),
            Self::Uuid => "Uuid".to_owned(),
            Self::Text | Self::Key => "String".to_owned(),
            Self::Int => "i64".to_owned(),
            Self::Decimal => "Decimal".to_owned(),
            Self::Bool => "bool".to_owned(),
            Self::Instant => "Timestamp".to_owned(),
            Self::Scope => "ScopeId".to_owned(),
            Self::Course => "Course".to_owned(),
            Self::Json => "Value".to_owned(),
            Self::Opt(inner) => format!("Option<{}>", inner.name()),
            Self::List(inner) => format!("Vec<{}>", inner.name()),
            Self::Row(table) => row_type(table),
            Self::Object(name, _) => format!("messages::{name}"),
        }
    }

    /// Its name in Rust, for a parameter.
    pub(super) fn parameter(&self) -> String {
        match self {
            Self::Text | Self::Key => "&str".to_owned(),
            Self::List(inner) => format!("&[{}]", inner.name()),
            Self::Opt(inner) if !inner.is_copy() => format!("Option<{}>", inner.parameter()),
            _ if self.is_copy() => self.name(),
            _ => format!("&{}", self.name()),
        }
    }

    /// What it is, for whoever reads why something was not written.
    pub(super) const fn words(&self) -> &'static str {
        match self {
            Self::Nothing | Self::Null | Self::Unknown => "nothing",
            Self::Uuid => "an identifier",
            Self::Text => "a text",
            Self::Key => "a text of the plugin",
            Self::Int => "a whole number",
            Self::Decimal => "a number with decimals",
            Self::Bool => "yes or no",
            Self::Instant => "an instant",
            Self::Scope => "a scope",
            Self::Course => "a course",
            Self::Json => "a value of any type",
            Self::Opt(_) => "a value that may not be there",
            Self::List(_) => "a list",
            Self::Row(_) => "a row",
            Self::Object(..) => "an object",
        }
    }

    /// The type that holds the values of two; none when no type does.
    pub(super) fn both(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (a, b) if a == b => Some(a.clone()),
            (Self::Unknown, known) | (known, Self::Unknown) => Some(known.clone()),
            (Self::Null, Self::Opt(_)) => Some(other.clone()),
            (Self::Opt(_), Self::Null) => Some(self.clone()),
            (Self::Null, known) | (known, Self::Null) => Some(Self::Opt(Box::new(known.clone()))),
            (Self::Opt(a), Self::Opt(b)) => Some(Self::Opt(Box::new(a.both(b)?))),
            (Self::Opt(a), b) | (b, Self::Opt(a)) => Some(Self::Opt(Box::new(a.both(b)?))),
            (Self::List(a), Self::List(b)) => Some(Self::List(Box::new(a.both(b)?))),
            _ => None,
        }
    }
}

/// The name of the type of the rows of a table.
pub(crate) fn row_type(table: &str) -> String {
    format!("{}Row", crate::model::name::pascal(table))
}

/// Whether the type of a field has a value for its default, which the writer of the messages gives it.
const fn takes(shape: &Shape, default: &serde_json::Value) -> bool {
    use serde_json::Value;
    matches!(
        (default, shape),
        (Value::String(_), Shape::Text)
            | (Value::Number(_), Shape::Integer | Shape::Boolean | Shape::Decimal)
            | (Value::Bool(_), Shape::Boolean)
    )
}

/// How a value is held, which says how it is given to somebody else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum How {
    /// Nobody else holds it: it is given as it is.
    Free,
    /// A variable or a field holds it: it is lent, or a copy of it is given.
    Held,
    /// It is lent already.
    Lent,
}

/// A value known before the code runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Fixed {
    /// Nothing.
    Null,
    /// A boolean.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A text.
    Text(String),
}

/// What a value that is not there was in the plugin, where nothing, no, zero and an empty text are different things.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Absent {
    /// Nobody said it: any of them when the value may not be there.
    #[default]
    Unsaid,
    /// It is always there.
    Never,
    /// `null`.
    Null,
    /// `false`.
    False,
    /// Zero, or an empty text.
    Zero,
    /// More than one of them.
    Several,
}

impl Absent {
    /// What stands for the absence in a place that holds one value or another one.
    pub(super) fn or(self, other: Self) -> Self {
        match (self, other) {
            (a, b) if a == b => a,
            (Self::Never, known) | (known, Self::Never) => known,
            _ => Self::Several,
        }
    }

    /// Whether a place that had this for the absence of its value may be given one that had `value`.
    pub(super) fn takes(self, value: Self) -> bool {
        value == Self::Never || value == self || self == Self::Several
    }
}

/// What is known of a value besides its type.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each one is known, or not, whatever the others are"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Seen {
    /// What it was when it was not there.
    pub(super) absent: Absent,
    /// Whether the plugin had it with this very type, and not as a text that says it.
    pub(super) exact: bool,
    /// Whether the keys of the list are the identifiers of its rows.
    pub(super) keyed: bool,
    /// Whether nobody else holds the row, or those of the list.
    pub(super) lone: bool,
    /// Whether the plugin had it ready for a page, with its marks written so that they are shown.
    pub(super) shown: bool,
}

impl Seen {
    /// A value that is always there with its type.
    pub(super) const EXACT: Self = Self {
        absent: Absent::Never,
        exact: true,
        keyed: false,
        lone: false,
        shown: false,
    };

    /// What is known of a place that holds one value or another one.
    pub(super) fn or(self, other: Self) -> Self {
        Self {
            absent: self.absent.or(other.absent),
            exact: self.exact && other.exact,
            keyed: self.keyed && other.keyed,
            lone: self.lone && other.lone,
            shown: self.shown || other.shown,
        }
    }
}

/// A value, as code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Code {
    /// The expression.
    pub(super) text: String,
    /// Its type.
    pub(super) ty: Ty,
    /// How it is held.
    pub(super) how: How,
    /// Whether it is one piece, which needs no parentheses beside an operator or a dot.
    pub(super) whole: bool,
    /// The expression that is the contrary, for a condition that has one.
    pub(super) contrary: Option<String>,
    /// Its value, when it is fixed.
    pub(super) fixed: Option<Fixed>,
    /// The course a scope is of.
    pub(super) course: Option<Box<Code>>,
    /// What is known of it besides its type.
    pub(super) seen: Seen,
}

impl Code {
    /// A value nobody else holds, in one piece.
    pub(super) fn free(text: impl Into<String>, ty: Ty) -> Self {
        Self {
            text: text.into(),
            ty,
            how: How::Free,
            whole: true,
            contrary: None,
            fixed: None,
            course: None,
            seen: Seen::default(),
        }
    }

    /// What a variable or a field holds.
    pub(super) fn held(text: impl Into<String>, ty: Ty) -> Self {
        Self {
            how: How::Held,
            ..Self::free(text, ty)
        }
    }

    /// What is lent already.
    pub(super) fn lent(text: impl Into<String>, ty: Ty) -> Self {
        Self {
            how: How::Lent,
            ..Self::free(text, ty)
        }
    }

    /// An operation, which needs parentheses beside another one.
    pub(super) fn operation(text: impl Into<String>, ty: Ty) -> Self {
        Self {
            whole: false,
            ..Self::free(text, ty)
        }
    }

    /// A condition with its contrary.
    pub(super) fn condition(text: impl Into<String>, contrary: impl Into<String>) -> Self {
        Self {
            contrary: Some(contrary.into()),
            seen: Seen::EXACT,
            ..Self::operation(text, Ty::Bool)
        }
    }

    /// A fixed value.
    pub(super) fn fixed(value: Fixed) -> Self {
        let (text, ty) = match &value {
            Fixed::Null => ("None".to_owned(), Ty::Null),
            Fixed::Bool(value) => (value.to_string(), Ty::Bool),
            Fixed::Int(value) => (crate::write::text::whole(value), Ty::Int),
            Fixed::Text(text) => (format!("{text:?}"), Ty::Text),
        };
        let absent = if ty == Ty::Null {
            Absent::Null
        } else {
            Absent::Never
        };
        Self {
            fixed: Some(value),
            seen: Seen {
                absent,
                ..Seen::EXACT
            },
            ..Self::lent(text, ty)
        }
    }

    /// It, with what is known of it.
    pub(super) fn with(self, seen: Seen) -> Self {
        Self { seen, ..self }
    }

    /// It, with what it was when it was not there.
    pub(super) fn missing(self, absent: Absent) -> Self {
        let seen = Seen { absent, ..self.seen };
        self.with(seen)
    }

    /// It, with the very type the plugin had.
    pub(super) fn exact(self) -> Self {
        let seen = Seen {
            exact: true,
            ..self.seen
        };
        self.with(seen)
    }

    /// What is known of it once a variable has it: a row somebody else holds is not only its own.
    pub(super) fn given(&self) -> Seen {
        let seen = self.seen();
        Seen {
            lone: seen.lone && self.how == How::Free,
            ..seen
        }
    }

    /// What is known of it besides its type.
    pub(super) fn seen(&self) -> Seen {
        let absent = match (self.seen.absent, &self.ty) {
            (Absent::Unsaid, Ty::Opt(_) | Ty::Null | Ty::Json | Ty::Unknown) => Absent::Several,
            (Absent::Unsaid, _) => Absent::Never,
            (known, _) => known,
        };
        Seen { absent, ..self.seen }
    }

    /// It beside an operator or before a dot.
    pub(super) fn piece(&self) -> String {
        if self.whole && !self.text.starts_with('-') {
            self.text.clone()
        } else {
            format!("({})", self.text)
        }
    }

    /// It, to be held by somebody else.
    pub(super) fn own(&self) -> String {
        if self.ty.is_copy() || self.how == How::Free {
            return self.text.clone();
        }
        match (&self.ty, self.how) {
            (Ty::Text | Ty::Key, _) if self.fixed == Some(Fixed::Text(String::new())) => {
                "String::new()".to_owned()
            }
            (Ty::Text | Ty::Key, How::Lent) => format!("{}.to_owned()", self.piece()),
            (Ty::List(_), How::Lent) => format!("{}.to_vec()", self.piece()),
            (Ty::Opt(inner), How::Lent) if matches!(**inner, Ty::Text | Ty::Key) => {
                format!("{}.map(ToOwned::to_owned)", self.piece())
            }
            (Ty::Opt(inner), How::Lent) if matches!(**inner, Ty::List(_)) => {
                format!("{}.map(<[_]>::to_vec)", self.piece())
            }
            (Ty::Opt(_), How::Lent) => format!("{}.cloned()", self.piece()),
            _ => format!("{}.clone()", self.piece()),
        }
    }

    /// It, lent to somebody else.
    pub(super) fn lend(&self) -> String {
        if self.ty.is_copy() || self.how == How::Lent || self.text == "None" {
            return self.text.clone();
        }
        match &self.ty {
            Ty::Opt(inner) if matches!(**inner, Ty::Text | Ty::Key | Ty::List(_)) => {
                format!("{}.as_deref()", self.piece())
            }
            Ty::Opt(_) => format!("{}.as_ref()", self.piece()),
            Ty::List(_) if self.how == How::Free && self.text.starts_with("vec![") => {
                format!("&{}", &self.text["vec!".len()..])
            }
            _ => format!("&{}", self.piece()),
        }
    }
}

/// A value whose type nobody knows, from one that has it; nothing when it is not a simple one or a list of them.
pub(super) fn of_any_type(value: &Code) -> Option<Code> {
    let is_simple = |ty: &Ty| simple(ty).is_some();
    let text = match &value.ty {
        Ty::Json => return Some(value.clone()),
        Ty::Null => "Value::Null".to_owned(),
        Ty::Opt(inner) if is_simple(inner) => format!("json!({})", value.text),
        Ty::List(of) if of.is_open() => "Value::Array(Vec::new())".to_owned(),
        Ty::List(of) if is_simple(of) => format!("json!({})", value.text),
        ty if is_simple(ty) => format!("json!({})", value.text),
        _ => return None,
    };
    Some(Code::free(text, Ty::Json))
}

/// The type of a value in the plugin, where an identifier and an instant were numbers; none when it was not a simple one.
pub(super) const fn simple(ty: &Ty) -> Option<Ty> {
    match ty {
        Ty::Int | Ty::Uuid | Ty::Instant => Some(Ty::Int),
        Ty::Text => Some(Ty::Text),
        Ty::Decimal => Some(Ty::Decimal),
        Ty::Bool => Some(Ty::Bool),
        _ => None,
    }
}

/// A value of a type, from one of another when that is certain; why not, when it is not.
pub(super) fn fit(value: &Code, wanted: &Ty) -> Result<Code, String> {
    if value.ty == *wanted {
        return Ok(value.clone());
    }
    let done = changed(value, wanted)?;
    let seen = value.seen();
    let absent = match (&value.ty, &value.fixed) {
        (Ty::Bool, _) if done.text == "None" => Absent::False,
        (Ty::Int, _) if done.text == "None" => Absent::Zero,
        (Ty::Opt(_) | Ty::Null, _) => seen.absent,
        _ => Absent::Never,
    };
    let inner = |ty: &Ty| match ty {
        Ty::Opt(inner) => simple(inner),
        other => simple(other),
    };
    let same = value.ty == Ty::Null || inner(&value.ty) == inner(&done.ty);
    Ok(done.with(Seen {
        absent,
        exact: seen.exact && same,
        lone: seen.lone && value.how == How::Free,
        ..seen
    }))
}

/// A value of another type.
fn changed(value: &Code, wanted: &Ty) -> Result<Code, String> {
    let done = |text: String| Ok(Code::free(text, wanted.clone()));
    match (&value.ty, wanted) {
        (Ty::Null, Ty::Opt(_)) => done("None".to_owned()),
        (_, Ty::Unknown) => Ok(value.clone()),
        (Ty::Opt(from), Ty::Opt(_)) if from.is_open() => done(value.text.clone()),
        (Ty::Bool, Ty::Opt(to)) if **to != Ty::Bool && value.fixed == Some(Fixed::Bool(false)) => {
            done("None".to_owned())
        }
        (Ty::Int, Ty::Opt(to))
            if matches!(**to, Ty::Uuid | Ty::Instant) && value.fixed == Some(Fixed::Int(0)) =>
        {
            done("None".to_owned())
        }
        (from, Ty::Opt(to)) if !matches!(from, Ty::Opt(_)) => {
            let inside = fit(value, to)?;
            done(format!("Some({})", inside.own()))
        }
        (Ty::Int, Ty::Bool) => match value.fixed {
            Some(Fixed::Int(number @ (0 | 1))) => Ok(Code::fixed(Fixed::Bool(number == 1))),
            _ => Err("a number is kept where there is only yes or no now".to_owned()),
        },
        (Ty::Bool, Ty::Int) => match value.fixed {
            Some(Fixed::Bool(on)) => Ok(Code::fixed(Fixed::Int(i64::from(on)))),
            _ => done(format!("i64::from({})", value.text)),
        },
        (Ty::Int, Ty::Decimal) => done(match value.fixed {
            Some(Fixed::Int(_)) => format!("Decimal::from({}_i64)", value.text),
            _ => format!("Decimal::from({})", value.text),
        }),
        (Ty::Uuid | Ty::Int, Ty::Text) => done(format!("{}.to_string()", value.piece())),
        (Ty::List(from), Ty::List(_)) if from.is_open() => done(value.text.clone()),
        (from, _) => Err(format!(
            "{} is needed there and the code gives {}",
            wanted.words(),
            from.words()
        )),
    }
}
