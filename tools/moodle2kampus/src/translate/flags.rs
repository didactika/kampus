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

//! Which columns of one digit only say yes or no. The schema of a plugin has no booleans, and such a column may as well
//! keep a mode: the code of the plugin says which it is, by what it compares it with and what it gives it.

use std::collections::{BTreeMap, BTreeSet};

use crate::analysis::Parsed;
use crate::php::{Block, Expr, ExprKind, Function, Resolver, StmtKind, Value, expressions, truths};

/// The fields of a form that say yes or no.
const YES_OR_NO: [&str; 3] = ["checkbox", "advcheckbox", "selectyesno"];

/// What the code of a plugin says of the fields it names.
#[derive(Debug, Default)]
pub(super) struct Flags {
    /// The names of those used as yes or no.
    yes_or_no: BTreeSet<String>,
    /// The names of those that take other values.
    others: BTreeSet<String>,
    /// The constants of the plugin that are numbers, by their name without their class.
    constants: BTreeMap<String, Vec<i64>>,
}

/// What a value says of the field it is compared with or given to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    /// It is yes or no.
    Flag,
    /// It is something else.
    Other,
    /// Nothing.
    Nothing,
}

impl Flags {
    /// Reads the code of a plugin.
    pub(super) fn read(parsed: &Parsed) -> Self {
        let mut found = Self::default();
        for file in parsed.php.values() {
            let mut resolver = Resolver::default();
            resolver.follow(&file.statements);
            for (name, value) in &resolver.constants {
                found.constant(name, value);
            }
            for constant in file.classes.iter().flat_map(|c| &c.constants) {
                if let Some(value) = &constant.value {
                    found.constant(&constant.name, &resolver.value(value));
                }
            }
        }
        for file in parsed.php.values() {
            found.block(&file.statements);
            let methods = file.classes.iter().flat_map(|c| &c.methods);
            for function in file.functions.iter().chain(methods) {
                found.function(function);
            }
        }
        found
    }

    /// Whether a column says yes or no, as far as the code of the plugin shows it.
    pub(super) fn says(&self, column: &str) -> bool {
        self.yes_or_no.contains(column) && !self.others.contains(column)
    }

    /// Keeps a constant that is a number.
    fn constant(&mut self, name: &str, value: &Value) {
        if let Value::Int(number) = value {
            let short = name.rsplit("::").next().unwrap_or(name);
            self.constants.entry(short.to_owned()).or_default().push(*number);
        }
    }

    /// Reads a function.
    fn function(&mut self, function: &Function) {
        if let Some(body) = &function.body {
            self.block(body);
        }
    }

    /// Reads some statements.
    fn block(&mut self, block: &Block) {
        let mut asked = Vec::new();
        truths(block, &mut |e| asked.extend(field(e)));
        self.yes_or_no.extend(asked);
        self.choices(block);
        let mut found = Vec::new();
        expressions(block, &mut |e| found.push(e));
        for e in found {
            self.expression(e);
        }
    }

    /// Reads what each `switch` compares.
    fn choices(&mut self, block: &Block) {
        for statement in block {
            match &statement.kind {
                StmtKind::Switch(subject, cases) => {
                    for (value, inside) in cases {
                        if let (Some(name), Some(value)) = (field(subject), value) {
                            self.keep(name, self.says_of(value, true));
                        }
                        self.choices(inside);
                    }
                }
                StmtKind::If(choice) => {
                    for (_, inside) in &choice.branches {
                        self.choices(inside);
                    }
                    if let Some(inside) = &choice.otherwise {
                        self.choices(inside);
                    }
                }
                StmtKind::Foreach(_, _, _, inside)
                | StmtKind::For(_, _, _, inside)
                | StmtKind::While(_, inside, _)
                | StmtKind::Block(inside) => self.choices(inside),
                StmtKind::Try(inside, catches, finally) => {
                    self.choices(inside);
                    for (_, _, inside) in catches {
                        self.choices(inside);
                    }
                    if let Some(inside) = finally {
                        self.choices(inside);
                    }
                }
                _ => {}
            }
        }
    }

    /// Reads an expression.
    fn expression(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Binary(operator, left, right) => {
                for (named, value) in [(left, right), (right, left)] {
                    let Some(name) = field(named) else { continue };
                    let says = match operator.as_str() {
                        "==" | "===" | "!=" | "!==" | "<>" => self.says_of(value, true),
                        "<" | ">" | "<=" | ">=" => match self.says_of(value, true) {
                            Says::Flag => Says::Nothing,
                            says => says,
                        },
                        "+" | "-" | "*" | "/" | "%" | "&" | "|" => Says::Other,
                        _ => Says::Nothing,
                    };
                    self.keep(name, says);
                }
            }
            ExprKind::Assign(target, None, value) => {
                if let Some(name) = field(target) {
                    self.keep(name, self.says_of(value, false));
                }
            }
            ExprKind::Array(items) => {
                for item in items {
                    if let Some(ExprKind::Text(name)) = item.key.as_ref().map(|k| &k.kind) {
                        self.keep(name.to_ascii_lowercase(), self.says_of(&item.value, false));
                    }
                }
            }
            ExprKind::Call(function, arguments) if function == "in_array" => {
                if let Some(name) = arguments.first().and_then(|a| field(&a.value)) {
                    self.keep(name, Says::Other);
                }
            }
            ExprKind::MethodCall(_, method, arguments) if method == "addElement" => {
                if let [kind, name, ..] = arguments.as_slice()
                    && let (ExprKind::Text(kind), ExprKind::Text(name)) = (&kind.value.kind, &name.value.kind)
                {
                    let is_flag = YES_OR_NO.contains(&kind.as_str());
                    self.keep(
                        name.to_ascii_lowercase(),
                        if is_flag { Says::Flag } else { Says::Other },
                    );
                }
            }
            ExprKind::Text(text) => self.statement(text),
            _ => {}
        }
    }

    /// Reads the comparisons with a number a statement of the database has.
    fn statement(&mut self, text: &str) {
        let words: Vec<&str> = text
            .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ','))
            .filter(|w| !w.is_empty())
            .collect();
        for three in words.windows(3) {
            let [name, operator, value] = three else { continue };
            let compares = matches!(*operator, "=" | "<>" | "!=" | ">" | "<" | ">=" | "<=");
            if let (true, Ok(number)) = (compares, value.parse::<i64>()) {
                let name = name.rsplit('.').next().unwrap_or(name).to_ascii_lowercase();
                self.keep(name, of_number(number));
            }
        }
    }

    /// What a value says; a constant nobody knows is some mode when the field is compared with it.
    fn says_of(&self, value: &Expr, compared: bool) -> Says {
        let named = |name: &str| match self.constants.get(name) {
            Some(numbers) if numbers.iter().all(|n| of_number(*n) == Says::Flag) => Says::Nothing,
            Some(_) => Says::Other,
            None if compared => Says::Other,
            None => Says::Nothing,
        };
        match &value.kind {
            ExprKind::Bool(_) => Says::Flag,
            ExprKind::Int(number) => of_number(*number),
            ExprKind::Text(text) => match text.parse::<i64>() {
                Ok(number) => of_number(number),
                Err(_) if text.is_empty() || !compared => Says::Nothing,
                Err(_) => Says::Other,
            },
            ExprKind::Unary(operator, _) if operator == "!" => Says::Flag,
            ExprKind::Unary(operator, _) if operator == "-" => Says::Other,
            ExprKind::Cast(to, _) if to == "bool" => Says::Flag,
            ExprKind::Ternary(_, Some(then), otherwise) => {
                match (self.says_of(then, false), self.says_of(otherwise, false)) {
                    (Says::Other, _) | (_, Says::Other) => Says::Other,
                    (Says::Flag, Says::Flag) => Says::Flag,
                    _ => Says::Nothing,
                }
            }
            ExprKind::New(class, arguments) if class.ends_with("external_value") => {
                match arguments.first().map(|a| &a.value.kind) {
                    Some(ExprKind::Const(kind)) if kind == "PARAM_BOOL" => Says::Flag,
                    _ => Says::Nothing,
                }
            }
            ExprKind::Const(name) | ExprKind::ClassConst(_, name) => named(name),
            _ => Says::Nothing,
        }
    }

    /// Keeps what is said of a field.
    fn keep(&mut self, name: String, says: Says) {
        match says {
            Says::Flag => {
                self.yes_or_no.insert(name);
            }
            Says::Other => {
                self.others.insert(name);
            }
            Says::Nothing => {}
        }
    }
}

/// What a number says.
const fn of_number(number: i64) -> Says {
    if matches!(number, 0 | 1) {
        Says::Flag
    } else {
        Says::Other
    }
}

/// The name of the field an expression reads.
fn field(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Property(_, name) => Some(name.to_ascii_lowercase()),
        ExprKind::Index(_, Some(index)) => match &index.kind {
            ExprKind::Text(name) => Some(name.to_ascii_lowercase()),
            _ => None,
        },
        _ => None,
    }
}
