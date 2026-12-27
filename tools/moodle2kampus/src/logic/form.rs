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

//! How a translation is written so that whoever reads it, and the linter, find nothing to say of its form: a choice asks
//! what holds, a list is given its values at once and what is only read is not a list of its own.

use super::out::{Out, outside, uses};
use super::value::Code;

/// What is asked of a list that an array answers as well.
const READS: [&str; 5] = [".concat()", ".contains(", ".iter()", ".join(", ".len()"];

/// Whether some code is one value, with nothing beside it.
pub(super) fn is_one(code: &str) -> bool {
    let mut depth = 0_i32;
    outside(code).chars().all(|c| {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        depth > 0 || !matches!(c, ' ' | '&' | '|' | '=')
    })
}

/// The contrary of a condition that denies one value; nothing when it is another one.
pub(super) fn denied(condition: &str) -> Option<&str> {
    condition.strip_prefix('!').filter(|value| is_one(value))
}

/// Each comparison with its contrary.
const COMPARED: [(&str, &str); 6] = [
    (" == ", " != "),
    (" != ", " == "),
    (" <= ", " > "),
    (" >= ", " < "),
    (" < ", " >= "),
    (" > ", " <= "),
];

/// The contrary of a condition, each of its parts turned; nothing when one of them is not known well enough.
pub(super) fn contrary(condition: &str) -> Option<String> {
    let any = apart(condition, " || ");
    let turned: Option<Vec<String>> = any
        .iter()
        .map(|all| {
            let all: Option<Vec<String>> = apart(all, " && ").into_iter().map(turned).collect();
            let all = all?;
            Some(if all.len() > 1 && any.len() > 1 {
                format!("({})", all.join(" || "))
            } else {
                all.join(" || ")
            })
        })
        .collect();
    Some(turned?.join(" && "))
}

/// The contrary of a condition with one part.
fn turned(part: &str) -> Option<String> {
    if let Some(holds) = denied(part) {
        return Some(holds.to_owned());
    }
    if is_one(part) {
        for (is, is_not) in [(".is_none()", ".is_some()"), (".is_some()", ".is_none()")] {
            if let Some(value) = part.strip_suffix(is) {
                return Some(format!("{value}{is_not}"));
            }
        }
        for (is, is_not) in [
            (".is_some_and(|", ".is_none_or(|"),
            (".is_none_or(|", ".is_some_and(|"),
        ] {
            if let Some((value, rest)) = part.split_once(is)
                && is_one(value)
                && let Some((name, holds)) = rest.strip_suffix(')').and_then(|rest| rest.split_once("| "))
                && closing(part, value.len() + is.len() - 2) == Some(part.len() - 1)
            {
                return Some(format!("{value}{is_not}{name}| {})", contrary(holds)?));
            }
        }
        return Some(format!("!{part}"));
    }
    COMPARED
        .iter()
        .find_map(|(is, is_not)| match apart(part, is).as_slice() {
            [left, right] if is_one(left) && is_one(right) => Some(format!("{left}{is_not}{right}")),
            _ => None,
        })
}

/// Some code taken apart where something is outside any parenthesis and any text.
fn apart<'c>(code: &'c str, by: &str) -> Vec<&'c str> {
    let (mut parts, mut from, mut at) = (Vec::new(), 0, 0);
    while let Some(c) = code[at..].chars().next() {
        if code[at..].starts_with(by) {
            parts.push(&code[from..at]);
            at += by.len();
            from = at;
            continue;
        }
        at = match c {
            '(' | '[' | '{' | '"' => closing(code, at).unwrap_or(code.len() - 1),
            _ => at,
        };
        at += code[at..].chars().next().map_or(1, char::len_utf8);
    }
    parts.push(&code[from..]);
    parts
}

/// Answers what a condition says, when all that is left is to answer yes when it holds and no when it does not.
pub(super) fn answered(block: &mut Vec<Out>) {
    let [
        ..,
        Out::If {
            branches,
            otherwise: None,
        },
        Out::Return(Some(last)),
    ] = block.as_slice()
    else {
        return;
    };
    let [(condition, inside)] = branches.as_slice() else {
        return;
    };
    let [Out::Return(Some(first))] = inside.as_slice() else {
        return;
    };
    if names(condition) {
        return;
    }
    let Some(turned) = contrary(condition) else { return };
    let answer = match (first.text.as_str(), last.text.as_str()) {
        ("true", "false") => Code::condition(condition.clone(), turned),
        ("false", "true") => Code::condition(turned, condition.clone()),
        _ => return,
    };
    block.truncate(block.len() - 2);
    block.push(Out::Return(Some(answer)));
}

/// Where what opens at a place of some code closes.
fn closing(code: &str, from: usize) -> Option<usize> {
    let (mut depth, mut quoted, mut escaped) = (0_i32, false, false);
    code[from..].char_indices().find_map(|(at, c)| {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        (!quoted && depth == 0).then_some(from + at)
    })
}

/// Whether some code starts by asking a list for what an array has too.
fn only_reads(code: &str) -> bool {
    READS.iter().any(|read| code.starts_with(read))
}

/// Whether the list that `before` gives a name to is only read in what goes after it.
fn is_read_later(before: &str, after: &str) -> bool {
    let name = before
        .strip_suffix(" = ")
        .and_then(|b| b.rsplit_once("let "))
        .map(|(_, name)| name);
    let Some(name) = name.filter(|name| !name.contains(' ')) else {
        return false;
    };
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut uses = after
        .match_indices(name)
        .filter(|(at, _)| !after[..*at].ends_with(is_name) && !after[at + name.len()..].starts_with(is_name));
    let mut places = uses.by_ref().peekable();
    places.peek().is_some()
        && places.all(|(at, _)| !after[..at].ends_with('&') && only_reads(&after[at + name.len()..]))
}

/// Some code whose lists are arrays where they are only read.
pub(super) fn arrays(code: &str) -> String {
    const LIST: &str = "vec!";
    let mut text = code.to_owned();
    let mut from = 0;
    while let Some(at) = text[from..].find("vec![").map(|at| from + at) {
        from = at + LIST.len();
        let Some(end) = closing(&text, from) else {
            break;
        };
        let after = &text[end + 1..];
        if only_reads(after) || is_read_later(&text[..at], after) {
            text.replace_range(at..from, "");
            from = at;
        }
    }
    text
}

/// Gives a list, where it is made, the values that are put in it at once.
pub(super) fn gathered(block: &mut Vec<Out>) {
    let mut done: Vec<Out> = Vec::with_capacity(block.len());
    let mut values: Vec<String> = Vec::new();
    let close = |done: &mut Vec<Out>, values: &mut Vec<String>| {
        if let (Some(Out::Let { code, .. }), false) = (done.last_mut(), values.is_empty()) {
            *code = format!("vec![{}]", values.join(", "));
        }
        values.clear();
    };
    for out in std::mem::take(block) {
        if let (Some(Out::Let { name, code, .. }), Out::Do(does)) = (done.last(), &out)
            && (code == "Vec::new()" || code.starts_with("Vec::<") && code.ends_with(">::new()"))
            && let Some(rest) = does.strip_prefix(name.as_str())
            && let Some(rest) = rest.strip_prefix(".push")
            && closing(rest, 0) == Some(rest.len() - 1)
            && !uses(rest, name)
        {
            values.push(rest[1..rest.len() - 1].to_owned());
            continue;
        }
        close(&mut done, &mut values);
        done.push(out);
    }
    close(&mut done, &mut values);
    *block = done;
}

/// Keeps a number between two others in one statement.
pub(super) fn clamped(block: &mut Vec<Out>) {
    let mut at = 0;
    while at + 1 < block.len() {
        if let (Some((name, least)), Some((same, most))) =
            (limit(&block[at], " < "), limit(&block[at + 1], " > "))
            && name == same
            && matches!((least.parse::<i64>(), most.parse::<i64>()), (Ok(least), Ok(most)) if least < most)
        {
            block[at] = Out::Do(format!("{name} = {name}.clamp({least}, {most})"));
            block.remove(at + 1);
        }
        at += 1;
    }
}

/// The name of a number and the whole one it takes when it goes past it.
fn limit<'o>(out: &'o Out, past: &str) -> Option<(&'o str, &'o str)> {
    let Out::If {
        branches,
        otherwise: None,
    } = out
    else {
        return None;
    };
    let [(condition, block)] = branches.as_slice() else {
        return None;
    };
    let [Out::Do(does)] = block.as_slice() else {
        return None;
    };
    let limit = condition.split_once(past)?;
    let is_whole = limit.1.bytes().all(|b| b.is_ascii_digit());
    (is_whole && does.split_once(" = ") == Some(limit)).then_some(limit)
}

/// Puts together the branches that follow each other and do the same.
pub(super) fn alike<T: PartialEq>(branches: &mut Vec<(String, T)>) {
    let mut done: Vec<(String, T)> = Vec::with_capacity(branches.len());
    for (condition, does) in std::mem::take(branches) {
        match done.last_mut() {
            Some((before, same)) if *same == does && !names(before) && !names(&condition) => {
                before.push_str(" || ");
                before.push_str(&condition);
            }
            _ => done.push((condition, does)),
        }
    }
    *branches = done;
}

/// Whether a condition gives a name to something.
fn names(condition: &str) -> bool {
    condition.contains("let ")
}
