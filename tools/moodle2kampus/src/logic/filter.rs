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

//! The conditions a plugin writes for its tables, as the text after `where` and the values it takes.

use super::body::{Body, Done, Fields, Held, stop};
use super::value::{Absent, Code, Fixed, How, Ty};
use crate::php::Expr;

/// A condition for a table.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Filter {
    /// Its text, with a number for each value.
    pub(super) text: String,
    /// The values.
    pub(super) values: Vec<String>,
    /// The columns that have one value each in every row it finds.
    pub(super) one: Vec<String>,
}

impl Filter {
    /// Takes a value, and answers what stands for it.
    pub(super) fn take(&mut self, code: &Code) -> String {
        self.values.push(bound(code));
        format!("${}", self.values.len())
    }

    /// The end of a statement: ` where …`, or nothing.
    pub(super) fn clause(&self) -> String {
        if self.text.is_empty() {
            String::new()
        } else {
            format!(" where {}", self.text)
        }
    }

    /// The calls that give the values.
    pub(super) fn binds(&self) -> String {
        self.values.iter().fold(String::new(), |mut text, value| {
            text.push_str(".bind(");
            text.push_str(value);
            text.push(')');
            text
        })
    }
}

/// A value as the database takes it.
pub(super) fn bound(code: &Code) -> String {
    match &code.ty {
        Ty::Instant => format!("{}.as_offset_date_time()", code.piece()),
        Ty::Opt(inner) if **inner == Ty::Instant => {
            format!("{}.map(|at| at.as_offset_date_time())", code.piece())
        }
        Ty::Int if code.fixed.is_some() => format!("{}_i64", code.text),
        Ty::List(_) if code.how == How::Free => code.text.clone(),
        _ => code.lend(),
    }
}

/// A word of a condition.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Word {
    /// A name.
    Name(String),
    /// A number.
    Number(i64),
    /// A text.
    Text(String),
    /// The next value.
    Next,
    /// A value by its name.
    Named(String),
    /// A sign.
    Sign(String),
}

/// The words of a condition; none when it has something else.
fn words(text: &str) -> Option<Vec<Word>> {
    let mut found = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let run = |start: usize, more: fn(char) -> bool| {
            rest[start..]
                .find(|c: char| !more(c))
                .map_or(rest.len(), |at| start + at)
        };
        let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let end = match first {
            'a'..='z' | 'A'..='Z' | '_' => {
                let end = run(0, |c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'));
                found.push(Word::Name(rest[..end].to_owned()));
                end
            }
            '0'..='9' => {
                let end = run(0, |c| c.is_ascii_digit());
                found.push(Word::Number(rest[..end].parse().ok()?));
                end
            }
            '\'' => {
                let end = 1 + rest[1..].find('\'')?;
                found.push(Word::Text(rest[1..end].to_owned()));
                end + 1
            }
            '?' => {
                found.push(Word::Next);
                1
            }
            ':' => {
                let end = run(1, |c| c.is_ascii_alphanumeric() || c == '_');
                found.push(Word::Named(rest[1..end].to_owned()));
                end
            }
            '(' | ')' => {
                found.push(Word::Sign(first.to_string()));
                1
            }
            '<' | '>' | '=' | '!' => {
                let end = run(0, |c| matches!(c, '<' | '>' | '=' | '!'));
                found.push(Word::Sign(rest[..end].to_owned()));
                end
            }
            _ => return None,
        };
        if first.is_ascii_digit() && rest[end..].starts_with(is_name) {
            return None;
        }
        rest = rest[end..].trim_start();
    }
    Some(found)
}

/// The columns that a condition written as text wants equal to a value, or other than it, with the name of the value; none
/// for one that goes by its place.
pub(super) fn compared(text: &str) -> Vec<(Option<String>, String)> {
    let words = words(text).unwrap_or_default();
    let mut found = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let name = match word {
            Word::Next => None,
            Word::Named(name) => Some(name.clone()),
            _ => continue,
        };
        let column = match words.get(at.saturating_sub(2)..at) {
            Some([Word::Name(column), Word::Sign(sign)]) if matches!(sign.as_str(), "=" | "<>" | "!=") => {
                column.rsplit('.').next().unwrap_or(column).to_owned()
            }
            _ => String::new(),
        };
        found.push((name, column));
    }
    found
}

/// Reads a condition written as text.
struct Reader<'r> {
    /// Its words.
    words: Vec<Word>,
    /// The next one.
    at: usize,
    /// The table.
    table: &'r str,
    /// The values by position.
    next: std::vec::IntoIter<(String, Code)>,
    /// The values by name.
    named: Vec<(String, Code)>,
    /// What is written.
    filter: Filter,
}

impl Reader<'_> {
    /// Whether the next word is a word of the language, which is passed then.
    fn is(&mut self, wanted: &str) -> bool {
        let found = match self.words.get(self.at) {
            Some(Word::Name(name)) => name.eq_ignore_ascii_case(wanted),
            Some(Word::Sign(sign)) => sign == wanted,
            _ => false,
        };
        self.at += usize::from(found);
        found
    }

    /// Conditions of which one holds.
    fn any(&mut self, body: &Body<'_, '_>) -> Option<String> {
        let mut sides = vec![self.all(body)?];
        while self.is("or") {
            sides.push(self.all(body)?);
        }
        Some(sides.join(" or "))
    }

    /// Conditions that all hold.
    fn all(&mut self, body: &Body<'_, '_>) -> Option<String> {
        let mut sides = vec![self.one(body)?];
        while self.is("and") {
            sides.push(self.one(body)?);
        }
        Some(sides.join(" and "))
    }

    /// One condition.
    fn one(&mut self, body: &Body<'_, '_>) -> Option<String> {
        if self.is("(") {
            let inside = self.any(body)?;
            return self.is(")").then(|| format!("({inside})"));
        }
        let Some(Word::Name(name)) = self.words.get(self.at).cloned() else {
            return None;
        };
        self.at += 1;
        let source = name.rsplit('.').next()?;
        let (column, ty) = body.program.column(self.table, source)?;
        let had = body.program.emptied(self.table, source);
        if self.is("is") {
            let not = if self.is("not") { "not " } else { "" };
            return (self.is("null") && had == Absent::Null).then(|| format!("{column} is {not}null"));
        }
        let Some(Word::Sign(sign)) = self.words.get(self.at).cloned() else {
            return None;
        };
        self.at += 1;
        let sign = match sign.as_str() {
            "!=" | "<>" => "<>",
            known @ ("=" | "<" | ">" | "<=" | ">=") => known,
            _ => return None,
        };
        let value = self.words.get(self.at).cloned()?;
        self.at += 1;
        let inner = match &ty {
            Ty::Opt(inner) => (**inner).clone(),
            other => other.clone(),
        };
        let code = match value {
            Word::Number(0) if matches!(ty, Ty::Opt(_)) && matches!(inner, Ty::Instant | Ty::Uuid) => {
                return match sign {
                    _ if had != Absent::Zero => None,
                    "=" | "<=" => Some(format!("{column} is null")),
                    ">" | "<>" => Some(format!("{column} is not null")),
                    _ => None,
                };
            }
            Word::Number(number @ (0 | 1)) if inner == Ty::Bool => {
                let on = (number == 1) == (sign == "=");
                return matches!(sign, "=" | "<>").then(|| flag(&column, on));
            }
            Word::Number(number) if inner == Ty::Int => return Some(format!("{column} {sign} {number}")),
            Word::Text(text) if inner == Ty::Text => Code::fixed(Fixed::Text(text)),
            Word::Next => self.next.next()?.1,
            Word::Named(name) => self.named.iter().find(|(n, _)| *n == name)?.1.clone(),
            _ => return None,
        };
        let code = body.program.shaped(&code, &inner).ok()?;
        let place = self.filter.take(&code);
        let empty_is_less = matches!(sign, "<" | "<=" | "<>") && matches!(inner, Ty::Instant | Ty::Uuid);
        match had {
            Absent::Zero if empty_is_less => Some(format!("({column} is null or {column} {sign} {place})")),
            Absent::Several | Absent::Unsaid if empty_is_less => None,
            _ => Some(format!("{column} {sign} {place}")),
        }
    }
}

/// A column that is yes or no, as a condition.
fn flag(column: &str, on: bool) -> String {
    if on {
        column.to_owned()
    } else {
        format!("not {column}")
    }
}

impl Body<'_, '_> {
    /// The condition of a record: each of its fields has its value.
    pub(super) fn filter(&mut self, e: &Expr, table: &str, start: Filter) -> Done<Filter> {
        let held = self.hold(e, None)?;
        let fields = match held {
            Held::Fields(fields) => fields,
            Held::Value(code) if code.ty == Ty::Null || is_empty(&code) => Fields::default(),
            _ => return stop(e, "what it looks for in a table is worked out before"),
        };
        if !fields.sure() {
            return stop(e, "what it looks for in a table depends on a condition");
        }
        let mut filter = start;
        let mut parts = Vec::new();
        for (name, held) in &fields.list {
            let Some((column, ty)) = self.program.column(table, name) else {
                return stop(e, format!("`{name}` is not a column of `{table}` any more"));
            };
            let code = self.settle(e, held, None)?;
            let inner = match &ty {
                Ty::Opt(inner) => (**inner).clone(),
                other => other.clone(),
            };
            let had = self.program.emptied(table, name);
            let is_zero = matches!(inner, Ty::Uuid | Ty::Instant) && code.fixed == Some(Fixed::Int(0));
            let given = if is_zero { Absent::Zero } else { code.seen().absent };
            let same = given == had && !matches!(had, Absent::Several | Absent::Unsaid | Absent::Never);
            if code.ty == Ty::Null || is_zero {
                if !same {
                    return stop(e, format!("it looks for `{column}` empty in a way it never is"));
                }
                parts.push(format!("{column} is null"));
                continue;
            }
            if let Ty::Opt(_) = &code.ty {
                let never = had == Absent::Never
                    && (given == Absent::Null || matches!(inner, Ty::Uuid | Ty::Instant));
                if !same && !never {
                    return stop(
                        e,
                        format!("it looks for `{column}` with something that may be empty in another way"),
                    );
                }
                let code = self.fitted(e, &code, &Ty::Opt(Box::new(inner)))?;
                let place = filter.take(&code);
                parts.push(format!("{column} is not distinct from {place}"));
                continue;
            }
            let code = self.fitted(e, &code, &inner)?;
            filter.one.push(column.clone());
            parts.push(match &code.fixed {
                Some(Fixed::Bool(on)) => flag(&column, *on),
                Some(Fixed::Int(number)) => format!("{column} = {number}"),
                _ => {
                    let place = filter.take(&code);
                    format!("{column} = {place}")
                }
            });
        }
        filter.text = parts.join(" and ");
        Ok(filter)
    }

    /// The condition a plugin wrote as text, with its values.
    pub(super) fn written(
        &mut self,
        table: &str,
        text: &Expr,
        values: Option<&Expr>,
        start: Filter,
    ) -> Done<Filter> {
        let Some(Fixed::Text(written)) = self.program.fixed(self.class, text) else {
            return stop(text, "a condition of a table is put together while the code runs");
        };
        let mut named = Vec::new();
        if let Some(values) = values {
            match self.hold_values(values)? {
                Some(found) => named = found,
                None => {
                    return stop(
                        values,
                        "the values of a condition of a table are worked out before",
                    );
                }
            }
        }
        if written.trim().is_empty() {
            return Ok(start);
        }
        let Some(words) = words(&written) else {
            return stop(
                text,
                "a condition of a table has something the converter does not read",
            );
        };
        let count = words.len();
        let mut reader = Reader {
            words,
            at: 0,
            table,
            next: named.clone().into_iter(),
            named,
            filter: start,
        };
        let done = reader.any(self);
        let Some(done) = done.filter(|_| reader.at == count) else {
            return stop(
                text,
                "a condition of a table has something the converter does not read",
            );
        };
        reader.filter.text = done;
        Ok(reader.filter)
    }

    /// The values of a list or a record, in order, with the names of those that have one.
    fn hold_values(&mut self, e: &Expr) -> Done<Option<Vec<(String, Code)>>> {
        if let crate::php::ExprKind::Array(items) = &e.kind
            && items.iter().all(|i| i.key.is_none() && !i.spread)
        {
            let mut found = Vec::with_capacity(items.len());
            for item in items {
                found.push((String::new(), self.value(&item.value)?));
            }
            return Ok(Some(found));
        }
        let fields = match self.hold(e, None)? {
            Held::Fields(fields) if fields.sure() => fields,
            Held::Value(code) if code.ty == Ty::Null || is_empty(&code) => Fields::default(),
            _ => return Ok(None),
        };
        let mut found = Vec::with_capacity(fields.list.len());
        for (name, held) in &fields.list {
            let code = self.settle(e, held, None)?;
            found.push((name.clone(), code));
        }
        Ok(Some(found))
    }

    /// The order of a list, as the text after `order by`.
    pub(super) fn order(&self, e: Option<&Expr>, table: &str) -> Done<String> {
        let text = match e.map(|e| self.program.fixed(self.class, e)) {
            None | Some(Some(Fixed::Null)) => String::new(),
            Some(Some(Fixed::Text(text))) => text,
            Some(_) => {
                return e.map_or_else(
                    || Ok(String::new()),
                    |e| stop(e, "the order of a list is worked out while the code runs"),
                );
            }
        };
        if text.trim().is_empty() {
            return Ok("id".to_owned());
        }
        let mut parts = Vec::new();
        for part in text.split(',') {
            let mut words = part.split_whitespace();
            let column = words
                .next()
                .and_then(|c| self.program.column(table, c.rsplit('.').next()?));
            let down = match words.next().map(str::to_ascii_lowercase).as_deref() {
                None | Some("asc") => Some(""),
                Some("desc") => Some(" desc"),
                _ => None,
            };
            match (column, down, words.next(), e) {
                (Some((column, ty)), Some(down), None, _) => parts.push(match (ty, down) {
                    (Ty::Opt(_), "") => format!("{column} nulls first"),
                    (Ty::Opt(_), _) => format!("{column}{down} nulls last"),
                    _ => format!("{column}{down}"),
                }),
                (.., Some(e)) => {
                    return stop(e, "a list is ordered by something the converter does not read");
                }
                _ => {}
            }
        }
        Ok(parts.join(", "))
    }
}

/// Whether a value is a list without elements.
pub(super) fn is_empty(code: &Code) -> bool {
    code.how == How::Free && code.text == "Vec::new()"
}
