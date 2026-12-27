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

//! The statements of a function in Rust before they are written: what nobody uses is taken out, the changes that go
//! together are put in a transaction, and only then they become text.

use super::form::{alike, answered, clamped, denied, gathered, is_one};
use super::value::{Code, Ty};

/// Where the connection of a read goes in the code.
pub(super) const READS: char = '\u{1}';

/// Where the connection of a change goes.
pub(super) const WRITES: char = '\u{2}';

/// Where the connection of an event that is published goes, before the event.
pub(super) const PUBLISHES: char = '\u{3}';

/// What is left before a call that asks for a connection of its own, which nothing with a transaction open may do.
pub(super) const ASKS: char = '\u{4}';

/// What is left before a call that changes something by itself.
pub(super) const CHANGES: char = '\u{5}';

/// A statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Out {
    /// Gives a name to a value.
    Let {
        /// The name.
        name: String,
        /// Its variable.
        variable: usize,
        /// The value.
        code: String,
    },
    /// Does something.
    Do(String),
    /// Runs one of several blocks.
    If {
        /// Each condition with its block.
        branches: Vec<(String, Vec<Out>)>,
        /// What runs when none holds.
        otherwise: Option<Vec<Out>>,
    },
    /// Gives a name to a value one of several blocks works out.
    LetIf {
        /// The name.
        name: String,
        /// Its variable.
        variable: usize,
        /// Each condition with its block and the value; without a value, the block leaves the function.
        branches: Vec<(String, Vec<Out>, Option<String>)>,
        /// The same when none holds.
        otherwise: (Vec<Out>, Option<String>),
    },
    /// Gives a name to a value that may not be there, or leaves.
    Guard {
        /// The name.
        name: String,
        /// Its variable.
        variable: usize,
        /// The value.
        code: String,
        /// What leaves the function.
        otherwise: Vec<Out>,
    },
    /// Goes through a list.
    For {
        /// The name of each element, with what takes it apart.
        pattern: String,
        /// Its variable.
        variable: usize,
        /// The list.
        over: String,
        /// The block.
        body: Vec<Out>,
    },
    /// Leaves the function with a value.
    Return(Option<Code>),
    /// Leaves the function with an error.
    Fail(String),
    /// Leaves a loop.
    Break,
    /// Goes to the next turn of a loop.
    Continue,
    /// Opens a transaction.
    Begin,
    /// Keeps what a transaction changed.
    Commit,
}

impl Out {
    /// Calls `visit` with every piece of code of it and of what is inside, and says whether it repeats.
    fn each<'o>(&'o self, inside: bool, visit: &mut dyn FnMut(&'o str, bool)) {
        let all = |list: &'o [Self], visit: &mut dyn FnMut(&'o str, bool)| {
            for out in list {
                out.each(inside, visit);
            }
        };
        match self {
            Self::Let { code, .. } | Self::Do(code) | Self::Fail(code) => visit(code, inside),
            Self::If { branches, otherwise } => {
                for (condition, block) in branches {
                    visit(condition, inside);
                    all(block, visit);
                }
                all(otherwise.as_deref().unwrap_or_default(), visit);
            }
            Self::LetIf {
                branches, otherwise, ..
            } => {
                for (condition, block, value) in branches {
                    visit(condition, inside);
                    all(block, visit);
                    visit(value.as_deref().unwrap_or(""), inside);
                }
                all(&otherwise.0, visit);
                visit(otherwise.1.as_deref().unwrap_or(""), inside);
            }
            Self::Guard { code, otherwise, .. } => {
                visit(code, inside);
                all(otherwise, visit);
            }
            Self::For { over, body, .. } => {
                visit(over, inside);
                for out in body {
                    out.each(true, visit);
                }
            }
            Self::Return(Some(value)) => visit(&value.text, inside),
            Self::Return(None) | Self::Break | Self::Continue | Self::Begin | Self::Commit => {}
        }
    }

    /// The names it gives, with their variables, and those of what is inside.
    fn gives<'o>(&'o self, found: &mut Vec<(&'o str, usize)>) {
        let mut inside: Vec<&'o [Self]> = Vec::new();
        match self {
            Self::If { branches, otherwise } => {
                inside.extend(branches.iter().map(|(_, block)| block.as_slice()));
                inside.extend(otherwise.as_deref());
            }
            Self::LetIf {
                branches, otherwise, ..
            } => {
                inside.extend(branches.iter().map(|(_, block, _)| block.as_slice()));
                inside.push(&otherwise.0);
            }
            Self::Guard { otherwise: block, .. } | Self::For { body: block, .. } => inside.push(block),
            _ => {}
        }
        for out in inside.into_iter().flatten() {
            out.gives(found);
        }
        match self {
            Self::Let { name, variable, .. }
            | Self::LetIf { name, variable, .. }
            | Self::Guard { name, variable, .. }
            | Self::For {
                pattern: name,
                variable,
                ..
            } => found.push((name, *variable)),
            _ => {}
        }
    }

    /// Whether it leaves the function or the turn of a loop, whatever happens.
    pub(super) fn leaves(&self) -> bool {
        match self {
            Self::Return(_) | Self::Fail(_) | Self::Break | Self::Continue => true,
            Self::If {
                branches,
                otherwise: Some(otherwise),
            } => branches.iter().all(|(_, b)| ends(b)) && ends(otherwise),
            _ => false,
        }
    }

    /// Whether it is a choice that does nothing.
    fn is_idle(&self) -> bool {
        matches!(self, Self::If { branches, otherwise: None }
            if branches.iter().all(|(condition, block)| block.is_empty() && !acts(condition)))
    }

    /// Whether it changes something.
    pub(super) fn changes(&self) -> bool {
        self.has(WRITES) || self.has(PUBLISHES) || self.has(CHANGES)
    }

    /// Whether a mark is anywhere in it.
    pub(super) fn has(&self, mark: char) -> bool {
        let mut found = false;
        self.each(false, &mut |code, _| found |= code.contains(mark));
        found
    }
}

/// Every value a block leaves the function with; nothing for a bare one.
pub(super) fn answers(block: &[Out], found: &mut Vec<Option<Code>>) {
    for out in block {
        match out {
            Out::Return(value) => found.push(value.clone()),
            Out::If { branches, otherwise } => {
                for (_, inside) in branches {
                    answers(inside, found);
                }
                answers(otherwise.as_deref().unwrap_or_default(), found);
            }
            Out::LetIf {
                branches, otherwise, ..
            } => {
                for (_, inside, _) in branches {
                    answers(inside, found);
                }
                answers(&otherwise.0, found);
            }
            Out::Guard { otherwise, .. } => answers(otherwise, found),
            Out::For { body, .. } => answers(body, found),
            _ => {}
        }
    }
}

/// Gives another form to every value a block leaves the function with, and says whether each one has it.
pub(super) fn answer_as(block: &mut [Out], form: &dyn Fn(&Code) -> Option<Code>) -> bool {
    block.iter_mut().all(|out| match out {
        Out::Return(Some(value)) => match form(value) {
            Some(formed) => {
                *value = formed;
                true
            }
            None => false,
        },
        Out::If { branches, otherwise } => {
            branches.iter_mut().all(|(_, inside)| answer_as(inside, form))
                && answer_as(otherwise.as_deref_mut().unwrap_or_default(), form)
        }
        Out::LetIf {
            branches, otherwise, ..
        } => {
            branches.iter_mut().all(|(_, inside, _)| answer_as(inside, form))
                && answer_as(&mut otherwise.0, form)
        }
        Out::Guard { otherwise, .. } => answer_as(otherwise, form),
        Out::For { body, .. } => answer_as(body, form),
        _ => true,
    })
}

/// Some code without what is between its quotes.
pub(crate) fn outside(code: &str) -> String {
    let mut text = String::with_capacity(code.len());
    let (mut quoted, mut escaped) = (false, false);
    for c in code.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            _ if quoted => {}
            _ => text.push(c),
        }
    }
    text
}

/// Whether some code waits for something.
pub(super) fn awaits(code: &str) -> bool {
    outside(code).contains(".await")
}

/// Whether some code may fail.
pub(super) fn may_fail(code: &str) -> bool {
    outside(code).contains('?')
}

/// Whether a block may leave the function with an error.
pub(super) fn fails(block: &[Out]) -> bool {
    block.iter().any(|out| {
        let mut found = matches!(out, Out::Begin | Out::Commit);
        out.each(false, &mut |code, _| found |= may_fail(code));
        found || raises(out)
    })
}

/// Whether a statement raises an error.
fn raises(out: &Out) -> bool {
    let any = |block: &[Out]| block.iter().any(raises);
    match out {
        Out::Fail(_) | Out::Begin | Out::Commit => true,
        Out::If { branches, otherwise } => {
            branches.iter().any(|(_, b)| any(b)) || any(otherwise.as_deref().unwrap_or_default())
        }
        Out::LetIf {
            branches, otherwise, ..
        } => branches.iter().any(|(_, b, _)| any(b)) || any(&otherwise.0),
        Out::Guard { otherwise, .. } => any(otherwise),
        Out::For { body, .. } => any(body),
        _ => false,
    }
}

/// The names a block gives whose value, or the last one they are given, nothing after them reads.
pub(super) fn unused(block: &[Out]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (position, out) in block.iter().enumerate() {
        if let Out::Let { name, .. } | Out::LetIf { name, .. } | Out::Guard { name, .. } = out {
            names.retain(|n| n != name);
            if !reads(&block[position + 1..], name) || is_stale(&block[position + 1..], name) {
                names.push(name.clone());
            }
        }
    }
    names
}

/// Whether a block reads a name, and does not only give it another value.
fn reads(block: &[Out], name: &str) -> bool {
    let mut found = false;
    for out in block {
        out.each(false, &mut |code, _| {
            let given = code.strip_prefix(name).and_then(|rest| rest.strip_prefix(" = "));
            found |= uses(given.unwrap_or(code), name);
        });
    }
    found
}

/// Whether the last thing a block does with a name is to give it another value.
fn is_stale(block: &[Out], name: &str) -> bool {
    let mut is_given = false;
    for out in block {
        out.each(false, &mut |code, _| {
            let value = code.strip_prefix(name).and_then(|rest| rest.strip_prefix(" = "));
            is_given = value.is_some() || is_given && !uses(code, name);
        });
    }
    is_given
}

/// Whether what goes after a name only asks it for something.
fn is_asked(rest: &str) -> bool {
    let asks = [
        ".as_",
        ".clone()",
        ".concat()",
        ".contains(",
        ".is_",
        ".iter()",
        ".join(",
        ".len()",
    ];
    asks.iter().any(|ask| rest.starts_with(ask)) && !outside(rest).contains(" = ")
}

/// Of the variables that change in a function, those that change in this part of it.
pub(super) fn changing(block: &[Out], changes: &[bool]) -> Vec<bool> {
    let mut given = Vec::new();
    for out in block {
        out.gives(&mut given);
    }
    let mut codes = Vec::new();
    for out in block {
        out.each(false, &mut |code, _| codes.push(code));
    }
    let is_given = |name: &str| {
        codes.iter().any(|code| {
            code.strip_prefix(name)
                .is_some_and(|rest| rest.starts_with(" = ") || rest.starts_with('.') && !is_asked(rest))
                || code.contains(&format!("&mut {name}"))
        })
    };
    let mut found = vec![false; changes.len()];
    for (name, variable) in given {
        if let (Some(true), Some(place)) = (changes.get(variable), found.get_mut(variable)) {
            *place = is_given(name);
        }
    }
    found
}

/// Whether a block always leaves.
pub(super) fn ends(block: &[Out]) -> bool {
    block.last().is_some_and(Out::leaves)
}

/// The names in some code, those written inside its texts between braces included.
fn names(code: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let bytes = code.as_bytes();
    let (mut at, mut start) = (0, None);
    let (mut quoted, mut inside) = (false, false);
    while at <= bytes.len() {
        let byte = bytes.get(at).copied().unwrap_or(b' ');
        let is_name = byte.is_ascii_alphanumeric() || byte == b'_';
        if is_name && (!quoted || inside) {
            start.get_or_insert(at);
        } else if let Some(from) = start.take() {
            found.push(&code[from..at]);
        }
        match byte {
            b'\\' if quoted => at += 1,
            b'"' => (quoted, inside) = (!quoted, false),
            b'{' if quoted => inside = true,
            b'}' | b' ' if quoted => inside = false,
            _ => {}
        }
        at += 1;
    }
    found
}

/// Whether some code uses a name.
pub(super) fn uses(code: &str, name: &str) -> bool {
    names(code).contains(&name)
}

/// Whether some code uses what a name holds, and not a field that is called the same.
pub(super) fn rests_on(code: &str, name: &str) -> bool {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        let before = &code[..at];
        let of_another = before.ends_with('.') && !before.ends_with("..");
        !of_another && !before.ends_with(is_name) && !code[at + name.len()..].starts_with(is_name)
    })
}

/// Whether some code may fail or wait, so it is kept even when nobody uses its value.
fn acts(code: &str) -> bool {
    may_fail(code) || awaits(code) || code.contains([READS, WRITES, PUBLISHES, ASKS, CHANGES])
}

/// Takes out the names nobody uses; what may fail is still done.
pub(super) fn tidy(block: &mut Vec<Out>) {
    sweep(block, &|_| false, &|_| false);
}

/// Takes out of the beginning of a function the names nobody uses in the blocks inside it, and the lists and values that
/// are still empty, of which nobody can tell what they hold; the others stay for whoever goes on with it.
pub(super) fn tidy_beginning(block: &mut Vec<Out>) {
    sweep(block, &|_| false, &|code| !matches!(code, "Vec::new()" | "None"));
}

/// Takes the names nobody uses out of a block and of those inside. A name is only seen by what goes after it in its
/// block and, when the block gives a value, by `given`; `stays` keeps some of this block and of no other.
fn sweep(block: &mut Vec<Out>, given: &dyn Fn(&str) -> bool, stays: &dyn Fn(&str) -> bool) {
    let mut later: Vec<Out> = Vec::with_capacity(block.len());
    for mut out in std::mem::take(block).into_iter().rev() {
        match &mut out {
            Out::Let { name, code, .. } if !given(name) && !uses_name(&later, name) && !stays(code) => {
                if acts(code) {
                    later.push(Out::Do(std::mem::take(code)));
                }
                continue;
            }
            Out::LetIf {
                name,
                branches,
                otherwise,
                ..
            } if !given(name) && !uses_name(&later, name) && !stays("") => {
                let does = |(mut block, value): (Vec<Out>, Option<String>)| {
                    block.extend(value.filter(|v| acts(v)).map(Out::Do));
                    block
                };
                let mut chosen = vec![Out::If {
                    branches: std::mem::take(branches)
                        .into_iter()
                        .map(|(condition, block, value)| (condition, does((block, value))))
                        .collect(),
                    otherwise: Some(does(std::mem::take(otherwise))),
                }];
                tidy(&mut chosen);
                chosen.retain(|out| !out.is_idle());
                later.append(&mut chosen);
                continue;
            }
            Out::If { branches, otherwise } => {
                for (condition, inside) in branches.iter_mut() {
                    tidy(inside);
                    unnamed(condition, |name| uses_name(inside, name));
                }
                if let Some(inside) = otherwise {
                    tidy(inside);
                }
                joined(branches, otherwise);
                if let Some(does) = only_asks(branches, otherwise.as_deref()) {
                    out = does;
                }
            }
            Out::LetIf {
                branches, otherwise, ..
            } => {
                for (condition, inside, value) in branches.iter_mut() {
                    let given = |name: &str| value.as_ref().is_some_and(|v| uses(v, name));
                    sweep(inside, &given, &|_| false);
                    unnamed(condition, |name| uses_name(inside, name) || given(name));
                }
                let (inside, value) = otherwise;
                sweep(
                    inside,
                    &|name| value.as_ref().is_some_and(|v| uses(v, name)),
                    &|_| false,
                );
            }
            Out::Guard {
                name,
                code,
                otherwise,
                ..
            } => {
                tidy(otherwise);
                if !given(name) && !uses_name(&later, name) && !stays(code) {
                    let asked = format!("{}.is_none()", code.trim_start_matches('&'));
                    out = Out::If {
                        branches: vec![(asked, std::mem::take(otherwise))],
                        otherwise: None,
                    };
                }
            }
            Out::For {
                pattern, over, body, ..
            } => {
                tidy(body);
                let only_reads = !over.contains([WRITES, PUBLISHES, CHANGES]);
                if body.is_empty() && only_reads && (over.contains(READS) || !acts(over)) {
                    continue;
                }
                if !pattern.starts_with('(') && !uses_name(body, pattern) {
                    "_".clone_into(pattern);
                }
            }
            _ => {}
        }
        if out.is_idle() {
            continue;
        }
        later.push(out);
    }
    later.reverse();
    gathered(&mut later);
    clamped(&mut later);
    answered(&mut later);
    *block = later;
}

/// What a choice that does nothing asks, when asking it does something.
fn only_asks(branches: &[(String, Vec<Out>)], otherwise: Option<&[Out]>) -> Option<Out> {
    let ([(condition, inside)], None) = (branches, otherwise) else {
        return None;
    };
    (inside.is_empty() && acts(condition) && !condition.contains("let "))
        .then(|| Out::Do(condition.trim_start_matches('!').to_owned()))
}

/// Whether the statements of a block use a name.
fn uses_name(block: &[Out], name: &str) -> bool {
    let mut found = false;
    for out in block {
        out.each(false, &mut |code, _| found |= uses(code, name));
    }
    found
}

/// Asks only whether something is there when the name a condition gives it is not used.
pub(super) fn unnamed(condition: &mut String, used: impl Fn(&str) -> bool) {
    let Some((name, rest)) = condition
        .strip_prefix("let Some(")
        .and_then(|rest| rest.split_once(") = "))
    else {
        return;
    };
    let mut depth = 0_i32;
    let end = rest.char_indices().find_map(|(at, c)| {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        (depth == 0 && rest[at..].starts_with(" && ")).then_some(at)
    });
    let (value, others) = rest.split_at(end.unwrap_or(rest.len()));
    if used(name) || uses(others, name) {
        return;
    }
    let value = value.trim_start_matches('&');
    *condition = format!("{value}.is_some(){others}");
}

/// Puts the changes that go together in a transaction: two of them or more, those of a loop, and a change with the event
/// that tells it. It is only done when nothing between them asks for another connection.
pub(super) fn together(block: &mut Vec<Out>) {
    let touches = |out: &Out| out.has(WRITES) || out.has(PUBLISHES);
    let (Some(first), Some(last)) = (block.iter().position(touches), block.iter().rposition(touches)) else {
        return;
    };
    let range = &block[first..=last];
    let (mut writes, mut publishes) = (0, 0);
    for out in range {
        out.each(false, &mut |code, repeats| {
            writes += code.matches(WRITES).count() * if repeats { 2 } else { 1 };
            publishes += code.matches(PUBLISHES).count();
        });
    }
    if range.iter().any(|o| o.has(ASKS)) || writes == 0 || writes + publishes < 2 {
        return;
    }
    let mut inside: Vec<Out> = block.drain(first..=last).collect();
    connect(&mut inside);
    inside.insert(0, Out::Begin);
    if !ends(&inside) {
        inside.push(Out::Commit);
    }
    let after = block.split_off(first);
    block.extend(inside);
    block.extend(after);
}

/// Gives the transaction to the code of a block, and keeps it before leaving.
fn connect(block: &mut Vec<Out>) {
    let give = |code: &mut String| {
        *code = code
            .replace([READS, WRITES], "&mut *tx")
            .replace(PUBLISHES, "&mut tx, ");
    };
    let mut done = Vec::with_capacity(block.len());
    for mut out in std::mem::take(block) {
        match &mut out {
            Out::Let { code, .. } | Out::Do(code) | Out::Fail(code) => give(code),
            Out::If { branches, otherwise } => {
                for (condition, inside) in branches {
                    give(condition);
                    connect(inside);
                }
                if let Some(inside) = otherwise {
                    connect(inside);
                }
            }
            Out::LetIf {
                branches, otherwise, ..
            } => {
                for (condition, inside, value) in branches {
                    give(condition);
                    connect(inside);
                    if let Some(value) = value {
                        give(value);
                    }
                }
                connect(&mut otherwise.0);
                if let Some(value) = &mut otherwise.1 {
                    give(value);
                }
            }
            Out::Guard { code, otherwise, .. } => {
                give(code);
                connect(otherwise);
            }
            Out::For { over, body, .. } => {
                give(over);
                connect(body);
            }
            Out::Return(value) => {
                if let Some(value) = value.as_mut().filter(|v| acts(&v.text)) {
                    give(&mut value.text);
                    done.push(Out::Do(format!("let kept = {}", value.text)));
                    "kept".clone_into(&mut value.text);
                    value.whole = true;
                }
                done.push(Out::Commit);
            }
            Out::Break | Out::Continue | Out::Begin | Out::Commit => {}
        }
        done.push(out);
    }
    *block = done;
}

/// What a function knows when it is written.
pub(super) struct Writing<'w> {
    /// Whether each variable changes.
    pub(super) changes: &'w [bool],
    /// Whether each variable is still empty, so that Rust cannot tell its type.
    pub(super) open: &'w [bool],
    /// What it answers.
    pub(super) answers: &'w Ty,
    /// Whether it may fail.
    pub(super) fails: bool,
}

impl Writing<'_> {
    /// A value the function answers, as it is left with.
    fn answer(&self, value: Option<&Code>) -> String {
        let text = value.map_or("()", |v| v.text.as_str());
        if !self.fails {
            return if *self.answers == Ty::Nothing {
                String::new()
            } else {
                text.to_owned()
            };
        }
        let is_own = text.trim_start_matches([ASKS, CHANGES]).starts_with("self.");
        let is_own = is_own && text.ends_with(".await?") && is_one(text);
        let single = (value.is_some_and(|v| v.whole) || is_own) && !text.contains("if ");
        match text.strip_suffix('?').filter(|_| single) {
            Some(result) => result.to_owned(),
            None => format!("Ok({text})"),
        }
    }

    /// Whether a variable changes.
    fn is_changed(&self, variable: usize) -> bool {
        self.changes.get(variable).copied().unwrap_or_default()
    }

    /// The name of a variable, with what says that it changes.
    fn named(&self, name: &str, variable: usize) -> String {
        if self.is_changed(variable) {
            format!("mut {name}")
        } else {
            name.to_owned()
        }
    }

    /// A block; the last statement of the function is its value.
    pub(super) fn block(&self, block: &[Out], last: bool) -> String {
        let mut text = String::new();
        let mut block = block;
        let mut end = None;
        if let [before @ .., given, Out::Return(Some(value))] = block
            && last
            && let Some(value) = self.at_once(given, value)
        {
            block = before;
            end = Some(self.answer(Some(&value)) + "\n");
        }
        for (position, out) in block.iter().enumerate() {
            text.push_str(&self.statement(out, last && end.is_none() && position + 1 == block.len()));
        }
        text + end.as_deref().unwrap_or_default()
    }

    /// The value a function ends with, when it is only what the statement before gave a name to.
    fn at_once(&self, given: &Out, value: &Code) -> Option<Code> {
        let (Out::Let { name, variable, .. } | Out::LetIf { name, variable, .. }) = given else {
            return None;
        };
        if value.text.strip_suffix(".clone()").unwrap_or(&value.text) != name || self.is_changed(*variable) {
            return None;
        }
        let text = match given {
            Out::Let { code, .. } if !self.fails && !code.starts_with('&') => code.clone(),
            Out::LetIf {
                branches, otherwise, ..
            } => self.chosen(branches, otherwise),
            _ => return None,
        };
        Some(Code {
            text,
            ..value.clone()
        })
    }

    /// The blocks of a choice.
    fn choice(&self, branches: &[(String, Vec<Out>)], otherwise: Option<&[Out]>, last: bool) -> String {
        if let ([(condition, block)], Some(other)) = (branches, otherwise)
            && let Some(holds) = denied(condition)
        {
            return self.choice(&[(holds.to_owned(), other.to_vec())], Some(block), last);
        }
        let mut text = String::new();
        for (position, (condition, block)) in branches.iter().enumerate() {
            text.push_str(if position == 0 { "if " } else { " else if " });
            text.push_str(&format!("{condition} {{\n{}}}", self.block(block, last)));
        }
        if let Some(block) = otherwise {
            text.push_str(&format!(" else {{\n{}}}", self.block(block, last)));
        }
        text + "\n"
    }

    /// The value one of several blocks works out.
    fn chosen(
        &self,
        branches: &[(String, Vec<Out>, Option<String>)],
        otherwise: &(Vec<Out>, Option<String>),
    ) -> String {
        if let [(condition, block, value)] = branches
            && let Some(holds) = denied(condition)
        {
            let holds = (holds.to_owned(), otherwise.0.clone(), otherwise.1.clone());
            return self.chosen(&[holds], &(block.clone(), value.clone()));
        }
        let block = |block: &[Out], value: &Option<String>| {
            format!(
                "{{\n{}{}\n}}",
                self.block(block, false),
                value.as_deref().unwrap_or("")
            )
        };
        let chosen: Vec<String> = branches
            .iter()
            .map(|(condition, inside, value)| format!("if {condition} {}", block(inside, value)))
            .collect();
        format!(
            "{} else {}",
            chosen.join(" else "),
            block(&otherwise.0, &otherwise.1)
        )
    }

    /// A statement.
    fn statement(&self, out: &Out, last: bool) -> String {
        match out {
            Out::Let { name, variable, code } if name == code && !self.is_changed(*variable) => String::new(),
            Out::Let { name, variable, code } => {
                let open = self.open.get(*variable).copied().unwrap_or_default();
                let code = match code.as_str() {
                    "Vec::new()" if open => "Vec::<Value>::new()",
                    "None" if open => "None::<Value>",
                    code => code,
                };
                format!("let {} = {code};\n", self.named(name, *variable))
            }
            Out::Do(code) => format!("{};\n", in_place(code).as_deref().unwrap_or(code)),
            Out::If { branches, otherwise } => {
                self.choice(branches, otherwise.as_deref(), last && out.leaves())
            }
            Out::LetIf {
                name,
                variable,
                branches,
                otherwise,
            } => format!(
                "let {} = {};\n",
                self.named(name, *variable),
                self.chosen(branches, otherwise)
            ),
            Out::Guard {
                name,
                variable,
                code,
                otherwise,
            } => format!(
                "let Some({}) = {code} else {{\n{}}};\n",
                self.named(name, *variable),
                self.block(otherwise, false)
            ),
            Out::For {
                pattern,
                variable,
                over,
                body,
            } => format!(
                "for {} in {over} {{\n{}}}\n",
                self.named(pattern, *variable),
                self.block(body, false)
            ),
            Out::Return(value) if last => self.answer(value.as_ref()) + "\n",
            Out::Return(value) => format!("return {};\n", self.answer(value.as_ref())),
            Out::Fail(error) if last => format!("Err({error})\n"),
            Out::Fail(error) => format!("return Err({error});\n"),
            Out::Break => "break;\n".to_owned(),
            Out::Continue => "continue;\n".to_owned(),
            Out::Begin => "let mut tx = self.db.begin().await?;\n".to_owned(),
            Out::Commit => "tx.commit().await.map_err(kampus_db::classify)?;\n".to_owned(),
        }
    }
}

/// Another text for a variable that has one, put where the other was; nothing when the statement is not that.
fn in_place(code: &str) -> Option<String> {
    let (name, value) = code.split_once(" = ")?;
    let is_path = |text: &str| {
        text.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))
    };
    let is_text = |text: &str| text.starts_with('"') && text.ends_with('"') && outside(text).is_empty();
    if !is_path(name) {
        return None;
    }
    if let Some(from) = value.strip_suffix(".clone()").filter(|from| is_path(from)) {
        return Some(format!("{name}.clone_from(&{from})"));
    }
    let from = value.strip_suffix(".to_owned()")?;
    let is_chosen = from.starts_with("(if ") && is_one(from);
    (is_path(from) || is_text(from) || is_chosen).then(|| format!("{from}.clone_into(&mut {name})"))
}

/// A choice inside another one that does nothing else, as one choice; what one of them does when it does not hold stays
/// where it is. Those that follow each other and do the same are one too.
fn joined(branches: &mut Vec<(String, Vec<Out>)>, otherwise: &mut Option<Vec<Out>>) {
    if otherwise.as_ref().is_some_and(Vec::is_empty) {
        *otherwise = None;
    }
    while let ([(condition, block)], None) = (branches.as_mut_slice(), &otherwise)
        && let [
            Out::If {
                branches: inside,
                otherwise: None,
            },
        ] = block.as_mut_slice()
        && let [(asked, does)] = inside.as_mut_slice()
    {
        let beside = |text: &str| {
            if outside(text).contains("||") {
                format!("({text})")
            } else {
                text.to_owned()
            }
        };
        *condition = format!("{} && {}", beside(condition), beside(asked));
        *block = std::mem::take(does);
    }
    if let Some([Out::If { .. }]) = otherwise.as_deref()
        && let Some(Out::If {
            branches: inside,
            otherwise: last,
        }) = otherwise.take().and_then(|mut block| block.pop())
    {
        branches.extend(inside);
        *otherwise = last;
    }
    alike(branches);
}

/// The code of a function without the marks a transaction would have taken.
pub(super) fn plain(text: &str) -> String {
    text.replace([READS, WRITES], "self.db.pool()")
        .replace(&format!("self.publish_in({PUBLISHES}"), "self.publish(")
        .replace([ASKS, CHANGES], "")
}
