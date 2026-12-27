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

//! What is left of a function, told in words: the steps whoever goes on has to write, without the code they had.

use super::Program;
use super::expr::short;
use super::value::Fixed;
use crate::model::name;
use crate::php::{Block, ClassDecl, Expr, ExprKind, Stmt, StmtKind, expressions_of};

/// The most steps that are told.
const MOST: usize = 24;

/// The steps while they are gathered.
struct Steps {
    /// What each one does, with when it is done before it.
    list: Vec<String>,
    /// When the next one is done.
    when: &'static str,
}

impl Steps {
    /// Adds a step, unless it is there already.
    fn add(&mut self, step: String) {
        let step = if self.when.is_empty() {
            step
        } else {
            let mut letters = step.chars();
            let first: String = letters.next().map_or_default(|c| c.to_lowercase().collect());
            format!("{}{first}{}", self.when, letters.as_str())
        };
        if !self.list.contains(&step) {
            self.list.push(step);
        }
    }

    /// Runs with another moment.
    fn inside(&mut self, when: &'static str, run: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.when, when);
        run(self);
        self.when = before;
    }
}

/// When the steps of a condition are done.
const PERHAPS: &str = "On a condition, ";

/// When the steps of a loop are done.
const EACH: &str = "For each element, ";

impl<'m> Program<'m> {
    /// The steps of some statements.
    pub(super) fn told(&self, class: Option<&'m ClassDecl>, block: &[Stmt]) -> Vec<String> {
        let mut steps = Steps {
            list: Vec::new(),
            when: "",
        };
        self.statements(class, block, &mut steps);
        let count = steps.list.len();
        if count > MOST {
            steps.list.truncate(MOST);
            steps.list.push(format!("And {} more steps", count - MOST));
        }
        steps.list
    }

    /// The steps of a block.
    fn statements(&self, class: Option<&'m ClassDecl>, block: &[Stmt], steps: &mut Steps) {
        for statement in block {
            let some = |list: &[&Expr], steps: &mut Steps| {
                for e in list {
                    self.expression(class, e, steps);
                }
            };
            let perhaps = |inside: &Block, steps: &mut Steps| {
                let when = if steps.when == EACH { EACH } else { PERHAPS };
                steps.inside(when, |s| self.statements(class, inside, s));
            };
            match &statement.kind {
                StmtKind::Expr(e) => some(&[e], steps),
                StmtKind::Return(Some(e)) => {
                    some(&[e], steps);
                    if !matches!(e.kind, ExprKind::Null) {
                        steps.add(answer(e));
                    }
                }
                StmtKind::Echo(list) => {
                    some(&list.iter().collect::<Vec<_>>(), steps);
                    steps.add("Writes in the page".to_owned());
                }
                StmtKind::Page(_) => steps.add("Writes in the page".to_owned()),
                StmtKind::If(choice) => {
                    for (condition, inside) in &choice.branches {
                        some(&[condition], steps);
                        perhaps(inside, steps);
                    }
                    if let Some(inside) = &choice.otherwise {
                        perhaps(inside, steps);
                    }
                }
                StmtKind::Switch(subject, cases) => {
                    some(&[subject], steps);
                    for (_, inside) in cases {
                        perhaps(inside, steps);
                    }
                }
                StmtKind::Foreach(subject, _, _, inside) => {
                    some(&[subject], steps);
                    steps.inside(EACH, |s| self.statements(class, inside, s));
                }
                StmtKind::While(condition, inside, _) => {
                    some(&[condition], steps);
                    steps.inside(EACH, |s| self.statements(class, inside, s));
                }
                StmtKind::For(before, condition, after, inside) => {
                    some(
                        &before.iter().chain(condition).chain(after).collect::<Vec<_>>(),
                        steps,
                    );
                    steps.inside(EACH, |s| self.statements(class, inside, s));
                }
                StmtKind::Try(inside, catches, finally) => {
                    self.statements(class, inside, steps);
                    steps.add("Goes on when something of that fails".to_owned());
                    for (_, _, inside) in catches {
                        perhaps(inside, steps);
                    }
                    self.statements(class, finally.as_deref().unwrap_or_default(), steps);
                }
                StmtKind::Block(inside) => self.statements(class, inside, steps),
                _ => {}
            }
        }
    }

    /// The steps of an expression, those inside it first.
    fn expression(&self, class: Option<&'m ClassDecl>, e: &Expr, steps: &mut Steps) {
        let mut found: Vec<&Expr> = Vec::new();
        expressions_of(e, &mut |e| found.push(e));
        for e in found.into_iter().rev() {
            if let Some(step) = self.step(class, e) {
                steps.add(step);
            }
        }
    }

    /// What one expression does; nothing for one that only works out a value.
    fn step(&self, class: Option<&'m ClassDecl>, e: &Expr) -> Option<String> {
        let fixed = |e: Option<&Expr>| match self.fixed(class, e?)? {
            Fixed::Text(text) => Some(text),
            _ => None,
        };
        match &e.kind {
            ExprKind::Call(function, arguments) => {
                let first = fixed(arguments.first().map(|a| &a.value));
                if let Some(own) = self.own_function(function) {
                    return Some(self.calls(own));
                }
                match (function.as_str(), first) {
                    ("require_capability" | "has_capability", Some(capability)) => {
                        let named = self
                            .model
                            .permission_from(&capability)
                            .map_or(capability, |p| p.name.clone());
                        Some(format!("Asks for the permission `{named}`"))
                    }
                    ("get_config", Some(of)) if self.is_own(&of) => {
                        let key = fixed(arguments.get(1).map(|a| &a.value));
                        Some(key.map_or_else(
                            || "Reads the settings of the plugin".to_owned(),
                            |k| format!("Reads the setting `{k}`"),
                        ))
                    }
                    ("get_string", Some(key)) => Some(format!("Uses the text `{key}`")),
                    (name, _) if self.equivalences.is_php_function(name) => None,
                    ("isset" | "empty" | "is_null" | "defined" | "time", _) => None,
                    (name, _) => {
                        Some(self.uses(name, self.equivalences.function(name).map(|r| r.target.as_str())))
                    }
                }
            }
            ExprKind::MethodCall(object, method, arguments) => {
                if let Some(own) = self.own_method(class, object, method) {
                    return Some(self.calls(own));
                }
                match &object.kind {
                    ExprKind::Var(name) if name == "DB" => {
                        self.database_step(class, method, arguments.first().map(|a| &a.value))
                    }
                    ExprKind::Var(name) => Some(format!("Uses `{method}` of `{}`", name::snake(name))),
                    _ => Some(format!("Uses `{method}` of what it got")),
                }
            }
            ExprKind::StaticCall(of, method, _) => {
                if let Some(own) = self.own_static(class, of, method) {
                    return Some(self.calls(own));
                }
                if self.event(of).is_some() && method == "create" {
                    let event = &self.model.events[self.event(of)?];
                    return Some(format!("Publishes `{}`", event.name));
                }
                let target = self.equivalences.method(of, method).map(|r| r.target.as_str());
                Some(self.uses(&format!("{}::{method}", short(of)), target))
            }
            ExprKind::New(of, _) if !matches!(of.as_str(), "stdClass") => {
                let target = self.equivalences.find(of).map(|r| r.target.as_str());
                Some(self.uses(short(of), target))
            }
            ExprKind::Throw(_) => Some("Fails".to_owned()),
            ExprKind::Include(_) => Some("Runs another file".to_owned()),
            _ => None,
        }
    }

    /// The step that calls a function of the plugin.
    fn calls(&self, own: usize) -> String {
        let piece = &self.model.pieces[self.owns[own].piece];
        format!("Calls `{}`", piece.name)
    }

    /// The step that uses something of the platform.
    #[allow(clippy::unused_self, reason = "it goes with the others that tell a step")]
    fn uses(&self, what: &str, target: Option<&str>) -> String {
        match target.filter(|t| !t.is_empty()) {
            Some(target) => format!("Uses `{what}`, which is {target} in Kampus"),
            None => format!("Uses `{what}`, which has no known equal"),
        }
    }

    /// The step of a call of the database.
    fn database_step(
        &self,
        class: Option<&'m ClassDecl>,
        method: &str,
        first: Option<&Expr>,
    ) -> Option<String> {
        let named = |source: &str| {
            self.tables.iter().find(|t| t.source == source).map_or_else(
                || format!("`{source}`, of the platform"),
                |t| format!("`{}`", t.name),
            )
        };
        let first = first?;
        if method.contains("sql") || method == "execute" {
            let mut tables: Vec<String> = Vec::new();
            expressions_of(first, &mut |e| {
                let texts: Vec<&str> = match &e.kind {
                    ExprKind::Text(text) => vec![text],
                    ExprKind::Template(parts) => parts
                        .iter()
                        .filter_map(|p| match p {
                            crate::php::Part::Text(text) => Some(text.as_str()),
                            crate::php::Part::Value(_) => None,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                for piece in texts.iter().flat_map(|t| t.split('{').skip(1)) {
                    if let Some((table, _)) = piece.split_once('}') {
                        let table = named(table);
                        if !tables.contains(&table) {
                            tables.push(table);
                        }
                    }
                }
            });
            return Some(if tables.is_empty() {
                "Asks the database with a statement of its own".to_owned()
            } else {
                format!("Asks the database with a statement over {}", tables.join(", "))
            });
        }
        let table = match self.fixed(class, first) {
            Some(Fixed::Text(source)) => named(&source),
            _ => "a table that is worked out".to_owned(),
        };
        Some(match method {
            m if m.starts_with("insert") => format!("Adds rows to {table}"),
            m if m.starts_with("update") || m.starts_with("set_field") => format!("Changes rows of {table}"),
            m if m.starts_with("delete") => format!("Takes rows out of {table}"),
            m if m.starts_with("count") => format!("Counts the rows of {table}"),
            m if m.starts_with("record_exists") => format!("Looks whether {table} has a row"),
            m if m.starts_with("get_") => format!("Reads rows of {table}"),
            other => format!("Uses `{other}` of the database"),
        })
    }
}

/// The step that answers something.
fn answer(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Bool(value) => format!("Answers `{value}`"),
        ExprKind::Array(items) if items.is_empty() => "Answers an empty list".to_owned(),
        ExprKind::Array(items) => {
            let keys: Vec<String> = items
                .iter()
                .filter_map(|item| match &item.key.as_ref()?.kind {
                    ExprKind::Text(key) if key.is_empty() || key.contains('`') => Some("a key".to_owned()),
                    ExprKind::Text(key) => Some(format!("`{key}`")),
                    _ => None,
                })
                .collect();
            if keys.len() == items.len() && keys.len() <= 12 {
                format!("Answers a record with {}", keys.join(", "))
            } else {
                format!("Answers a list of {} values", items.len())
            }
        }
        ExprKind::Var(name) if name != "this" => format!("Answers `{}`", name::snake(name)),
        ExprKind::Property(_, field) => format!("Answers `{}` of what it has", name::snake(field)),
        ExprKind::Ternary(..) => "Answers one value or another, by a condition".to_owned(),
        ExprKind::Template(_) => "Answers a text it puts together".to_owned(),
        ExprKind::Unary(operator, _) if operator == "!" => "Answers whether a condition holds".to_owned(),
        ExprKind::Binary(operator, ..) => match operator.as_str() {
            "." => "Answers a text it puts together".to_owned(),
            "+" | "-" | "*" | "/" | "%" => "Answers a number it works out".to_owned(),
            _ => "Answers whether a condition holds".to_owned(),
        },
        _ => "Answers what that gives".to_owned(),
    }
}
