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

//! A function while it is translated: what each of its variables holds, the statements written so far, and why it stops
//! when something is not certain.

use std::collections::{BTreeMap, BTreeSet};

use super::Program;
use super::condition::{Asked, Test, path};
pub(super) use super::known::{Fields, Held};
use super::known::{Known, Slot, Variable};
use super::objects::{Objects, objects};
use super::out::{Out, awaits, ends, may_fail, uses};
use super::value::{Absent, Code, Fixed, How, Seen, Ty, fit};
use crate::model::name;
use crate::php::{Block, ClassDecl, Expr, ExprKind, If, Part, SHARES, Stmt, StmtKind, expressions};

/// Why a function is not written further, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Stop {
    /// The line.
    pub(super) line: usize,
    /// Why, as a sentence without its full stop.
    pub(super) why: String,
}

/// What a step answers, unless it is not certain.
pub(super) type Done<T> = Result<T, Stop>;

/// Stops at an expression.
pub(super) fn stop<T>(at: &Expr, why: impl Into<String>) -> Done<T> {
    Err(Stop {
        line: at.span.line,
        why: why.into(),
    })
}

/// Why something that runs or not cannot be written.
const SOMETIMES: &str = "something is done only when a part of a condition holds";

/// The variables of the platform, which no function gives another value.
const PLATFORM: &[&str] = &[
    "CFG", "COURSE", "DB", "FULLME", "OUTPUT", "PAGE", "SCRIPT", "SESSION", "SITE", "USER", "this",
];

/// Why a field of an object that two names may have is not changed.
const SHARED: &str = "it changes an object that something else may hold too";

/// How many times the block of a loop is read before it is given up.
const TURNS: usize = 8;

/// What is known at each place where a loop goes on with its next turn or is left.
#[derive(Debug, Clone, Default)]
struct Leaves {
    /// Where it goes on.
    again: Vec<Known>,
    /// Where it is left.
    left: Vec<Known>,
}

/// A loop over a list.
struct Loop<'l> {
    /// The variable of each element.
    php: &'l str,
    /// The variable of its key.
    key: Option<&'l str>,
    /// Whether nobody else holds the elements.
    lone: bool,
    /// Whether the block changes a field of the element.
    changes: bool,
    /// The list.
    list: Code,
    /// The type of the elements.
    of: Ty,
}

/// Where a translation was.
#[derive(Clone)]
struct Saved {
    /// How many statements it had.
    out: usize,
    /// What it knew.
    known: Known,
    /// The names in use.
    names: BTreeMap<String, String>,
    /// What its variables have.
    types: Vec<Slot>,
    /// What it knew where the loops around are left.
    leaves: Vec<Leaves>,
    /// The errors.
    errors: BTreeSet<String>,
    /// Whether it changed something.
    writes: bool,
}

/// The names of what every function may have.
const TAKEN: &[&str] = &[
    "actor", "asked", "between", "carried", "count", "event", "filled", "json", "kept", "later", "messages",
    "only", "person", "row", "self", "sql", "trimmed", "tx", "waiting",
];

/// A function while it is translated.
pub(super) struct Body<'b, 'm> {
    /// The plugin.
    pub(super) program: &'b mut Program<'m>,
    /// The class that holds it.
    pub(super) class: Option<&'m ClassDecl>,
    /// What is known now.
    pub(super) known: Known,
    /// The statements of the block that is being written.
    pub(super) out: Vec<Out>,
    /// What the values of each variable have in common.
    pub(super) types: Vec<Slot>,
    /// What it answers, when it is known before.
    pub(super) wanted: Option<Ty>,
    /// The type each variable that is answered has.
    hints: BTreeMap<String, Ty>,
    /// The variables that get a value inside a block.
    inner: BTreeSet<String>,
    /// The names in use, with the variable of each.
    names: BTreeMap<String, String>,
    /// How many names it made.
    made: usize,
    /// The number of the block.
    depth: usize,
    /// What is known where each of the loops around is left.
    leaves: Vec<Leaves>,
    /// The variables whose fields change while something else may hold the same object.
    shared: BTreeSet<String>,
    /// How many times each variable is named.
    counts: BTreeMap<String, usize>,
    /// Whether what is worked out now may never be: nothing goes before it.
    pub(super) unsettled: bool,
    /// How many variables were given a value in the middle of an expression.
    pub(super) assigned: usize,
    /// Whether somebody asks: a job and a listener have nobody.
    pub(super) actor: bool,
    /// The errors it fails with, for its documentation.
    pub(super) errors: BTreeSet<String>,
    /// Whether it changes something.
    pub(super) writes: bool,
}

impl<'b, 'm> Body<'b, 'm> {
    /// A function before its first statement.
    pub(super) fn new(
        program: &'b mut Program<'m>,
        class: Option<&'m ClassDecl>,
        wanted: Option<Ty>,
        actor: bool,
    ) -> Self {
        Self {
            program,
            class,
            known: Known::default(),
            out: Vec::new(),
            types: Vec::new(),
            wanted,
            hints: BTreeMap::new(),
            inner: BTreeSet::new(),
            names: BTreeMap::new(),
            made: 0,
            depth: 0,
            leaves: Vec::new(),
            shared: BTreeSet::new(),
            counts: BTreeMap::new(),
            unsettled: false,
            assigned: 0,
            actor,
            errors: BTreeSet::new(),
            writes: false,
        }
    }

    /// Reads what the statements say of the variables before they are translated.
    pub(super) fn prepare(&mut self, block: &Block) {
        inner(block, false, &mut self.inner);
        Objects {
            shared: self.shared,
            counts: self.counts,
        } = objects(block);
        let Some(wanted) = &self.wanted else { return };
        returned(block, &mut |e| {
            if let ExprKind::Var(variable) = &e.kind {
                self.hints.insert(variable.clone(), wanted.clone());
            }
        });
    }

    /// Gives a parameter its value; one that changes inside a block becomes a variable first.
    pub(super) fn parameter(&mut self, php: &str, held: Held) {
        if let Held::Value(code) = &held
            && self.inner.contains(php)
        {
            let (ty, text) = (code.ty.clone(), code.own());
            let name = self.named(php, &ty);
            let number = self.number(ty.clone(), code.seen());
            self.out.push(Out::Let {
                name: name.clone(),
                variable: number,
                code: text,
            });
            self.keep(php, Held::Value(Code::held(name, ty)), Some(number));
            return;
        }
        if let Held::Value(code) | Held::Thing(code) = &held {
            self.names.insert(code.text.clone(), php.to_owned());
        }
        self.keep(php, held, None);
    }

    /// The number of a new variable.
    pub(super) fn number(&mut self, ty: Ty, seen: Seen) -> usize {
        self.types.push(Slot {
            ty,
            changes: false,
            seen,
        });
        self.types.len() - 1
    }

    /// Notes what a variable holds.
    pub(super) fn keep(&mut self, php: &str, held: Held, number: Option<usize>) {
        self.known.forget_found(php);
        self.known.variables.insert(
            php.to_owned(),
            Variable {
                held,
                number,
                depth: self.depth,
                home: self.depth,
            },
        );
    }

    /// The name of a variable in Rust.
    pub(super) fn named(&mut self, php: &str, ty: &Ty) -> String {
        let base = match ty {
            Ty::Opt(inner) => inner,
            other => other,
        };
        let wanted = match base {
            Ty::Uuid if php == "id" || name::is_reference(php) => name::reference(php),
            Ty::Instant => name::column(php),
            _ => name::free(name::snake(php)),
        };
        self.owned(php, &wanted)
    }

    /// A name of its own for a value no variable of the plugin held.
    pub(super) fn made(&mut self, wanted: &str) -> String {
        self.made += 1;
        let owner = format!("={}", self.made);
        self.owned(&owner, wanted)
    }

    /// The name of what was found at a path: always the same one, so what was known by it before is not sure any more.
    pub(super) fn found_at(&mut self, path: &str, wanted: &str) -> String {
        let name = self.owned(&format!("={path}"), wanted);
        self.known.disturb(&name);
        name
    }

    /// A name for an owner.
    fn owned(&mut self, owner: &str, wanted: &str) -> String {
        let mut unique = wanted.to_owned();
        let mut number = 2;
        while TAKEN.contains(&unique.as_str()) || self.names.get(&unique).is_some_and(|o| o != owner) {
            unique = format!("{wanted}_{number}");
            number += 1;
        }
        self.names.insert(unique.clone(), owner.to_owned());
        unique
    }

    /// Adds a statement; it fails where nothing may go before the value that is worked out.
    pub(super) fn push(&mut self, at: &Expr, out: Out) -> Done<()> {
        if self.unsettled {
            return stop(at, SOMETIMES);
        }
        self.out.push(out);
        Ok(())
    }

    /// Gives a name to a value.
    pub(super) fn let_be(&mut self, at: &Expr, wanted: &str, code: &Code) -> Done<Code> {
        let name = self.made(wanted);
        let number = self.number(code.ty.clone(), code.given());
        self.push(
            at,
            Out::Let {
                name: name.clone(),
                variable: number,
                code: code.own(),
            },
        )?;
        let mut named = Code::held(name, code.ty.clone()).with(code.seen());
        named.course.clone_from(&code.course);
        Ok(named)
    }

    /// A value with the type that is needed.
    pub(super) fn fitted(&self, at: &Expr, value: &Code, wanted: &Ty) -> Done<Code> {
        self.program.shaped(value, wanted).or_else(|why| stop(at, why))
    }

    /// A block inside this one, with what is known after it.
    fn nested<T>(&mut self, run: impl FnOnce(&mut Self) -> Done<T>) -> Done<(Vec<Out>, Known, T)> {
        let before = std::mem::take(&mut self.out);
        let known = self.known.clone();
        self.depth += 1;
        let depth = self.depth;
        let unsettled = std::mem::take(&mut self.unsettled);
        let done = run(self);
        self.unsettled = unsettled;
        self.depth = depth;
        let inside = std::mem::replace(&mut self.out, before);
        let after = std::mem::replace(&mut self.known, known);
        done.map(|value| (inside, after, value))
    }

    /// Translates the statements of the function: how many were written before each one, and where it stops, and why,
    /// when it does.
    pub(super) fn whole(&mut self, block: &Block) -> (Vec<usize>, Option<(usize, Stop)>) {
        let mut marks = Vec::with_capacity(block.len());
        for (position, statement) in block.iter().enumerate() {
            let written = self.out.len();
            marks.push(written);
            if let Err(stop) = self.statement(statement, block.get(position + 1..).unwrap_or_default()) {
                self.out.truncate(written);
                return (marks, Some((position, stop)));
            }
            if ends(&self.out) {
                break;
            }
        }
        (marks, None)
    }

    /// Translates a block.
    fn block(&mut self, block: &[Stmt]) -> Done<()> {
        for (position, statement) in block.iter().enumerate() {
            self.statement(statement, block.get(position + 1..).unwrap_or_default())?;
            if ends(&self.out) {
                break;
            }
        }
        Ok(())
    }

    /// Translates a statement.
    fn statement(&mut self, statement: &Stmt, rest: &[Stmt]) -> Done<()> {
        let refuse = |why: &str| {
            Err(Stop {
                line: statement.span.line,
                why: why.to_owned(),
            })
        };
        match &statement.kind {
            StmtKind::Global(names) => {
                for php in names {
                    self.known.forget(php);
                }
                Ok(())
            }
            StmtKind::Nothing => Ok(()),
            StmtKind::Block(inside) => self.block(inside),
            StmtKind::Expr(e) => self.alone(e),
            StmtKind::Return(value) => self.leave(statement.span.line, value.as_ref()),
            StmtKind::If(choice) => self.choose(choice, rest),
            StmtKind::Switch(subject, _) if path(subject).is_none() => {
                refuse("it chooses among cases by something that is worked out")
            }
            StmtKind::Switch(subject, cases) => {
                let choice = switched(subject, cases).ok_or_else(|| Stop {
                    line: statement.span.line,
                    why: "a case of a `switch` goes on with the next one".to_owned(),
                })?;
                self.choose(&choice, rest)
            }
            StmtKind::Foreach(subject, key, value, inside) => self.each(subject, key.as_ref(), value, inside),
            StmtKind::Break | StmtKind::Continue if !self.leaves.is_empty() => {
                let known = self.known.clone();
                let goes_on = statement.kind == StmtKind::Continue;
                if let Some(leaves) = self.leaves.last_mut() {
                    if goes_on {
                        leaves.again.push(known);
                    } else {
                        leaves.left.push(known);
                    }
                }
                self.out.push(if goes_on { Out::Continue } else { Out::Break });
                Ok(())
            }
            StmtKind::Unset(what) => self.unset(what),
            StmtKind::Break | StmtKind::Continue => refuse("a loop or a case is left in a way of its own"),
            StmtKind::Echo(_) | StmtKind::Page(_) => refuse("it writes in the page"),
            StmtKind::While(..) | StmtKind::For(..) => refuse("a loop repeats while a condition holds"),
            StmtKind::Try(..) => refuse("it goes on after something fails"),
            StmtKind::Static(_) => refuse("it remembers something from one call to the next"),
            StmtKind::Const(_) | StmtKind::Unknown(_) => refuse("the converter does not read this statement"),
        }
    }

    /// Forgets fields and variables.
    fn unset(&mut self, what: &[Expr]) -> Done<()> {
        for e in what {
            match &e.kind {
                ExprKind::Var(php) => self.known.forget(php),
                ExprKind::Property(object, field) => {
                    let ExprKind::Var(php) = &object.kind else {
                        return stop(e, "it takes something out of what holds it");
                    };
                    if self.shared.contains(php) {
                        return stop(e, SHARED);
                    }
                    self.known.there.remove(&format!("{php}->{field}"));
                    match self.known.variables.get_mut(php).map(|v| &mut v.held) {
                        Some(Held::Fields(fields)) => fields.list.retain(|(name, _)| name != field),
                        _ => return stop(e, "it takes a field out of a record"),
                    }
                }
                _ => return stop(e, "it takes something out of what holds it"),
            }
        }
        Ok(())
    }

    /// Translates an expression whose value nobody uses.
    fn alone(&mut self, e: &Expr) -> Done<()> {
        match &e.kind {
            ExprKind::Assign(target, operator, value) => self.assign(target, operator.as_deref(), value),
            ExprKind::Throw(error) => {
                let error = self.error(error)?;
                self.push(e, Out::Fail(error))
            }
            ExprKind::Step(target, operator) => {
                let one = Expr {
                    kind: ExprKind::Int(1),
                    span: e.span,
                };
                let operator = if operator.starts_with('+') { "+" } else { "-" };
                self.assign(target, Some(operator), &one)
            }
            ExprKind::Binary(operator, first, then) if operator == "||" => {
                let is_guard = matches!(&first.kind, ExprKind::Call(name, _) if name == "defined")
                    && matches!(&then.kind, ExprKind::Call(name, _) if name == "die" || name == "exit");
                if is_guard {
                    return Ok(());
                }
                stop(e, "a value is worked out and nobody uses it")
            }
            _ => {
                if self.done(e)? {
                    return Ok(());
                }
                let value = self.value(e)?;
                if may_fail(&value.text) || awaits(&value.text) {
                    self.push(e, Out::Do(value.text))?;
                }
                Ok(())
            }
        }
    }

    /// Leaves the function.
    fn leave(&mut self, line: usize, value: Option<&Expr>) -> Done<()> {
        let Some(e) = value else {
            let value = match &self.wanted {
                None | Some(Ty::Nothing) => None,
                Some(wanted) => {
                    Some(fit(&Code::fixed(Fixed::Null), wanted).map_err(|why| Stop { line, why })?)
                }
            };
            self.out.push(Out::Return(value));
            return Ok(());
        };
        if self.wanted == Some(Ty::Nothing) {
            if e.kind != ExprKind::Null {
                self.alone(e)?;
            }
            self.out.push(Out::Return(None));
            return Ok(());
        }
        let wanted = self.wanted.clone();
        let held = self.hold(e, wanted.as_ref())?;
        let mut value = self.settle(e, &held, wanted.as_ref())?;
        if let Some(wanted) = &wanted {
            value = self.fitted(e, &value, wanted)?;
        }
        value.text = if value.ty == Ty::Null {
            value.text
        } else {
            value.own()
        };
        value.how = How::Free;
        self.push(e, Out::Return(Some(value)))
    }

    /// The error of something that is raised.
    fn error(&mut self, e: &Expr) -> Done<String> {
        let ExprKind::New(class, arguments) = &e.kind else {
            return stop(e, "it raises again an error that it caught");
        };
        let component = self.program.component().to_owned();
        let short = class.rsplit('\\').next().unwrap_or(class);
        let fixed = |at: usize| {
            arguments
                .get(at)
                .and_then(|a| self.program.fixed(self.class, &a.value))
                .and_then(|v| match v {
                    Fixed::Text(text) => Some(text),
                    _ => None,
                })
        };
        let key = fixed(0).filter(|k| {
            k.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '-'))
        });
        let of = fixed(1).unwrap_or_default();
        let named = key.filter(|_| short == "moodle_exception" || !of.is_empty());
        let code = match &named {
            Some(key) if self.program.is_own(&of) => self
                .program
                .text_key(key)
                .unwrap_or_else(|| format!("{component}.{}", name::snake(key))),
            Some(key) => format!("{component}.{}", name::snake(key)),
            None => {
                let said = arguments
                    .first()
                    .and_then(|a| opening(&a.value))
                    .and_then(sentence);
                let said = said.unwrap_or_else(|| name::snake(short.trim_end_matches("_exception")));
                format!("{component}.{said}")
            }
        };
        let (kind, rest) = match short {
            "invalid_parameter_exception" => ("validation", ", Vec::new()"),
            "coding_exception" | "invalid_state_exception" | "file_exception" => ("internal", ""),
            "required_capability_exception" | "require_login_exception" => ("permission_denied", ""),
            _ => ("conflict", ""),
        };
        self.errors
            .insert(format!("`{kind}` (`{code}`) when the plugin refuses it"));
        Ok(format!("Error::{kind}({code:?}{rest})"))
    }

    /// Gives a value to something.
    pub(super) fn assign(&mut self, target: &Expr, operator: Option<&str>, value: &Expr) -> Done<()> {
        if self.unsettled {
            return stop(target, SOMETIMES);
        }
        if operator == Some(SHARES) {
            return stop(target, "it makes a variable another name of something");
        }
        let whole;
        let value = if let Some(operator) = operator {
            whole = Expr {
                kind: if operator == "??" {
                    ExprKind::Binary("??".to_owned(), Box::new(target.clone()), Box::new(value.clone()))
                } else {
                    ExprKind::Binary(
                        operator.to_owned(),
                        Box::new(target.clone()),
                        Box::new(value.clone()),
                    )
                },
                span: value.span,
            };
            &whole
        } else {
            value
        };
        match &target.kind {
            ExprKind::Var(php) => {
                let hint = self.hints.get(php).cloned();
                let held = self.hold(value, hint.as_ref())?;
                self.bind(value, php, held)
            }
            ExprKind::Property(object, field) => match &object.kind {
                ExprKind::Var(php) if self.shared.contains(php) => stop(target, SHARED),
                ExprKind::Var(php) => self.assign_field(target, php, field, value),
                _ => stop(target, "it changes something inside another thing"),
            },
            ExprKind::Index(base, index) => {
                let ExprKind::Var(php) = &base.kind else {
                    return stop(target, "it changes something inside another thing");
                };
                match index {
                    None => self.add(target, php, value),
                    Some(index) => match self.program.fixed(self.class, index) {
                        Some(Fixed::Text(key)) => self.assign_field(target, php, &key, value),
                        _ => stop(target, "it keeps a value under a key that is worked out"),
                    },
                }
            }
            _ => stop(target, "it gives values to several things at once"),
        }
    }

    /// Gives a variable what it holds.
    pub(super) fn bind(&mut self, at: &Expr, php: &str, held: Held) -> Done<()> {
        if self.unsettled {
            return stop(at, SOMETIMES);
        }
        if PLATFORM.contains(&php) {
            return stop(at, "it changes a variable of the platform");
        }
        let before = self.known.variables.get(php).cloned();
        if before.as_ref().is_some_and(Variable::is_shade) {
            return stop(
                at,
                "a variable changes in the block that saw whether it was there",
            );
        }
        let Held::Value(code) = held else {
            let outer = before.is_some_and(|v| matches!(v.held, Held::Value(_)) && v.depth != self.depth);
            if outer {
                return stop(at, "a variable holds things of different types");
            }
            let held = self.worked_out(at, php, held)?;
            self.keep(php, held, None);
            return Ok(());
        };
        if let Some(Variable {
            held: Held::Value(old),
            number,
            depth,
            ..
        }) = before
            && depth != self.depth
        {
            return self.renew(at, php, &code, &old, number);
        }
        let made = code.how == How::Held
            && self
                .names
                .get(&code.text)
                .is_some_and(|owner| owner.starts_with('=') && owner[1..].parse::<usize>().is_ok());
        if (code.fixed.is_some() || made) && !self.inner.contains(php) && code.ty != Ty::Null {
            self.keep(php, Held::Value(code), None);
            return Ok(());
        }
        let ty = match self.hints.get(php) {
            Some(hint) if code.ty == Ty::Null && !matches!(hint, Ty::Opt(_)) => {
                Ty::Opt(Box::new(hint.clone()))
            }
            Some(hint) if code.ty.is_open() || matches!(hint, Ty::Opt(_)) && self.inner.contains(php) => {
                hint.clone()
            }
            _ => code.ty.clone(),
        };
        let value = self.fitted(at, &code, &ty)?;
        let name = self.named(php, &ty);
        self.known.disturb(&name);
        let number = self.number(ty.clone(), value.given());
        let annotated = match (&value.fixed, &ty) {
            (Some(Fixed::Int(_)), Ty::Int) => format!("{}_i64", value.text),
            _ => value.own(),
        };
        self.push(
            at,
            Out::Let {
                name: name.clone(),
                variable: number,
                code: annotated,
            },
        )?;
        let mut held = Code::held(name, ty);
        held.course = code.course;
        self.keep(php, Held::Value(held), Some(number));
        Ok(())
    }

    /// Gives another value to a variable of a block around this one.
    fn renew(&mut self, at: &Expr, php: &str, code: &Code, old: &Code, number: Option<usize>) -> Done<()> {
        let Some(number) = number else {
            return stop(at, "a parameter changes on a condition");
        };
        let ty = self.types[number].ty.clone();
        let both = match ty.both(&code.ty) {
            Some(both) if ty.is_open() => both,
            _ => ty,
        };
        let value = self.fitted(at, code, &both)?;
        let had = Slot {
            ty: both.clone(),
            changes: true,
            seen: self.types[number].seen,
        };
        let was_nothing = std::mem::replace(&mut self.types[number], had).ty == Ty::Null;
        let given = value.given();
        let slot = &mut self.types[number].seen;
        *slot = Seen {
            lone: given.lone && (slot.lone || was_nothing),
            ..given.or(*slot)
        };
        self.known.disturb(&old.text);
        self.known.forget_found(php);
        if let Some(variable) = self.known.variables.get_mut(php) {
            variable.held = Held::Value(Code::held(old.text.clone(), both));
        }
        let worth = value.own();
        if worth == old.text {
            return Ok(());
        }
        self.push(at, Out::Do(format!("{} = {worth}", old.text)))
    }

    /// A record whose fields are worked out where it is made, and not each time somebody reads them.
    fn worked_out(&mut self, at: &Expr, called: &str, held: Held) -> Done<Held> {
        Ok(match held {
            Held::Fields(fields) => Held::Fields(self.fields_worked_out(at, called, fields)?),
            Held::Message(fields) => Held::Message(self.fields_worked_out(at, called, fields)?),
            Held::Event(event, fields) => Held::Event(event, self.fields_worked_out(at, called, fields)?),
            other => other,
        })
    }

    /// The same, for its fields.
    fn fields_worked_out(&mut self, at: &Expr, called: &str, fields: Fields) -> Done<Fields> {
        let mut done = Fields::default();
        for (name, held) in fields.list {
            let held = self.part_worked_out(at, &format!("{called}_{name}"), held)?;
            done.list.push((name, held));
        }
        Ok(done)
    }

    /// A field worked out now, with a name of its own when what it is may change or fail.
    fn part_worked_out(&mut self, at: &Expr, called: &str, held: Held) -> Done<Held> {
        match held {
            Held::Value(code) if may_fail(&code.text) || awaits(&code.text) || uses(&code.text, "self") => {
                let named = self.let_be(at, &name::column(&name::snake(called)), &code)?;
                Ok(Held::Value(named))
            }
            other => self.worked_out(at, called, other),
        }
    }

    /// Gives a value to a field of a record.
    fn assign_field(&mut self, target: &Expr, php: &str, field: &str, value: &Expr) -> Done<()> {
        if self.unsettled {
            return stop(target, SOMETIMES);
        }
        let holds = self.known.variables.get(php).cloned();
        if holds.as_ref().is_some_and(Variable::is_shade) {
            return stop(
                target,
                "a variable changes in the block that saw whether it was there",
            );
        }
        let holds = holds.map(|v| v.held);
        let is_new = matches!(&holds, Some(Held::Value(list)) if super::filter::is_empty(list) || self.is_new_list(php));
        if is_new {
            self.keep(php, Held::Fields(Fields::default()), None);
            return self.assign_field(target, php, field, value);
        }
        match holds {
            Some(Held::Fields(_) | Held::Message(_) | Held::Event(..)) => {
                let held = self.hold(value, None)?;
                let held = self.part_worked_out(value, &format!("{php}_{field}"), held)?;
                self.known.there.remove(&format!("{php}->{field}"));
                if let Some(Held::Fields(fields) | Held::Message(fields)) =
                    self.known.variables.get_mut(php).map(|v| &mut v.held)
                {
                    fields.set(field, held);
                    return Ok(());
                }
                stop(target, "it changes an event that is made")
            }
            Some(Held::Value(row)) => self.assign_column(target, php, &row, field, value),
            _ => stop(
                target,
                format!("what `{}` holds is not known here", name::snake(php)),
            ),
        }
    }

    /// Gives a value to a column of a row that was read.
    fn assign_column(&mut self, target: &Expr, php: &str, row: &Code, field: &str, value: &Expr) -> Done<()> {
        let Ty::Row(table) = &row.ty else {
            return stop(target, "it changes a field of something that is not a row");
        };
        let Some((column, ty)) = self.program.column(table, field) else {
            return stop(
                target,
                format!("a row of `{table}` is given `{field}`, which is not one of its columns"),
            );
        };
        let number = self.known.variables.get(php).and_then(|v| v.number);
        let Some(number) = number.filter(|n| row.how != How::Lent && self.types[*n].seen.lone) else {
            return stop(target, "it changes a row that somebody else holds");
        };
        let value_of = self.value_as(value, Some(&ty))?;
        let fitted = self.kept_in(value, &value_of, table, field)?;
        self.types[number].changes = true;
        self.known.disturb(&row.text);
        self.known.there.remove(&format!("{php}->{field}"));
        self.known
            .changed
            .entry(php.to_owned())
            .or_default()
            .insert(column.clone());
        self.push(
            target,
            Out::Do(format!("{}.{column} = {}", row.text, fitted.own())),
        )
    }

    /// A value for a column: with its type, and, when it is not there, with what the column had then.
    pub(super) fn kept_in(&self, at: &Expr, value: &Code, table: &str, field: &str) -> Done<Code> {
        let Some((column, ty)) = self.program.column(table, field) else {
            return stop(at, format!("`{field}` is not a column of `{table}` any more"));
        };
        let code = self
            .program
            .shaped(value, &ty)
            .or_else(|why| stop(at, format!("`{column}` of `{table}`: {why}")))?;
        if code.seen().shown {
            return stop(at, super::calls::FOR_A_PAGE);
        }
        let had = self.program.emptied(table, field);
        let given = code.seen().absent;
        if !matches!(ty, Ty::Opt(_)) || had.takes(given) || (had, given) == (Absent::Zero, Absent::False) {
            Ok(code)
        } else {
            stop(
                at,
                format!("`{column}` of `{table}` is left empty with something else than what it had"),
            )
        }
    }

    /// Whether a variable is a list nobody put anything in, named in this block.
    fn is_new_list(&self, php: &str) -> bool {
        self.known.variables.get(php).is_some_and(|v| {
            let ty = v.number.and_then(|n| self.types.get(n)).map(|slot| &slot.ty);
            v.depth == self.depth && matches!(ty, Some(Ty::List(of)) if **of == Ty::Unknown)
        })
    }

    /// Adds an element to a list.
    fn add(&mut self, target: &Expr, php: &str, value: &Expr) -> Done<()> {
        if self.unsettled {
            return stop(target, SOMETIMES);
        }
        if self.known.variables.get(php).is_some_and(Variable::is_shade) {
            return stop(
                target,
                "a variable changes in the block that saw whether it was there",
            );
        }
        let Some(Variable {
            held: Held::Value(list),
            number: Some(number),
            ..
        }) = self.known.variables.get(php).cloned()
        else {
            let empty = matches!(self.known.variables.get(php).map(|v| &v.held), Some(Held::Fields(f)) if f.list.is_empty());
            if empty {
                return stop(target, "a list is filled on a condition");
            }
            return stop(
                target,
                format!("what `{}` holds is not known here", name::snake(php)),
            );
        };
        let ty = self.types[number].ty.clone();
        let Ty::List(of) = ty else {
            return stop(target, "it adds an element to something that is not a list");
        };
        let wanted = (*of != Ty::Unknown).then(|| (*of).clone());
        let held = self.hold(value, wanted.as_ref())?;
        let code = self.settle(value, &held, wanted.as_ref())?;
        let of = match of.both(&code.ty) {
            Some(both) if of.is_open() => both,
            _ => *of,
        };
        let code = self.fitted(value, &code, &of)?;
        self.types[number] = Slot {
            ty: Ty::List(Box::new(of)),
            changes: true,
            seen: Seen {
                keyed: false,
                lone: false,
                ..self.types[number].seen
            },
        };
        self.known.disturb(&list.text);
        self.push(target, Out::Do(format!("{}.push({})", list.text, code.own())))
    }

    /// Runs a block for each element of a list. What is known at the beginning of the block is what holds in every turn:
    /// the block is read again with less until that is so.
    fn each(&mut self, subject: &Expr, key: Option<&Expr>, value: &Expr, inside: &Block) -> Done<()> {
        let ExprKind::Var(php) = &value.kind else {
            return stop(
                value,
                "it takes each element apart, or changes the list through it",
            );
        };
        let keyed = match key.map(|k| &k.kind) {
            None => None,
            Some(ExprKind::Var(key)) if key != php => Some(key.clone()),
            Some(_) => return stop(subject, "it goes through a list by keys that are not a variable"),
        };
        if PLATFORM.contains(&php.as_str()) || keyed.as_ref().is_some_and(|k| PLATFORM.contains(&k.as_str()))
        {
            return stop(value, "it changes a variable of the platform");
        }
        let held = self.hold(subject, None)?;
        let list = self.settle(subject, &held, None)?;
        let Ty::List(of) = list.ty.clone() else {
            return stop(
                subject,
                format!(
                    "it goes through {}, whose elements are not known",
                    list.ty.words()
                ),
            );
        };
        if of.is_open() {
            return stop(subject, "it goes through a list whose elements are not known");
        }
        let once = matches!(&subject.kind, ExprKind::Var(list) if self.counts.get(list) == Some(&2));
        let goes = Loop {
            php,
            key: keyed.as_deref(),
            lone: list.seen().lone && (list.how == How::Free || once && self.leaves.is_empty()),
            changes: changes_field(inside, php),
            list,
            of: *of,
        };
        let start = self.saved();
        let mut start_of_turn = self.known.clone();
        let mut slots = self.types.clone();
        for _ in 0..TURNS {
            self.known = start_of_turn.clone();
            let (out, again, left) = self.turn(&goes, inside)?;
            let mut next = start_of_turn.clone();
            next.agree(&again);
            let after = self.types[..slots.len()].to_vec();
            if next == start_of_turn && after == slots {
                self.known = next;
                self.known.agree(&left);
                for name in std::iter::once(php).chain(&keyed) {
                    self.known.forget(name);
                }
                return self.push(subject, out);
            }
            self.back_to(start.clone());
            self.types.clone_from(&after);
            (start_of_turn, slots) = (next, after);
        }
        stop(
            subject,
            "what it knows changes from one turn of a loop to the next",
        )
    }

    /// Reads the block of a loop once: the loop, what is known where a turn ends and what is known where it is left.
    fn turn(&mut self, goes: &Loop<'_>, inside: &Block) -> Done<(Out, Vec<Known>, Vec<Known>)> {
        let (list, of) = (&goes.list, &goes.of);
        let name = self.named(goes.php, of);
        self.known.disturb(&name);
        let (pattern, over, mut element) = match (list.how, of.is_copy()) {
            (How::Free, _) => (
                name.clone(),
                list.text.clone(),
                Code::held(name.clone(), of.clone()),
            ),
            (_, true) => (
                name.clone(),
                format!("{}.iter().copied()", list.piece()),
                Code::held(name.clone(), of.clone()),
            ),
            (_, false) if goes.changes => (name.clone(), list.own(), Code::held(name.clone(), of.clone())),
            (_, false) => (name.clone(), list.lend(), Code::lent(name.clone(), of.clone())),
        };
        element = element.with(Seen {
            lone: goes.lone,
            ..Seen::default()
        });
        let number = self.number(of.clone(), element.seen());
        self.leaves.push(Leaves::default());
        let done = self.nested(|body| {
            body.keep(goes.php, Held::Value(element), Some(number));
            if let Some(key) = goes.key {
                body.known.forget(key);
                if matches!(of, Ty::Row(_)) && list.seen().keyed {
                    let id = Held::Value(Code::held(format!("{name}.id"), Ty::Uuid));
                    body.keep(key, id, None);
                }
            }
            body.block(inside)
        });
        let Leaves { mut again, left } = self.leaves.pop().unwrap_or_default();
        let (mut block, after, ()) = done?;
        if !ends(&block) {
            again.push(after);
        }
        if block.last() == Some(&Out::Continue) {
            block.pop();
        }
        let out = Out::For {
            pattern,
            variable: number,
            over,
            body: block,
        };
        Ok((out, again, left))
    }

    /// Runs one of several blocks.
    fn choose(&mut self, choice: &If, rest: &[Stmt]) -> Done<()> {
        if let ([(condition, block)], None) = (choice.branches.as_slice(), &choice.otherwise)
            && self.guard(condition, block)?
        {
            return Ok(());
        }
        if let ([(condition, block)], Some(otherwise)) = (choice.branches.as_slice(), &choice.otherwise)
            && self.looks_for_nothing(condition)
        {
            let turned = Expr {
                kind: ExprKind::Unary("!".to_owned(), Box::new(condition.clone())),
                span: condition.span,
            };
            let choice = If {
                branches: vec![(turned, otherwise.clone())],
                otherwise: Some(block.clone()),
            };
            return self.choose(&choice, rest);
        }
        let mut branches: Vec<(String, Vec<Out>, Known)> = Vec::new();
        let mut refused: Vec<Asked> = Vec::new();
        for (position, (condition, block)) in choice.branches.iter().enumerate() {
            let unsettled = position > 0 || self.unsettled;
            let before = std::mem::replace(&mut self.unsettled, unsettled);
            let test = self.test(condition);
            self.unsettled = before;
            let test = test?;
            if let Some(always) = test.always() {
                if position > 0 || !branches.is_empty() {
                    return stop(condition, "a condition always has the same answer");
                }
                if always {
                    return self.block(block);
                }
                continue;
            }
            let (inside, after, ()) = self.nested(|body| {
                for asked in &refused {
                    body.absent(asked);
                }
                body.holds(&test);
                body.block(block)
            })?;
            branches.push((test.code(), inside, after));
            refused.extend(test.alone());
        }
        let (otherwise, after_none, ()) = self.nested(|body| {
            for asked in &refused {
                body.absent(asked);
            }
            body.block(choice.otherwise.as_deref().unwrap_or_default())
        })?;
        if branches.is_empty() {
            self.goes_on(otherwise, after_none);
            return Ok(());
        }
        self.join(choice, branches, (otherwise, after_none), rest)
    }

    /// Goes on with the statements of a block that always runs from here on.
    fn goes_on(&mut self, block: Vec<Out>, known: Known) {
        self.out.extend(block);
        self.known = known;
        for variable in self.known.variables.values_mut() {
            variable.depth = variable.depth.min(self.depth);
            variable.home = variable.home.min(self.depth);
        }
    }

    /// Writes a choice with what is known after it: a variable every block names holds then what the one that ran gave it.
    fn join(
        &mut self,
        choice: &If,
        branches: Vec<(String, Vec<Out>, Known)>,
        otherwise: (Vec<Out>, Known),
        rest: &[Stmt],
    ) -> Done<()> {
        let left: Vec<&Known> = branches
            .iter()
            .map(|(_, block, known)| (block, known))
            .chain(std::iter::once((&otherwise.0, &otherwise.1)))
            .filter(|(block, _)| !ends(block))
            .map(|(_, known)| known)
            .collect();
        let named: Vec<String> = left.first().map_or_default(|first| {
            first
                .variables
                .keys()
                .filter(|php| !self.known.variables.contains_key(*php))
                .filter(|php| left.iter().all(|k| k.variables.contains_key(*php)))
                .filter(|php| read_in(rest, php))
                .cloned()
                .collect()
        });
        let states: Vec<Known> = left.into_iter().cloned().collect();
        if let [php] = named.as_slice()
            && choice.otherwise.is_some()
        {
            return self.join_value(choice, branches, otherwise, php, &states);
        }
        let all_leave = branches.iter().all(|(_, block, _)| ends(block));
        self.known.agree(&states);
        let written: Vec<(String, Vec<Out>)> = branches.into_iter().map(|(c, b, _)| (c, b)).collect();
        let at = &choice.branches[0].0;
        if all_leave {
            self.push(
                at,
                Out::If {
                    branches: written,
                    otherwise: None,
                },
            )?;
            self.goes_on(otherwise.0, otherwise.1);
            return Ok(());
        }
        self.push(
            at,
            Out::If {
                branches: written,
                otherwise: (!otherwise.0.is_empty()).then_some(otherwise.0),
            },
        )
    }

    /// Writes a choice that gives a value to one variable.
    fn join_value(
        &mut self,
        choice: &If,
        branches: Vec<(String, Vec<Out>, Known)>,
        otherwise: (Vec<Out>, Known),
        php: &str,
        left: &[Known],
    ) -> Done<()> {
        let at = &choice.branches[0].0;
        let held = |known: &Known| known.variables.get(php).map(|v| v.held.clone());
        let mut ty: Option<Ty> = None;
        let mut seen: Option<Seen> = None;
        for known in left {
            let Some(Held::Value(code)) = held(known) else {
                return stop(
                    at,
                    format!("`{}` is put together in different ways", name::snake(php)),
                );
            };
            let slot = known
                .variables
                .get(php)
                .and_then(|v| v.number)
                .and_then(|n| self.types.get(n));
            let had = slot.map_or_else(|| code.seen(), |slot| slot.seen);
            seen = Some(seen.map_or(had, |seen| seen.or(had)));
            let next = slot.map_or_else(|| code.ty.clone(), |slot| slot.ty.clone());
            ty = match ty {
                None => Some(next),
                Some(before) => before.both(&next),
            };
            if ty.is_none() {
                return stop(
                    at,
                    format!("`{}` holds things of different types", name::snake(php)),
                );
            }
        }
        let ty = ty.unwrap_or(Ty::Unknown);
        let value = |block: &mut Vec<Out>, known: &Known| -> Done<Option<String>> {
            if ends(block) {
                return Ok(None);
            }
            let Some(Held::Value(code)) = held(known) else {
                return Ok(None);
            };
            if let Some(Out::Let { name, code: last, .. }) = block.last()
                && *name == code.text
                && code.ty == ty
            {
                let last = last.clone();
                block.pop();
                return Ok(Some(last));
            }
            let code = self.fitted(at, &code, &ty)?;
            Ok(Some(if code.how == How::Held {
                code.text
            } else {
                code.own()
            }))
        };
        let mut written = Vec::new();
        for (condition, mut block, known) in branches {
            let last = value(&mut block, &known)?;
            written.push((condition, block, last));
        }
        let (mut block, known) = otherwise;
        let last = value(&mut block, &known)?;
        self.known.agree(left);
        let name = self.named(php, &ty);
        self.known.disturb(&name);
        let number = self.number(ty.clone(), seen.unwrap_or_default());
        self.push(
            at,
            Out::LetIf {
                name: name.clone(),
                variable: number,
                branches: written,
                otherwise: (block, last),
            },
        )?;
        self.keep(php, Held::Value(Code::held(name, ty)), Some(number));
        Ok(())
    }

    /// Whether a condition only holds when something is not there.
    fn looks_for_nothing(&mut self, condition: &Expr) -> bool {
        let saved = self.saved();
        let is_absent = matches!(self.test(condition), Ok(Test::Absent(_)));
        self.back_to(saved);
        is_absent
    }

    /// What was done until now, to see whether an expression does something before it gives its value.
    pub(super) const fn so_far(&self) -> (usize, usize) {
        (self.out.len(), self.assigned)
    }

    /// Whether the second value of an operation did something that may change the first one. A variable is read when the
    /// operation is done, and not where it is written.
    pub(super) fn is_meanwhile(&self, before: (usize, usize), first: &Expr, value: &Code) -> bool {
        let is_written = matches!(
            first.kind,
            ExprKind::Null | ExprKind::Bool(_) | ExprKind::Int(_) | ExprKind::Text(_)
        );
        self.so_far() != before && !is_written && (value.fixed.is_none() || self.assigned != before.1)
    }

    /// Where the translation is, to come back to it.
    fn saved(&self) -> Saved {
        Saved {
            out: self.out.len(),
            known: self.known.clone(),
            names: self.names.clone(),
            types: self.types.clone(),
            leaves: self.leaves.clone(),
            errors: self.errors.clone(),
            writes: self.writes,
        }
    }

    /// Comes back to where the translation was.
    fn back_to(&mut self, saved: Saved) {
        self.out.truncate(saved.out);
        self.known = saved.known;
        self.names = saved.names;
        self.types = saved.types;
        self.leaves = saved.leaves;
        self.errors = saved.errors;
        self.writes = saved.writes;
    }

    /// Writes a choice that only sees that something is there: it leaves without it, or gives it a value.
    fn guard(&mut self, condition: &Expr, block: &Block) -> Done<bool> {
        let saved = self.saved();
        let Test::Absent(asked) = self.test(condition)? else {
            self.back_to(saved);
            return Ok(false);
        };
        let (inside, after, ()) = self.nested(|body| {
            body.absent(&asked);
            body.block(block)
        })?;
        if ends(&inside) {
            let home = self
                .known
                .variables
                .get(&asked.path)
                .map(|v| if v.depth == self.depth { v.home } else { v.depth });
            let asked = if home == Some(self.depth) {
                asked.given()
            } else {
                asked
            };
            let number = self.number(asked.ty.clone(), asked.found().seen());
            self.push(
                condition,
                Out::Guard {
                    name: asked.name.clone(),
                    variable: number,
                    code: asked.source.clone(),
                    otherwise: inside,
                },
            )?;
            let found = asked.found();
            if let Some(home) = home {
                let number = (found.how == How::Held).then_some(number);
                self.keep(&asked.path, Held::Value(found), number);
                if let Some(variable) = self.known.variables.get_mut(&asked.path) {
                    variable.home = home;
                }
            } else {
                self.known.there.insert(asked.path.clone(), found);
            }
            return Ok(true);
        }
        let own = self
            .known
            .variables
            .get(&asked.path)
            .filter(|v| v.depth == self.depth && !v.is_shade())
            .and_then(|v| v.number);
        let name = asked.name.clone();
        let mut inside = inside;
        let value = match (own, inside.pop()) {
            (Some(_), Some(Out::Do(text))) => text
                .strip_prefix(&format!("{name} = "))
                .and_then(within_some)
                .map(ToOwned::to_owned),
            _ => None,
        };
        let (Some(value), Some(own)) = (value, own) else {
            self.back_to(saved);
            return Ok(false);
        };
        let seen = self.types[own].seen;
        self.types[own].changes = saved.types[own].changes;
        self.known.agree(&[after]);
        self.known.disturb(&name);
        let given = Seen {
            absent: Absent::Never,
            lone: false,
            ..seen
        };
        let number = self.number(asked.ty.clone(), given);
        self.push(
            condition,
            Out::LetIf {
                name: name.clone(),
                variable: number,
                branches: vec![(
                    format!("let Some({name}) = {}", asked.source),
                    Vec::new(),
                    Some(name.clone()),
                )],
                otherwise: (inside, Some(value)),
            },
        )?;
        self.keep(&asked.path, Held::Value(Code::held(name, asked.ty)), Some(number));
        Ok(true)
    }

    /// Notes what a condition says when it holds.
    pub(super) fn holds(&mut self, test: &Test) {
        for asked in test.there() {
            self.known.there.insert(asked.path.clone(), asked.found());
        }
        if let Test::Absent(asked) = test {
            self.absent(asked);
        }
    }

    /// Notes that something is not there.
    pub(super) fn absent(&mut self, asked: &Asked) {
        let nothing = Code::fixed(Fixed::Null).missing(asked.seen.absent);
        self.known.there.insert(asked.path.clone(), nothing);
    }
}

/// What `Some` holds in some code, when the code is that and nothing else.
fn within_some(code: &str) -> Option<&str> {
    let inside = code.strip_prefix("Some(")?.strip_suffix(')')?;
    let mut depth = 0_i32;
    for c in super::out::outside(inside).chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    (depth == 0).then_some(inside)
}

/// The variables that get a value inside a block of a block.
fn inner(block: &[Stmt], deep: bool, found: &mut BTreeSet<String>) {
    let mut see = |e: &Expr| {
        if let ExprKind::Assign(target, ..) | ExprKind::Step(target, _) = &e.kind {
            let mut target = &**target;
            while let ExprKind::Index(base, _) = &target.kind {
                target = base;
            }
            if let ExprKind::Var(name) = &target.kind {
                found.insert(name.clone());
            }
        }
    };
    for statement in block {
        if deep {
            expressions(&vec![statement.clone()], &mut |e| see(e));
            continue;
        }
        let is_block = matches!(
            statement.kind,
            StmtKind::If(_) | StmtKind::Foreach(..) | StmtKind::Switch(..) | StmtKind::Try(..)
        );
        if is_block {
            expressions(&vec![statement.clone()], &mut |e| see(e));
        }
    }
}

/// Calls `visit` with every value a block answers.
fn returned(block: &[Stmt], visit: &mut dyn FnMut(&Expr)) {
    for statement in block {
        match &statement.kind {
            StmtKind::Return(Some(e)) => visit(e),
            StmtKind::If(choice) => {
                for (_, inside) in &choice.branches {
                    returned(inside, visit);
                }
                returned(choice.otherwise.as_deref().unwrap_or_default(), visit);
            }
            StmtKind::Foreach(_, _, _, inside) | StmtKind::Block(inside) => returned(inside, visit),
            StmtKind::Switch(_, cases) => {
                for (_, inside) in cases {
                    returned(inside, visit);
                }
            }
            _ => {}
        }
    }
}

/// Whether a block answers anything.
pub(super) fn gives(block: &[Stmt]) -> bool {
    let mut found = false;
    returned(block, &mut |_| found = true);
    found
}

/// Whether a variable is read in some statements.
fn read_in(block: &[Stmt], php: &str) -> bool {
    let mut found = false;
    expressions(&block.to_vec(), &mut |e| {
        found |= matches!(&e.kind, ExprKind::Var(name) if name == php);
    });
    found
}

/// Whether some statements change a field of what a variable holds.
fn changes_field(block: &Block, php: &str) -> bool {
    let mut found = false;
    expressions(block, &mut |e| {
        if let ExprKind::Assign(target, ..) = &e.kind
            && let ExprKind::Property(object, _) = &target.kind
        {
            found |= matches!(&object.kind, ExprKind::Var(name) if name == php);
        }
    });
    found
}

/// A choice among values as one among conditions; none when a case goes on with the next one.
fn switched(subject: &Expr, cases: &[(Option<Expr>, Block)]) -> Option<If> {
    let mut choice = If {
        branches: Vec::new(),
        otherwise: None,
    };
    let mut waiting: Vec<&Option<Expr>> = Vec::new();
    for (position, (value, block)) in cases.iter().enumerate() {
        waiting.push(value);
        if block.is_empty() && position + 1 < cases.len() {
            continue;
        }
        let mut block = block.clone();
        let leaves = |s: &Stmt| {
            matches!(s.kind, StmtKind::Return(_) | StmtKind::Break)
                || matches!(&s.kind, StmtKind::Expr(e) if matches!(e.kind, ExprKind::Throw(_)))
        };
        if position + 1 < cases.len() && !block.last().is_some_and(leaves) {
            return None;
        }
        if matches!(block.last().map(|s| &s.kind), Some(StmtKind::Break)) {
            block.pop();
        }
        let mut breaks = false;
        for statement in &block {
            breaks |= breaks_inside(statement);
        }
        if breaks {
            return None;
        }
        let mut condition: Option<Expr> = None;
        for value in waiting.drain(..) {
            let Some(value) = value else {
                condition = None;
                choice.otherwise = Some(block.clone());
                break;
            };
            let same = Expr {
                span: value.span,
                kind: ExprKind::Binary(
                    "==".to_owned(),
                    Box::new(subject.clone()),
                    Box::new(value.clone()),
                ),
            };
            condition = Some(match condition {
                None => same,
                Some(before) => Expr {
                    span: before.span,
                    kind: ExprKind::Binary("||".to_owned(), Box::new(before), Box::new(same)),
                },
            });
        }
        if let Some(condition) = condition {
            if choice.otherwise.is_some() {
                return None;
            }
            choice.branches.push((condition, block));
        }
    }
    (!choice.branches.is_empty()).then_some(choice)
}

/// Whether a statement leaves a loop or a case that is around it.
fn breaks_inside(statement: &Stmt) -> bool {
    match &statement.kind {
        StmtKind::Break | StmtKind::Continue => true,
        StmtKind::If(choice) => choice
            .branches
            .iter()
            .flat_map(|(_, b)| b)
            .chain(choice.otherwise.iter().flatten())
            .any(breaks_inside),
        StmtKind::Block(inside) => inside.iter().any(breaks_inside),
        _ => false,
    }
}

/// How a text starts, as far as it is fixed.
fn opening(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Text(text) => Some(text),
        ExprKind::Binary(operator, left, _) if operator == "." => opening(left),
        ExprKind::Template(parts) => parts.first().and_then(|part| match part {
            Part::Text(text) => Some(text.as_str()),
            Part::Value(_) => None,
        }),
        _ => None,
    }
}

/// The code of an error from its sentence: its first words; none when it is not one.
fn sentence(text: &str) -> Option<String> {
    let words: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .take(6)
        .map(str::to_ascii_lowercase)
        .collect();
    let starts = words.first()?.starts_with(|c: char| c.is_ascii_alphabetic());
    (starts && words.len() > 1).then(|| words.join("_"))
}
