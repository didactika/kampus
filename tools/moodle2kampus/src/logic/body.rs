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
use super::condition::{Asked, Test};
use super::out::{Out, awaits, ends, may_fail, uses};
use super::value::{Code, Fixed, How, Ty, fit};
use crate::model::name;
use crate::php::{Block, ClassDecl, Expr, ExprKind, If, Part, Stmt, StmtKind, expressions};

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

/// The fields of a record that is being put together, by the names they had.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Fields {
    /// Each field.
    pub(super) list: Vec<(String, Held)>,
    /// Whether it is not known which of them it has, or their values.
    pub(super) unsure: bool,
}

impl Fields {
    /// A field.
    pub(super) fn get(&self, name: &str) -> Option<&Held> {
        self.list.iter().find(|(n, _)| n == name).map(|(_, h)| h)
    }

    /// Gives a value to a field.
    pub(super) fn set(&mut self, name: &str, held: Held) {
        match self.list.iter_mut().find(|(n, _)| n == name) {
            Some((_, old)) => *old = held,
            None => self.list.push((name.to_owned(), held)),
        }
    }
}

/// Where a translation was.
struct Saved {
    /// How many statements it had.
    out: usize,
    /// What it knew.
    known: Known,
    /// The names in use.
    names: BTreeMap<String, String>,
    /// The types of the variables.
    types: Vec<(Ty, bool)>,
    /// The errors.
    errors: BTreeSet<String>,
    /// Whether it changed something.
    writes: bool,
}

/// What a variable holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Held {
    /// A value.
    Value(Code),
    /// A record that is being put together, which is only written when it is used.
    Fields(Fields),
    /// An event of the plugin before it is published, by its position, with what it is made with.
    Event(usize, Fields),
    /// A notification before it is sent.
    Message(Fields),
    /// A cache of the plugin, by its constant.
    Cache(String),
    /// Somebody or something of which only its identifier is used.
    Thing(Code),
    /// The event a listener receives, with the properties all the events it may be have, each with its field in the
    /// payload; empty for the object of the event.
    Heard(Vec<(String, String)>),
}

/// A variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Variable {
    /// What it holds.
    pub(super) held: Held,
    /// Its number, when a statement gave it its name.
    pub(super) number: Option<usize>,
    /// The block it was named in.
    depth: usize,
}

/// What is known at a point of the function.
#[derive(Debug, Clone, Default)]
pub(super) struct Known {
    /// Its variables.
    pub(super) variables: BTreeMap<String, Variable>,
    /// What was found to be there, by its path.
    pub(super) there: BTreeMap<String, Code>,
    /// The columns changed in each row that was read.
    pub(super) changed: BTreeMap<String, BTreeSet<String>>,
}

/// The names of what every function may have.
const TAKEN: &[&str] = &[
    "actor", "asked", "between", "carried", "count", "event", "json", "kept", "later", "messages", "person",
    "row", "self", "sql", "tx", "waiting",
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
    /// The type of each variable and whether it changes.
    pub(super) types: Vec<(Ty, bool)>,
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
    /// How many loops there are around.
    loops: usize,
    /// Whether what is worked out now may never be: nothing goes before it.
    pub(super) unsettled: bool,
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
            loops: 0,
            unsettled: false,
            actor,
            errors: BTreeSet::new(),
            writes: false,
        }
    }

    /// Reads what the statements say of the variables before they are translated.
    pub(super) fn prepare(&mut self, block: &Block) {
        inner(block, false, &mut self.inner);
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
            let number = self.number(ty.clone());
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
    pub(super) fn number(&mut self, ty: Ty) -> usize {
        self.types.push((ty, false));
        self.types.len() - 1
    }

    /// Notes what a variable holds.
    pub(super) fn keep(&mut self, php: &str, held: Held, number: Option<usize>) {
        self.known
            .there
            .retain(|path, _| path != php && !path.starts_with(&format!("{php}->")));
        self.known.changed.remove(php);
        self.known.variables.insert(
            php.to_owned(),
            Variable {
                held,
                number,
                depth: self.depth,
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
        self.disturb(&name);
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
            return stop(at, "something is done only when a part of a condition holds");
        }
        self.out.push(out);
        Ok(())
    }

    /// Gives a name to a value.
    pub(super) fn let_be(&mut self, at: &Expr, wanted: &str, code: &Code) -> Done<Code> {
        let name = self.made(wanted);
        let number = self.number(code.ty.clone());
        self.push(
            at,
            Out::Let {
                name: name.clone(),
                variable: number,
                code: code.own(),
            },
        )?;
        Ok(Code {
            how: How::Held,
            whole: true,
            contrary: None,
            fixed: None,
            text: name,
            ty: code.ty.clone(),
            course: code.course.clone(),
        })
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

    /// Notes what may have changed in a block that may have run.
    fn after(&mut self, left: &[Known]) {
        let mut unsure = Vec::new();
        for (php, variable) in &self.known.variables {
            for other in left {
                let Some(there) = other.variables.get(php) else {
                    continue;
                };
                if there.held != variable.held || there.number != variable.number {
                    unsure.push(php.clone());
                }
            }
        }
        for php in unsure {
            self.doubt(&php);
        }
        for other in left {
            for (php, columns) in &other.changed {
                if self.known.variables.contains_key(php) {
                    self.known
                        .changed
                        .entry(php.clone())
                        .or_default()
                        .extend(columns.iter().cloned());
                }
            }
            self.known
                .there
                .retain(|path, code| other.there.get(path) == Some(code));
        }
    }

    /// What a variable holds depends now on something that ran or not.
    fn doubt(&mut self, php: &str) {
        let Some(variable) = self.known.variables.get_mut(php) else {
            return;
        };
        match &mut variable.held {
            Held::Fields(fields) | Held::Event(_, fields) | Held::Message(fields) => fields.unsure = true,
            Held::Value(_) if variable.number.is_some() => {}
            _ => {
                self.known.variables.remove(php);
            }
        }
    }

    /// The records whose fields were written with a name that holds something else from now on are not sure any more.
    fn disturb(&mut self, name: &str) {
        fn inside(fields: &Fields, name: &str) -> bool {
            fields.list.iter().any(|(_, held)| match held {
                Held::Value(code) | Held::Thing(code) => uses(&code.text, name),
                Held::Fields(fields) => inside(fields, name),
                _ => false,
            })
        }
        for variable in self.known.variables.values_mut() {
            if let Held::Fields(fields) | Held::Event(_, fields) | Held::Message(fields) = &mut variable.held
                && inside(fields, name)
            {
                fields.unsure = true;
            }
        }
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
            StmtKind::Global(_) | StmtKind::Nothing => Ok(()),
            StmtKind::Block(inside) => self.block(inside),
            StmtKind::Expr(e) => self.alone(e),
            StmtKind::Return(value) => self.leave(statement.span.line, value.as_ref()),
            StmtKind::If(choice) => self.choose(choice, rest),
            StmtKind::Switch(subject, cases) => {
                let choice = switched(subject, cases).ok_or_else(|| Stop {
                    line: statement.span.line,
                    why: "a case of a `switch` goes on with the next one".to_owned(),
                })?;
                self.choose(&choice, rest)
            }
            StmtKind::Foreach(subject, key, value, inside) => self.each(subject, key.as_ref(), value, inside),
            StmtKind::Break if self.loops > 0 => {
                self.out.push(Out::Break);
                Ok(())
            }
            StmtKind::Continue if self.loops > 0 => {
                self.out.push(Out::Continue);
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
                ExprKind::Var(php) => {
                    self.known.variables.remove(php);
                }
                ExprKind::Property(object, field) => {
                    let ExprKind::Var(php) = &object.kind else {
                        return stop(e, "it takes something out of what holds it");
                    };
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
            ExprKind::Binary(operator, _, then) if operator == "||" => {
                let is_guard =
                    matches!(&then.kind, ExprKind::Call(name, _) if name == "die" || name == "exit");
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
        let Held::Value(code) = held else {
            let outer = self
                .known
                .variables
                .get(php)
                .is_some_and(|v| matches!(v.held, Held::Value(_)) && v.depth != self.depth);
            if outer {
                return stop(at, "a variable holds things of different types");
            }
            self.keep(php, held, None);
            return Ok(());
        };
        let before = self.known.variables.get(php).cloned();
        if let Some(Variable {
            held: Held::Value(old),
            number,
            depth,
        }) = before
            && depth != self.depth
        {
            let Some(number) = number else {
                return stop(at, "a parameter changes on a condition");
            };
            let ty = self
                .types
                .get(number)
                .map_or(old.ty.clone(), |(ty, _)| ty.clone());
            let both = match ty.both(&code.ty) {
                Some(both) if ty.is_open() => both,
                _ => ty,
            };
            let value = self.fitted(at, &code, &both)?;
            if let Some(entry) = self.types.get_mut(number) {
                *entry = (both, true);
            }
            self.disturb(&old.text);
            self.known
                .there
                .retain(|path, _| path != php && !path.starts_with(&format!("{php}->")));
            self.known.changed.remove(php);
            return self.push(at, Out::Do(format!("{} = {}", old.text, value.own())));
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
            Some(hint) if code.ty.is_open() || matches!(hint, Ty::Opt(_)) && self.inner.contains(php) => {
                hint.clone()
            }
            _ => code.ty.clone(),
        };
        let value = self.fitted(at, &code, &ty)?;
        let name = self.named(php, &ty);
        self.disturb(&name);
        let number = self.number(ty.clone());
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

    /// Gives a value to a field of a record.
    fn assign_field(&mut self, target: &Expr, php: &str, field: &str, value: &Expr) -> Done<()> {
        let holds = self.known.variables.get(php).map(|v| v.held.clone());
        let is_new = matches!(&holds, Some(Held::Value(list)) if super::filter::is_empty(list) || self.is_new_list(php));
        if is_new {
            self.keep(php, Held::Fields(Fields::default()), None);
            return self.assign_field(target, php, field, value);
        }
        match holds {
            Some(Held::Fields(_) | Held::Message(_) | Held::Event(..)) => {
                let mut held = self.hold(value, None)?;
                if let Held::Value(code) = &held
                    && (may_fail(&code.text) || awaits(&code.text))
                {
                    held = Held::Value(self.let_be(
                        value,
                        &format!("{}_{}", name::snake(php), name::column(field)),
                        code,
                    )?);
                }
                if let Some(Held::Fields(fields) | Held::Message(fields)) =
                    self.known.variables.get_mut(php).map(|v| &mut v.held)
                {
                    fields.set(field, held);
                    return Ok(());
                }
                stop(target, "it changes an event that is made")
            }
            Some(Held::Value(row)) => {
                let Ty::Row(table) = &row.ty else {
                    return stop(target, "it changes a field of something that is not a row");
                };
                let Some((column, ty)) = self.program.column(table, field) else {
                    return stop(
                        target,
                        format!("a row of `{table}` is given `{field}`, which is not one of its columns"),
                    );
                };
                if row.how == How::Lent {
                    return stop(target, "it changes a row that somebody else holds");
                }
                let number = self.known.variables.get(php).and_then(|v| v.number);
                let Some(number) = number else {
                    return stop(target, "it changes a row that somebody else holds");
                };
                let value_of = self.value_as(value, Some(&ty))?;
                let fitted = self.fitted(value, &value_of, &ty)?;
                if let Some(entry) = self.types.get_mut(number) {
                    entry.1 = true;
                }
                self.disturb(&row.text);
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
            _ => stop(
                target,
                format!("what `{}` holds is not known here", name::snake(php)),
            ),
        }
    }

    /// Whether a variable is a list nobody put anything in, named in this block.
    fn is_new_list(&self, php: &str) -> bool {
        self.known.variables.get(php).is_some_and(|v| {
            let ty = v.number.and_then(|n| self.types.get(n)).map(|(ty, _)| ty);
            v.depth == self.depth && matches!(ty, Some(Ty::List(of)) if **of == Ty::Unknown)
        })
    }

    /// Adds an element to a list.
    fn add(&mut self, target: &Expr, php: &str, value: &Expr) -> Done<()> {
        let Some(Variable {
            held: Held::Value(list),
            number: Some(number),
            ..
        }) = self.known.variables.get(php).cloned()
        else {
            let empty = matches!(self.known.variables.get(php).map(|v| &v.held), Some(Held::Fields(f)) if f.list.is_empty() && !f.unsure);
            if empty {
                return stop(target, "a list is filled on a condition");
            }
            return stop(
                target,
                format!("what `{}` holds is not known here", name::snake(php)),
            );
        };
        let ty = self.types.get(number).map_or(list.ty, |(ty, _)| ty.clone());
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
        if let Some(entry) = self.types.get_mut(number) {
            *entry = (Ty::List(Box::new(of)), true);
        }
        self.disturb(&list.text);
        self.push(target, Out::Do(format!("{}.push({})", list.text, code.own())))
    }

    /// Runs a block for each element of a list.
    fn each(&mut self, subject: &Expr, key: Option<&Expr>, value: &Expr, inside: &Block) -> Done<()> {
        let ExprKind::Var(php) = &value.kind else {
            return stop(value, "it takes each element apart");
        };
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
        let changes = changes_field(inside, php);
        let name = self.named(php, &of);
        let number = self.number((*of).clone());
        let (pattern, over, element) = match (list.how, of.is_copy()) {
            (How::Free, _) => (
                name.clone(),
                list.text.clone(),
                Code::held(name.clone(), (*of).clone()),
            ),
            (_, true) => (
                name.clone(),
                format!("{}.iter().copied()", list.piece()),
                Code::held(name.clone(), (*of).clone()),
            ),
            (_, false) if changes => (name.clone(), list.own(), Code::held(name.clone(), (*of).clone())),
            (_, false) => (name.clone(), list.lend(), Code::lent(name.clone(), (*of).clone())),
        };
        let keyed = match key.map(|k| &k.kind) {
            None => None,
            Some(ExprKind::Var(key)) => Some(key.clone()),
            Some(_) => return stop(subject, "it goes through a list by keys that are not a variable"),
        };
        self.loops += 1;
        let done = self.nested(|body| {
            body.keep(php, Held::Value(element), Some(number));
            if let Some(key) = &keyed {
                body.known.variables.remove(key);
                if matches!(*of, Ty::Row(_)) {
                    let id = Held::Value(Code::held(format!("{name}.id"), Ty::Uuid));
                    body.keep(key, id, None);
                }
            }
            body.block(inside)
        });
        self.loops -= 1;
        let (mut block, after, ()) = done?;
        self.after(&[after]);
        if block.last() == Some(&Out::Continue) {
            block.pop();
        }
        self.push(
            subject,
            Out::For {
                pattern,
                variable: number,
                over,
                body: block,
            },
        )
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
            self.out.extend(otherwise);
            self.known = after_none;
            return Ok(());
        }
        self.join(choice, branches, (otherwise, after_none), rest)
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
        self.after(&states);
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
            self.out.extend(otherwise.0);
            self.known = otherwise.1;
            for variable in self.known.variables.values_mut() {
                variable.depth = variable.depth.min(self.depth);
            }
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
        for known in left {
            let Some(Held::Value(code)) = held(known) else {
                return stop(
                    at,
                    format!("`{}` is put together in different ways", name::snake(php)),
                );
            };
            let next = known
                .variables
                .get(php)
                .and_then(|v| v.number)
                .and_then(|n| self.types.get(n))
                .map_or(code.ty, |(ty, _)| ty.clone());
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
        self.after(left);
        let name = self.named(php, &ty);
        let number = self.number(ty.clone());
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

    /// Where the translation is, to come back to it.
    fn saved(&self) -> Saved {
        Saved {
            out: self.out.len(),
            known: self.known.clone(),
            names: self.names.clone(),
            types: self.types.clone(),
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
            let depth = self.known.variables.get(&asked.path).map(|v| v.depth);
            let asked = if depth == Some(self.depth) {
                asked.given()
            } else {
                asked
            };
            let number = self.number(asked.ty.clone());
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
            if depth.is_some() {
                let number = (found.how == How::Held).then_some(number);
                self.keep(&asked.path, Held::Value(found), number);
            } else {
                self.known.there.insert(asked.path.clone(), found);
            }
            return Ok(true);
        }
        let given = match after.variables.get(&asked.path).map(|v| &v.held) {
            Some(Held::Value(code)) if !code.ty.is_open() => code.clone(),
            _ => {
                self.back_to(saved);
                return Ok(false);
            }
        };
        let same = after.variables.get(&asked.path) == self.known.variables.get(&asked.path);
        let mut inside = inside;
        let value = match inside.pop() {
            Some(Out::Do(text)) if !same || given.ty != asked.ty => text,
            Some(Out::Do(text)) => text,
            _ => {
                self.back_to(saved);
                return Ok(false);
            }
        };
        let name = asked.name.clone();
        let Some(value) = value.strip_prefix(&format!("{name} = ")) else {
            self.back_to(saved);
            return Ok(false);
        };
        let value = value
            .strip_prefix("Some(")
            .and_then(|v| v.strip_suffix(')'))
            .unwrap_or(value)
            .to_owned();
        self.after(&[after]);
        let number = self.number(asked.ty.clone());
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
        self.known
            .there
            .insert(asked.path.clone(), Code::fixed(Fixed::Null));
    }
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
