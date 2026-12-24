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

//! The texts and numbers of PHP, and expressions written again on one line.

use super::{Argument, Expr, ExprKind, Part};

/// The content of a text between single quotes.
pub(super) fn single_quoted(written: &str) -> String {
    let inside = written
        .trim_start_matches(['b', 'B'])
        .strip_prefix('\'')
        .and_then(|t| t.strip_suffix('\''))
        .unwrap_or(written);
    let mut text = String::with_capacity(inside.len());
    let mut characters = inside.chars().peekable();
    while let Some(c) = characters.next() {
        match (c, characters.peek()) {
            ('\\', Some(&next)) if next == '\\' || next == '\'' => {
                text.push(next);
                characters.next();
            }
            _ => text.push(c),
        }
    }
    text
}

/// What an escape between double quotes stands for.
pub(super) fn double_quoted(escape: &str) -> String {
    let Some(rest) = escape.strip_prefix('\\') else {
        return escape.to_owned();
    };
    let code = |digits: &str, radix: u32| {
        u32::from_str_radix(digits, radix)
            .ok()
            .and_then(char::from_u32)
            .map(String::from)
    };
    match rest.chars().next() {
        Some('n') => "\n".to_owned(),
        Some('t') => "\t".to_owned(),
        Some('r') => "\r".to_owned(),
        Some('v') => "\u{b}".to_owned(),
        Some('e') => "\u{1b}".to_owned(),
        Some('f') => "\u{c}".to_owned(),
        Some('x' | 'X') => code(&rest[1..], 16).unwrap_or_else(|| escape.to_owned()),
        Some('u') => code(rest[1..].trim_matches(['{', '}']), 16).unwrap_or_else(|| escape.to_owned()),
        Some('0'..='7') => code(rest, 8).unwrap_or_else(|| escape.to_owned()),
        Some('\\' | '$' | '"') => rest.to_owned(),
        _ => escape.to_owned(),
    }
}

/// A whole number as PHP writes it; none when it does not fit.
pub(super) fn integer(written: &str) -> Option<i64> {
    let written = written.replace('_', "").to_ascii_lowercase();
    if let Some(hexadecimal) = written.strip_prefix("0x") {
        i64::from_str_radix(hexadecimal, 16).ok()
    } else if let Some(binary) = written.strip_prefix("0b") {
        i64::from_str_radix(binary, 2).ok()
    } else if let Some(octal) = written.strip_prefix("0o") {
        i64::from_str_radix(octal, 8).ok()
    } else if written.len() > 1 && written.starts_with('0') {
        i64::from_str_radix(&written, 8).ok()
    } else {
        written.parse().ok()
    }
}

/// An expression on one line, for the texts of a report; what is long or not read is left out with an ellipsis.
#[must_use]
pub fn unparse(expression: &Expr) -> String {
    let list = |arguments: &[Argument]| {
        arguments
            .iter()
            .map(|a| unparse(&a.value))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match &expression.kind {
        ExprKind::Null => "null".to_owned(),
        ExprKind::Bool(value) => value.to_string(),
        ExprKind::Int(value) => value.to_string(),
        ExprKind::Float(value) => value.clone(),
        ExprKind::Text(text) => format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'")),
        ExprKind::Template(parts) => {
            let inside: String = parts
                .iter()
                .map(|p| match p {
                    Part::Text(text) => text.clone(),
                    Part::Value(value) => format!("{{{}}}", unparse(value)),
                })
                .collect();
            format!("\"{inside}\"")
        }
        ExprKind::Var(name) => format!("${name}"),
        ExprKind::Array(items) => {
            let inside: Vec<String> = items
                .iter()
                .map(|i| match &i.key {
                    Some(key) => format!("{} => {}", unparse(key), unparse(&i.value)),
                    None => unparse(&i.value),
                })
                .collect();
            format!("[{}]", inside.join(", "))
        }
        ExprKind::Const(name) => name.clone(),
        ExprKind::ClassConst(class, name) => format!("{class}::{name}"),
        ExprKind::Property(object, name) => format!("{}->{name}", unparse(object)),
        ExprKind::StaticProperty(class, name) => format!("{class}::${name}"),
        ExprKind::Index(base, index) => format!(
            "{}[{}]",
            unparse(base),
            index.as_ref().map_or_default(|i| unparse(i))
        ),
        ExprKind::Call(name, arguments) => format!("{name}({})", list(arguments)),
        ExprKind::CallValue(callee, arguments) => format!("{}({})", unparse(callee), list(arguments)),
        ExprKind::MethodCall(object, name, arguments) => {
            format!("{}->{name}({})", unparse(object), list(arguments))
        }
        ExprKind::StaticCall(class, name, arguments) => format!("{class}::{name}({})", list(arguments)),
        ExprKind::New(class, arguments) => format!("new {class}({})", list(arguments)),
        ExprKind::Binary(operator, left, right) => {
            format!("{} {operator} {}", unparse(left), unparse(right))
        }
        ExprKind::Unary(operator, inner) => format!("{operator}{}", unparse(inner)),
        ExprKind::Assign(target, operator, value) => format!(
            "{} {} {}",
            unparse(target),
            match operator.as_deref() {
                None => "=".to_owned(),
                Some(super::SHARES) => super::SHARES.to_owned(),
                Some(operator) => format!("{operator}="),
            },
            unparse(value)
        ),
        ExprKind::Step(target, operator) => format!("{}{operator}", unparse(target)),
        ExprKind::Ternary(condition, then, otherwise) => format!(
            "{} ? {}: {}",
            unparse(condition),
            then.as_ref().map_or_default(|t| format!("{} ", unparse(t))),
            unparse(otherwise)
        ),
        ExprKind::Cast(to, inner) => format!("({to}) {}", unparse(inner)),
        ExprKind::Match(subject, _) => format!("match ({}) {{…}}", unparse(subject)),
        ExprKind::Closure(_) => "function () {…}".to_owned(),
        ExprKind::Throw(inner) => format!("throw {}", unparse(inner)),
        ExprKind::Include(path) => format!("require {}", unparse(path)),
        ExprKind::Unknown(..) => "…".to_owned(),
    }
}
