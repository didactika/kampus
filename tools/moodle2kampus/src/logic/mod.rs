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

//! The logic of a plugin in Rust: every function of the plugin whose steps have a certain equal in Kampus is written
//! whole; of the others, what comes before the first step that is not certain when it changes nothing, and what is left is
//! told in words.

#![allow(
    clippy::format_push_string,
    reason = "what is written here is code, put together piece by piece"
)]

mod body;
mod calls;
mod condition;
mod data;
mod expr;
mod filter;
mod form;
mod known;
mod names;
mod objects;
mod out;
mod taken;
mod told;
mod value;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::analysis::{Analysis, Parsed};
use crate::equivalence::Table as Equivalences;
use crate::model::{
    Caller, ColumnKind, Emptied, Field, Logic, LogicState, Model, Operation, Piece, Shape, Table, Taken, name,
};
use crate::php::{Block, ClassDecl, ClassKind, Expr, ExprKind, Function, Value, Visibility};
use body::{Body, Held};
use out::{Out, Writing};
use taken::Parameter;
use value::{Absent, Code, Fixed, How, Seen, Ty, fit};

pub(crate) use out::outside;
pub(crate) use value::row_type;

/// Writes the function of each piece of a plugin.
pub(crate) fn write(parsed: &Parsed, analysis: &Analysis, equivalences: &Equivalences, model: &mut Model) {
    let mut written: Vec<(usize, Logic)> = Vec::new();
    {
        let mut program = Program::new(parsed, analysis, equivalences, model);
        for own in 0..program.owns.len() {
            let piece = program.owns[own].piece;
            written.push((piece, program.finished(own).logic.clone()));
        }
        for (position, piece) in program.model.pieces.iter().enumerate() {
            if !program.owns.iter().any(|own| own.piece == position) {
                written.push((position, program.absent(piece)));
            }
        }
    }
    for (piece, logic) in written {
        if let Some(piece) = model.pieces.get_mut(piece) {
            piece.logic = logic;
        }
    }
}

/// A function of the plugin that is a piece of its logic.
struct Own<'m> {
    /// Its class.
    class: Option<&'m ClassDecl>,
    /// Itself.
    function: &'m Function,
    /// Its piece.
    piece: usize,
}

/// What whoever calls a function has to know of it.
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each one is something else a call has to know"
)]
struct Signature {
    /// Its name.
    name: String,
    /// What it takes.
    parameters: Vec<Parameter>,
    /// What it answers.
    answers: Ty,
    /// What is known of what it answers.
    seen: Seen,
    /// Whether it belongs to the service.
    receiver: bool,
    /// Whether it asks who asks.
    actor: bool,
    /// Whether it waits for something.
    awaits: bool,
    /// Whether it may fail.
    fails: bool,
    /// Whether it changes something.
    writes: bool,
    /// Whether it is whole.
    whole: bool,
    /// What it fails with.
    errors: BTreeSet<String>,
}

/// A function that was translated.
struct Finished {
    /// How it is called; why not, when nobody of the plugin may.
    signature: Result<Signature, String>,
    /// It, for its piece.
    logic: Logic,
}

/// Where the translation of a function is.
enum State {
    /// Nobody asked for it.
    New,
    /// It is being translated.
    Doing,
    /// It is done.
    Done(Rc<Finished>),
}

/// The plugin while its functions are translated.
struct Program<'m> {
    /// What it declares.
    model: &'m Model,
    /// The names its component has when it calls itself.
    components: Vec<String>,
    /// What each part of the platform is.
    equivalences: &'m Equivalences,
    /// Its tables as they are now.
    tables: Vec<Table>,
    /// Its constants outside classes; none for one that is worked out or that has several values.
    constants: BTreeMap<String, Option<Fixed>>,
    /// Its classes, by name in lower case.
    classes: BTreeMap<String, &'m ClassDecl>,
    /// Its functions.
    owns: Vec<Own<'m>>,
    /// Where each one is.
    states: Vec<State>,
    /// The objects its operations take.
    read: BTreeSet<String>,
}

/// What a body says once it was read.
struct Run {
    /// Its statements.
    out: Vec<Out>,
    /// Whether each variable changes.
    changes: Vec<bool>,
    /// Whether nobody could tell what each variable holds, because nothing was put in it.
    open: Vec<bool>,
    /// Where it stops and why.
    stop: Option<(usize, body::Stop)>,
    /// How many statements there were before each one of the plugin.
    marks: Vec<usize>,
    /// What it fails with.
    errors: BTreeSet<String>,
    /// Whether it changes something.
    writes: bool,
    /// What it leaves with.
    answers: Vec<Option<Code>>,
}

/// What the function of a declaration is given.
struct Frame {
    /// What each of its parameters holds.
    given: Vec<(String, Held)>,
    /// What it has to answer.
    wanted: Option<Ty>,
    /// Whether somebody asks.
    actor: bool,
}

/// The objects inside a shape, by name.
fn objects(shape: &Shape, found: &mut BTreeSet<String>) {
    match shape {
        Shape::List { of } => objects(of, found),
        Shape::Object { name, fields } => {
            found.insert(name.clone());
            for field in fields {
                objects(&field.shape, found);
            }
        }
        _ => {}
    }
}

/// A value that is known before the code runs.
fn known(value: &Value) -> Option<Fixed> {
    match value {
        Value::Null => Some(Fixed::Null),
        Value::Bool(value) => Some(Fixed::Bool(*value)),
        Value::Int(value) => Some(Fixed::Int(*value)),
        Value::Text(value) => Some(Fixed::Text(value.clone())),
        _ => None,
    }
}

impl<'m> Program<'m> {
    /// A plugin before any of its functions is translated.
    fn new(
        parsed: &'m Parsed,
        analysis: &'m Analysis,
        equivalences: &'m Equivalences,
        model: &'m Model,
    ) -> Self {
        let mut constants = BTreeMap::new();
        let mut classes = BTreeMap::new();
        let mut functions: BTreeMap<&str, &Function> = BTreeMap::new();
        for file in parsed.php.values() {
            for (name, value) in names::constants(file) {
                constants
                    .entry(name)
                    .and_modify(|before| {
                        if *before != value {
                            *before = None;
                        }
                    })
                    .or_insert(value);
            }
            for class in &file.classes {
                classes
                    .entry(class.full_name.to_ascii_lowercase())
                    .or_insert(class);
            }
            for function in &file.functions {
                functions.entry(&function.name).or_insert(function);
            }
        }
        let mut read = BTreeSet::new();
        for operation in &model.operations {
            objects(&operation.takes, &mut read);
        }
        let mut components = vec![analysis.plugin.component.clone()];
        if analysis.plugin.kind.code == "mod" {
            components.push(analysis.plugin.name.clone());
        }
        let mut program = Self {
            model,
            components,
            equivalences,
            tables: model.tables_now(),
            constants,
            classes,
            owns: Vec::new(),
            states: Vec::new(),
            read,
        };
        for (position, piece) in model.pieces.iter().enumerate() {
            let found = match piece.source.rsplit_once("::") {
                Some((class, method)) => program.method(class, method),
                None => functions.get(piece.source.as_str()).map(|f| (None, *f)),
            };
            if let Some((class, function)) = found {
                program.owns.push(Own {
                    class,
                    function,
                    piece: position,
                });
                program.states.push(State::New);
            }
        }
        program
    }

    /// A class of the plugin.
    fn class(&self, name: &str) -> Option<&'m ClassDecl> {
        self.classes
            .get(&name.trim_start_matches('\\').to_ascii_lowercase())
            .copied()
    }

    /// A method of a class or of one it extends, with the class that has it.
    fn method(&self, class: &str, method: &str) -> Option<(Option<&'m ClassDecl>, &'m Function)> {
        let mut class = self.class(class)?;
        for _ in 0..8 {
            if let Some(found) = class.methods.iter().find(|m| m.name.eq_ignore_ascii_case(method)) {
                return Some((Some(class), found));
            }
            class = self.class(class.extends.as_ref()?)?;
        }
        None
    }

    /// Whether a class that extends another one has a member of its own in place of that of the other.
    fn replaced(&self, class: Option<&ClassDecl>, has: impl Fn(&ClassDecl) -> bool) -> bool {
        let Some(base) = class else { return false };
        self.classes.values().any(|other| {
            let mut above = *other;
            for _ in 0..8 {
                let Some(next) = above.extends.as_ref().and_then(|name| self.class(name)) else {
                    return false;
                };
                if next.full_name == base.full_name {
                    return has(other);
                }
                above = next;
            }
            false
        })
    }

    /// Whether which method runs depends on the object it is asked of: a class that is there to be extended may have
    /// others in other plugins.
    fn depends(&self, class: Option<&'m ClassDecl>, method: &str) -> bool {
        let is_open = class.filter(|c| is_extended(c)).is_some_and(|class| {
            self.method(&class.full_name, method)
                .is_none_or(|(_, found)| !found.is_final && found.visibility != Visibility::Private)
        });
        is_open
            || self.replaced(class, |other| {
                other.methods.iter().any(|m| m.name.eq_ignore_ascii_case(method))
            })
    }

    /// The class a name means inside another one.
    fn meant(&self, inside: Option<&'m ClassDecl>, class: &str) -> Option<&'m ClassDecl> {
        match class.to_ascii_lowercase().as_str() {
            "self" | "static" => inside,
            "parent" => self.class(inside?.extends.as_ref()?),
            _ => self.class(class),
        }
    }

    /// The component of the converted plugin.
    fn component(&self) -> &'m str {
        &self.model.identity.component
    }

    /// Whether a component is the plugin.
    fn is_own(&self, component: &str) -> bool {
        self.components.iter().any(|c| c == component)
    }

    /// The key a text of the plugin has now, with the component before it.
    fn text_key(&self, key: &str) -> Option<String> {
        self.model.text_keys.get(key).cloned()
    }

    /// A value known before the code runs.
    fn fixed(&self, class: Option<&'m ClassDecl>, e: &Expr) -> Option<Fixed> {
        self.fixed_in(class, e, 0)
    }

    /// The same, some constants inside others.
    fn fixed_in(&self, class: Option<&'m ClassDecl>, e: &Expr, depth: usize) -> Option<Fixed> {
        if depth > 16 {
            return None;
        }
        let inside = |e: &Expr| self.fixed_in(class, e, depth + 1);
        match &e.kind {
            ExprKind::Null => Some(Fixed::Null),
            ExprKind::Bool(value) => Some(Fixed::Bool(*value)),
            ExprKind::Int(value) => Some(Fixed::Int(*value)),
            ExprKind::Text(value) => Some(Fixed::Text(value.clone())),
            ExprKind::Const(name) => {
                let short = name.rsplit('\\').next().unwrap_or(name);
                self.constants.get(short).cloned().flatten()
            }
            ExprKind::ClassConst(of, name) => {
                if of.eq_ignore_ascii_case("static")
                    && (class.is_some_and(is_extended)
                        || self.replaced(class, |other| other.constants.iter().any(|c| c.name == *name)))
                {
                    return None;
                }
                let mut class = self.meant(class, of)?;
                for _ in 0..8 {
                    if let Some(found) = class.constants.iter().find(|c| c.name == *name) {
                        return self.fixed_in(Some(class), found.value.as_ref()?, depth + 1);
                    }
                    class = self.class(class.extends.as_ref()?)?;
                }
                None
            }
            ExprKind::Unary(operator, inner) if operator == "-" => match inside(inner)? {
                Fixed::Int(value) => value.checked_neg().map(Fixed::Int),
                _ => None,
            },
            ExprKind::Binary(operator, left, right) => {
                match (operator.as_str(), inside(left)?, inside(right)?) {
                    ("+", Fixed::Int(a), Fixed::Int(b)) => a.checked_add(b).map(Fixed::Int),
                    ("-", Fixed::Int(a), Fixed::Int(b)) => a.checked_sub(b).map(Fixed::Int),
                    ("*", Fixed::Int(a), Fixed::Int(b)) => a.checked_mul(b).map(Fixed::Int),
                    (".", Fixed::Text(a), Fixed::Text(b)) => Some(Fixed::Text(a + &b)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The table an expression names; why not, when it does not.
    fn table(&self, class: Option<&'m ClassDecl>, e: &Expr) -> Result<&Table, String> {
        let Some(Fixed::Text(source)) = self.fixed(class, e) else {
            return Err("the table is worked out while the code runs".to_owned());
        };
        self.tables
            .iter()
            .find(|t| t.source == source)
            .ok_or_else(|| format!("it uses `{source}`, a table that is not of the plugin"))
    }

    /// The columns of a table with their types, by the name each had.
    fn columns(&self, table: &str) -> impl Iterator<Item = (&str, &str, Ty)> {
        self.tables
            .iter()
            .filter(move |t| t.name == table)
            .flat_map(|t| &t.columns)
            .map(|c| {
                let ty = match &c.kind {
                    ColumnKind::Uuid => Ty::Uuid,
                    ColumnKind::Varchar { .. } | ColumnKind::Text { .. } => Ty::Text,
                    ColumnKind::Integer { .. } => Ty::Int,
                    ColumnKind::Decimal { .. } => Ty::Decimal,
                    ColumnKind::Boolean => Ty::Bool,
                    ColumnKind::Timestamp => Ty::Instant,
                    ColumnKind::Bytes => Ty::Json,
                };
                let ty = if c.nullable { Ty::Opt(Box::new(ty)) } else { ty };
                (c.source.as_str(), c.name.as_str(), ty)
            })
    }

    /// A column by the name it had, with its type.
    fn column(&self, table: &str, source: &str) -> Option<(String, Ty)> {
        self.columns(table)
            .find(|(s, ..)| *s == source)
            .map(|(_, name, ty)| (name.to_owned(), ty))
    }

    /// What a column by the name it had was when it had no value.
    fn emptied(&self, table: &str, source: &str) -> Absent {
        let found = self
            .tables
            .iter()
            .filter(|t| t.name == table)
            .flat_map(|t| &t.columns)
            .find(|c| c.source == source);
        match found {
            Some(column) if !column.nullable => Absent::Never,
            Some(column) => match column.emptied {
                Emptied::Null => Absent::Null,
                Emptied::Zero => Absent::Zero,
                Emptied::Either => Absent::Several,
            },
            None => Absent::Several,
        }
    }

    /// What is known of a column that is read: only a text has there the type it had in the plugin, where the database
    /// gave the numbers as texts or as numbers.
    fn read(&self, table: &str, source: &str) -> Seen {
        let is_text = self
            .column(table, source)
            .is_some_and(|(_, ty)| matches!(ty, Ty::Text) || matches!(ty, Ty::Opt(of) if *of == Ty::Text));
        Seen {
            absent: self.emptied(table, source),
            exact: is_text,
            ..Seen::default()
        }
    }

    /// Whether some columns with one value each are those of one row at most.
    fn is_one(&self, table: &str, columns: &[String]) -> bool {
        columns.iter().any(|c| c == "id")
            || self.tables.iter().filter(|t| t.name == table).any(|t| {
                t.unique
                    .iter()
                    .any(|unique| !unique.is_empty() && unique.iter().all(|c| columns.contains(c)))
            })
    }

    /// The type of a column by the name it has now.
    fn column_now(&self, table: &str, name: &str) -> Option<Ty> {
        self.columns(table)
            .find(|(_, n, _)| *n == name)
            .map(|(.., ty)| ty)
    }

    /// A column a new row cannot be without and nobody gives.
    fn needed(&self, table: &str, given: &[(String, Code)]) -> Option<String> {
        self.tables
            .iter()
            .find(|t| t.name == table)?
            .columns
            .iter()
            .find(|c| {
                c.name != "id"
                    && !c.nullable
                    && c.default.is_none()
                    && !given.iter().any(|(n, _)| *n == c.name)
            })
            .map(|c| c.name.clone())
    }

    /// Whether an object is one an operation takes.
    fn is_read(&self, object: &str) -> bool {
        self.read.contains(object)
    }

    /// The position of the event a class is.
    fn event(&self, class: &str) -> Option<usize> {
        let class = class.trim_start_matches('\\');
        self.model
            .events
            .iter()
            .position(|e| e.source.trim_start_matches('\\').eq_ignore_ascii_case(class))
    }

    /// A value with the type that is needed, a row as an object of the messages included.
    fn shaped(&self, value: &Code, wanted: &Ty) -> Result<Code, String> {
        let done = |text: String| Ok(Code::free(text, wanted.clone()));
        match (&value.ty, wanted) {
            (Ty::Row(table), Ty::Object(object, fields)) => {
                if value.how == How::Free {
                    let row = Code::free("row", value.ty.clone());
                    let message = self.message(&row, table, object, fields)?;
                    done(format!("{{ let row = {}; {message} }}", value.text))
                } else {
                    done(self.message(value, table, object, fields)?)
                }
            }
            (Ty::Row(_), Ty::Opt(inner)) if matches!(**inner, Ty::Object(..)) => {
                done(format!("Some({})", self.shaped(value, inner)?.own()))
            }
            (Ty::List(from), Ty::List(to)) | (Ty::Opt(from), Ty::Opt(to))
                if matches!((&**from, &**to), (Ty::Row(_), Ty::Object(..))) =>
            {
                let (Ty::Row(table), Ty::Object(object, fields)) = (&**from, &**to) else {
                    return fit(value, wanted);
                };
                let how = if value.how == How::Free {
                    How::Free
                } else {
                    How::Lent
                };
                let row = Code {
                    how,
                    ..Code::free("row", (**from).clone())
                };
                let message = self.message(&row, table, object, fields)?;
                let (goes, ends) = match (&value.ty, value.how) {
                    (Ty::List(_), How::Free) => (format!("{}.into_iter()", value.piece()), ".collect()"),
                    (Ty::List(_), _) => (format!("{}.iter()", value.piece()), ".collect()"),
                    (_, How::Held) => (value.lend(), ""),
                    _ => (value.piece(), ""),
                };
                done(format!("{goes}.map(|row| {message}){ends}"))
            }
            _ => fit(value, wanted),
        }
    }

    /// An object of the messages with the columns of a row.
    fn message(&self, row: &Code, table: &str, object: &str, fields: &[Field]) -> Result<String, String> {
        let mut written = Vec::with_capacity(fields.len());
        for field in fields {
            let ty = Ty::of_field(field, false);
            let code = match self.column(table, &field.source) {
                Some((column, held)) => {
                    let part = Code {
                        how: if row.how == How::Free {
                            How::Free
                        } else {
                            How::Held
                        },
                        ..Code::held(format!("{}.{column}", row.piece()), held)
                    };
                    fit(&part, &ty)
                        .map_err(|why| format!("`{}` of the answer: {why}", field.source))?
                        .own()
                }
                None if field.optional => "None".to_owned(),
                None => return Err(format!("a row of `{table}` has no `{}`", field.source)),
            };
            written.push(format!("{}: {code}", field.name));
        }
        Ok(format!("messages::{object} {{ {} }}", written.join(", ")))
    }

    /// The method a call of a class names.
    fn own_static(&self, inside: Option<&'m ClassDecl>, class: &str, method: &str) -> Option<usize> {
        let class = self.meant(inside, class)?;
        let (_, function) = self.method(&class.full_name, method)?;
        self.owns.iter().position(|o| std::ptr::eq(o.function, function))
    }

    /// The method a call of an object names, when the object is that of the function.
    fn own_method(&self, inside: Option<&'m ClassDecl>, object: &Expr, method: &str) -> Option<usize> {
        matches!(&object.kind, ExprKind::Var(name) if name == "this")
            .then(|| self.own_static(inside, "self", method))
            .flatten()
    }

    /// The function a call names.
    fn own_function(&self, function: &str) -> Option<usize> {
        let short = function.rsplit('\\').next().unwrap_or(function);
        self.owns
            .iter()
            .position(|o| o.class.is_none() && o.function.name.eq_ignore_ascii_case(short))
    }

    /// How a function is called.
    fn signature(&mut self, own: usize) -> Result<Signature, String> {
        if matches!(self.states.get(own), Some(State::Doing)) {
            return Err("it calls itself, or another function that calls it".to_owned());
        }
        self.finished(own).signature.clone()
    }

    /// A function, translated the first time somebody asks for it.
    fn finished(&mut self, own: usize) -> Rc<Finished> {
        if let State::Done(done) = &self.states[own] {
            return Rc::clone(done);
        }
        self.states[own] = State::Doing;
        let done = Rc::new(self.translate(own));
        self.states[own] = State::Done(Rc::clone(&done));
        done
    }

    /// Translates a function.
    fn translate(&mut self, own: usize) -> Finished {
        let piece = &self.model.pieces[self.owns[own].piece];
        match &piece.caller {
            Caller::Operation { name } => {
                let operation = self.model.operations.iter().find(|o| o.name == *name);
                match operation {
                    Some(operation) => self.operation(own, piece, operation),
                    None => self.declared(own, piece, Vec::new(), Vec::new()),
                }
            }
            Caller::Job { .. } => self.declared(own, piece, Vec::new(), Vec::new()),
            Caller::Listener => {
                let carried = self.carried(&piece.source);
                let takes = vec![Self::heard()];
                let given = self.owns[own]
                    .function
                    .parameters
                    .first()
                    .map(|p| (p.name.clone(), Held::Heard(carried)));
                self.declared(own, piece, given.into_iter().collect(), takes)
            }
            Caller::Plugin => self.plugin(own, piece),
        }
    }

    /// The function of a piece the plugin names and does not have: its declaration says how it is called.
    fn absent(&self, piece: &Piece) -> Logic {
        let mut logic = Logic {
            receiver: true,
            awaits: true,
            fails: true,
            answers: Ty::Nothing.name(),
            errors: vec![self.not_written("it")],
            code: format!("waiting({:?}).await\n", piece.source),
            why: "the plugin names it and has no such function".to_owned(),
            ..Logic::default()
        };
        let operation = match &piece.caller {
            Caller::Operation { name } => self.model.operations.iter().find(|o| o.name == *name),
            _ => None,
        };
        if let Some(operation) = operation {
            logic.actor = true;
            logic.answers = Ty::of(&operation.answers).name();
            logic.takes = Self::asked(operation);
        } else if piece.caller == Caller::Listener {
            logic.takes = vec![Self::heard()];
        }
        let names: Vec<&str> = logic
            .actor
            .then_some("actor")
            .into_iter()
            .chain(logic.takes.iter().map(|t| t.name.as_str()))
            .collect();
        logic.code = not_used(&names) + &logic.code;
        logic
    }

    /// What the function of an operation takes.
    fn asked(operation: &Operation) -> Vec<Taken> {
        if operation.takes == Shape::Nothing {
            return Vec::new();
        }
        vec![Taken {
            name: "asked".to_owned(),
            ty: format!("&{}", Ty::of(&operation.takes).name()),
        }]
    }

    /// What the function of a listener takes.
    fn heard() -> Taken {
        Taken {
            name: "event".to_owned(),
            ty: "&Event".to_owned(),
        }
    }

    /// What a function that waits fails with.
    fn not_written(&self, what: &str) -> String {
        format!(
            "`unavailable` (`{}.not_written`) until somebody writes {what}",
            self.component()
        )
    }

    /// The properties every event a listener hears has, with the field of the payload that says each now.
    fn carried(&self, handler: &str) -> Vec<(String, String)> {
        let mut found: Option<Vec<(String, String)>> = None;
        for listener in self.model.listeners.iter().filter(|l| l.handler == handler) {
            let carries: Vec<(String, String)> = match self.event(&listener.source) {
                Some(event) => self.model.events[event]
                    .fields
                    .iter()
                    .filter(|f| *f == "account")
                    .map(|f| ("relateduserid".to_owned(), f.clone()))
                    .chain(std::iter::once(("objectid".to_owned(), String::new())))
                    .collect(),
                None => self
                    .equivalences
                    .find(&format!("event:{}", listener.source))
                    .map_or_default(|row| {
                        row.carries
                            .iter()
                            .map(|(had, has)| (had.clone(), has.clone()))
                            .collect()
                    }),
            };
            found = Some(match found {
                None => carries,
                Some(before) => before.into_iter().filter(|c| carries.contains(c)).collect(),
            });
        }
        found.unwrap_or_default()
    }

    /// Translates the function of an operation.
    fn operation(&mut self, own: usize, piece: &Piece, operation: &Operation) -> Finished {
        let fields = match &operation.takes {
            Shape::Object { fields, .. } => fields.as_slice(),
            _ => &[],
        };
        let mut given = Vec::new();
        for (position, parameter) in self.owns[own].function.parameters.iter().enumerate() {
            let field = fields
                .iter()
                .find(|f| f.source == parameter.name)
                .or_else(|| fields.get(position));
            if let Some(field) = field {
                let held = Code::held(format!("asked.{}", field.name), Ty::of_field(field, true));
                let mut seen = Ty::seen_of_field(field);
                if !matches!(held.ty, Ty::Opt(_)) {
                    seen.absent = Absent::Never;
                }
                let held = held.with(seen);
                given.push((parameter.name.clone(), Held::Value(held)));
            }
        }
        let takes = Self::asked(operation);
        let frame = Frame {
            given,
            wanted: Some(Ty::of(&operation.answers)),
            actor: true,
        };
        self.framed(own, piece, &frame, takes)
    }

    /// Translates the function of a job or of a listener.
    fn declared(
        &mut self,
        own: usize,
        piece: &Piece,
        given: Vec<(String, Held)>,
        takes: Vec<Taken>,
    ) -> Finished {
        let frame = Frame {
            given,
            wanted: Some(Ty::Nothing),
            actor: false,
        };
        self.framed(own, piece, &frame, takes)
    }

    /// Translates a function whose signature its declaration gives.
    fn framed(&mut self, own: usize, piece: &Piece, frame: &Frame, takes: Vec<Taken>) -> Finished {
        let run = self.run(own, frame);
        let answers = frame.wanted.clone().unwrap_or(Ty::Nothing);
        let mut logic = self.finish(own, piece, run, &answers, takes);
        logic.actor = frame.actor;
        if logic.state == LogicState::Written {
            let given = frame.actor.then_some("actor").into_iter();
            let given = given.chain(logic.takes.iter().map(|t| t.name.as_str()));
            let unused: Vec<&str> = given.filter(|name| !out::uses(&logic.code, name)).collect();
            logic.code = not_used(&unused) + &logic.code;
        }
        logic.receiver = true;
        logic.fails = true;
        logic.awaits = true;
        Finished {
            signature: Err(format!("it calls `{}`, which only Kampus calls now", piece.name)),
            logic,
        }
    }

    /// Reads the body of a function with what it is given.
    fn run(&mut self, own: usize, frame: &Frame) -> Run {
        let (class, function) = (self.owns[own].class, self.owns[own].function);
        let nothing: Block = Vec::new();
        let block = function.body.as_ref().unwrap_or(&nothing);
        let mut body = Body::new(self, class, frame.wanted.clone(), frame.actor);
        body.prepare(block);
        for (name, held) in &frame.given {
            body.parameter(name, held.clone());
        }
        let (marks, mut stop) = body.whole(block);
        if stop.is_none() && !out::ends(&body.out) {
            let ends = match &frame.wanted {
                Some(Ty::Nothing) => Ok(None),
                Some(wanted) => fit(&Code::fixed(Fixed::Null), wanted).map(|v| Some(Some(v))),
                None => Ok(Some(None)),
            };
            match ends {
                Ok(None) => {}
                Ok(Some(value)) => body.out.push(Out::Return(value)),
                Err(_) => {
                    let line = function.span.line;
                    let why = "it may end without an answer".to_owned();
                    stop = Some((block.len(), body::Stop { line, why }));
                }
            }
        }
        let mut answers = Vec::new();
        out::answers(&body.out, &mut answers);
        Run {
            changes: body.types.iter().map(|slot| slot.changes).collect(),
            open: body.types.iter().map(|slot| slot.ty.is_open()).collect(),
            out: body.out,
            stop,
            marks,
            errors: body.errors,
            writes: body.writes,
            answers,
        }
    }

    /// Translates a function only the plugin calls: first to know what it answers, and then to answer it.
    fn plugin(&mut self, own: usize, piece: &Piece) -> Finished {
        let function = self.owns[own].function;
        let (parameters, given) = self.taken(self.owns[own].class, function);
        let said = taken::answers(function);
        let declares = function
            .returns
            .as_deref()
            .is_some_and(|ty| taken::is_simple(ty.trim_start_matches('?')));
        let mut frame = Frame {
            given,
            wanted: match &said {
                Some(Ty::Text | Ty::Int) | None => None,
                Some(known) => Some(known.clone()),
            },
            actor: true,
        };
        let mut run = self.run(own, &frame);
        let mut answers = frame.wanted.clone();
        if run.stop.is_none() && answers.is_none() {
            match answered(&run.answers, said.as_ref()).and_then(|ty| {
                taken::declared(function, &run.answers).map_or(Ok(ty), |why| Err(why.to_owned()))
            }) {
                Ok(ty) => {
                    frame.wanted = Some(ty.clone());
                    run = self.run(own, &frame);
                    answers = Some(ty);
                }
                Err(why) => {
                    run.stop = Some((
                        run.marks.len().saturating_sub(1),
                        body::Stop {
                            line: function.span.line,
                            why,
                        },
                    ));
                }
            }
        } else if answers.is_none() {
            let has_answer = function.body.as_ref().is_some_and(|b| body::gives(b));
            answers = said
                .filter(|t| *t == Ty::Text)
                .or_else(|| (!has_answer).then_some(Ty::Nothing));
        }
        if let Some(refused) = taken::refused(function) {
            run.stop = Some((
                0,
                body::Stop {
                    line: function.span.line,
                    why: refused.to_owned(),
                },
            ));
        }
        let answers = answers.unwrap_or(Ty::Json);
        let seen = run
            .answers
            .iter()
            .flatten()
            .map(Code::seen)
            .reduce(Seen::or)
            .unwrap_or_default();
        let seen = Seen {
            exact: seen.exact || declares,
            lone: seen.lone
                && !parameters
                    .iter()
                    .any(|p| matches!(p.ty, Ty::Row(_) | Ty::List(_))),
            ..seen
        };
        let writes = run.writes;
        let errors = run.errors.clone();
        let every: Vec<Taken> = parameters
            .iter()
            .map(|p| Taken {
                name: p.name.clone(),
                ty: p.ty.parameter(),
            })
            .collect();
        let logic = self.finish(own, piece, run, &answers, every);
        let whole = logic.state == LogicState::Written;
        let parameters: Vec<Parameter> = parameters
            .into_iter()
            .filter(|p| logic.takes.iter().any(|t| t.name == p.name))
            .collect();
        let signature = Signature {
            name: piece.name.clone(),
            parameters,
            answers,
            seen,
            receiver: logic.receiver,
            actor: logic.actor,
            awaits: logic.awaits,
            fails: logic.fails,
            writes,
            whole,
            errors,
        };
        Finished {
            signature: Ok(signature),
            logic,
        }
    }

    /// The function of a piece whose body was read whole.
    fn whole(piece: &Piece, run: Run, answers: &Ty, takes: Vec<Taken>) -> Logic {
        let mut out = run.out;
        out::tidy(&mut out);
        out::together(&mut out);
        let fails = out::fails(&out);
        let varying = out::changing(&out, &run.changes);
        let writing = Writing {
            changes: &varying,
            open: &run.open,
            answers,
            fails,
        };
        let mut code = writing.block(&out, true);
        if fails && !out::ends(&out) {
            code.push_str("Ok(())\n");
        }
        let code = form::arrays(&out::plain(&code));
        let uses = |name: &str| out::uses(&code, name);
        Logic {
            state: LogicState::Written,
            receiver: uses("self"),
            actor: uses("actor"),
            takes: takes
                .into_iter()
                .filter(|t| piece.caller != Caller::Plugin || uses(&t.name))
                .collect(),
            answers: answers.name(),
            awaits: out::awaits(&code),
            fails,
            errors: run.errors.into_iter().collect(),
            code,
            line: None,
            why: String::new(),
            left: Vec::new(),
        }
    }

    /// The function of a piece from what was read of its body.
    fn finish(&mut self, own: usize, piece: &Piece, mut run: Run, answers: &Ty, takes: Vec<Taken>) -> Logic {
        let Some((position, stop)) = run.stop.take() else {
            let mut logic = Self::whole(piece, run, answers, takes);
            let block = self.owns[own].function.body.as_ref();
            logic.left.extend(block.and_then(calls::unsaid));
            return logic;
        };
        let Run {
            mut out,
            changes,
            open,
            marks,
            errors,
            ..
        } = run;
        let mut errors: Vec<String> = errors.into_iter().collect();
        let changed = out.iter().position(Out::changes);
        let from = marks
            .iter()
            .rposition(|mark| changed.is_some_and(|at| *mark <= at))
            .map_or(position, |first| first.min(position));
        out.truncate(marks.get(from).copied().unwrap_or(out.len()));
        out::tidy_beginning(&mut out);
        let is_answered = out::answer_as(&mut out, &|value| match answers {
            Ty::Json => value::of_any_type(value),
            _ => fit(value, answers).ok(),
        });
        let begun = is_answered && out.iter().any(|o| !matches!(o, Out::Let { .. }));
        if !begun {
            out.clear();
            errors.clear();
        }
        let varying = out::changing(&out, &changes);
        let writing = Writing {
            changes: &varying,
            open: &open,
            answers,
            fails: true,
        };
        let mut code = form::arrays(&out::plain(&writing.block(&out, false)));
        let mut unused: Vec<String> = takes
            .iter()
            .map(|t| t.name.clone())
            .chain(matches!(piece.caller, Caller::Operation { .. }).then(|| "actor".to_owned()))
            .filter(|name| !out::uses(&code, name))
            .collect();
        unused.extend(out::unused(&out).into_iter().map(|name| format!("&{name}")));
        code.push_str(&not_used(&unused));
        code.push_str(&format!("waiting({:?}).await\n", piece.source));
        errors.push(self.not_written(if begun { "the rest" } else { "it" }));
        let function = self.owns[own].function;
        let rest = function
            .body
            .as_ref()
            .and_then(|b| b.get(from..))
            .unwrap_or_default();
        Logic {
            state: if begun {
                LogicState::Partly
            } else {
                LogicState::Waiting
            },
            receiver: true,
            actor: out::uses(&code, "actor"),
            takes,
            answers: answers.name(),
            awaits: true,
            fails: true,
            errors,
            code,
            line: Some(stop.line),
            why: stop.why,
            left: self.told(self.owns[own].class, rest),
        }
    }
}

/// What a function answers, from everything it leaves with; why it has no type, when it has none.
fn answered(left: &[Option<Code>], said: Option<&Ty>) -> Result<Ty, String> {
    let is_false = |code: &Code| code.fixed == Some(Fixed::Bool(false));
    let gives = left
        .iter()
        .flatten()
        .any(|c| c.ty != Ty::Bool && c.ty != Ty::Null && c.ty != Ty::Nothing);
    if left.iter().all(Option::is_none) {
        return Ok(Ty::Nothing);
    }
    let is_nothing = |code: &Option<Code>| code.as_ref().is_none_or(|c| c.ty == Ty::Null);
    if gives && left.iter().any(is_nothing) && left.iter().flatten().any(is_false) {
        return Err("it answers no in one place and nothing in another".to_owned());
    }
    let mut found: Option<Ty> = None;
    for code in left {
        let ty = match code {
            Some(code) if !(gives && is_false(code)) => code.ty.clone(),
            _ => Ty::Null,
        };
        found = Some(match found {
            None => ty,
            Some(before) => before.both(&ty).ok_or("it answers values of different types")?,
        });
    }
    let found = found.unwrap_or(Ty::Nothing);
    if found.is_open() {
        return Err("what it answers is always empty".to_owned());
    }
    Ok(match (said, &found) {
        (Some(Ty::Text), Ty::Int | Ty::Uuid) => Ty::Text,
        (Some(Ty::Int), Ty::Bool) => Ty::Int,
        _ => found,
    })
}

/// The statement that says that some names are not used; nothing without them.
fn not_used<T: AsRef<str>>(names: &[T]) -> String {
    let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
    match names.as_slice() {
        [] => String::new(),
        [only] => format!("let _ = {only};\n"),
        several => format!("let _ = ({});\n", several.join(", ")),
    }
}

/// Whether a class only serves to be part of others.
fn is_extended(class: &ClassDecl) -> bool {
    class.is_abstract || class.kind == ClassKind::Trait
}

/// The name of a parameter in Rust.
fn parameter_name(named: &str, ty: &Ty) -> String {
    let base = match ty {
        Ty::Opt(inner) => inner,
        other => other,
    };
    match base {
        Ty::Uuid => name::reference(named),
        Ty::Instant => name::column(named),
        _ => name::free(name::snake(named)),
    }
}
