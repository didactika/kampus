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

//! What a plugin uses of the platform: functions, classes, globals, the functions the platform calls in it and the
//! modules of its scripts, each with its places and its equivalence.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::{ClassSymbol, FileReport, FunctionSymbol, Language, Parsed, Role, script};
use crate::equivalence::{Equivalence, State, Table};
use crate::php::{Block, Expr, ExprKind, Function, PhpFile, expressions, expressions_of};

/// Where something is used.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Place {
    /// The file.
    pub file: String,
    /// The line.
    pub line: usize,
}

/// Something of the platform a plugin uses.
#[derive(Debug, Clone, Serialize)]
pub struct Use {
    /// What it is, as the code names it.
    pub api: String,
    /// Whether the table of equivalences knows it.
    pub known: bool,
    /// How much of the work its equivalence leaves; what the table does not know is for a person.
    pub state: State,
    /// What it is in Kampus.
    pub target: String,
    /// What to know when changing it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// What people have no more because of it; empty when they lose nothing.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub lost: String,
    /// Where it is used, tests and what comes from others left out.
    pub places: Vec<Place>,
}

/// The globals of the platform.
const GLOBALS: &[&str] = &["DB", "CFG", "USER", "PAGE", "OUTPUT", "COURSE", "SESSION", "SITE"];

/// Reads what every file uses; answers also how many calls go to PHP itself.
pub(super) fn read(
    parsed: &Parsed,
    files: &[FileReport],
    functions: &[FunctionSymbol],
    classes: &[ClassSymbol],
    table: &Table,
) -> (Vec<Use>, usize) {
    let mut gather = Gather {
        table,
        functions: functions.iter().map(|f| f.name.to_ascii_lowercase()).collect(),
        classes: classes.iter().map(|c| c.name.to_ascii_lowercase()).collect(),
        found: BTreeMap::new(),
        php_calls: 0,
        file: String::new(),
        variables: BTreeMap::new(),
    };
    for file in files {
        if matches!(
            file.role,
            Role::Vendored | Role::Test | Role::Built | Role::Strings
        ) {
            continue;
        }
        file.path.clone_into(&mut gather.file);
        if let Some(php) = parsed.php.get(&file.path) {
            gather.php(php);
        } else if file.language == Language::Script
            && let Some(text) = parsed.source.text(&file.path)
        {
            for (module, line) in script::imports(&text) {
                gather.add(format!("script:{module}"), line, |table, api| {
                    table.find(api).cloned()
                });
            }
        }
    }
    for function in functions {
        if let Some(callback) = &function.callback {
            function.file.clone_into(&mut gather.file);
            gather.add(format!("callback:{callback}"), function.line, |table, api| {
                table.find(api).cloned()
            });
        }
    }
    let php_calls = gather.php_calls;
    (gather.finish(), php_calls)
}

/// What is gathered while files are read.
struct Gather<'t> {
    /// The table of equivalences.
    table: &'t Table,
    /// The functions of the plugin, in lower case.
    functions: BTreeSet<String>,
    /// The classes of the plugin, in lower case.
    classes: BTreeSet<String>,
    /// What was found, by its name.
    found: BTreeMap<String, Use>,
    /// How many calls go to PHP itself.
    php_calls: usize,
    /// The file being read.
    file: String,
    /// The classes of the variables of the function being read, as far as they are known.
    variables: BTreeMap<String, String>,
}

impl Gather<'_> {
    /// Notes a use.
    fn add(&mut self, api: String, line: usize, find: impl Fn(&Table, &str) -> Option<Equivalence>) {
        let place = Place {
            file: self.file.clone(),
            line,
        };
        let table = self.table;
        let entry = self.found.entry(api.clone()).or_insert_with(|| {
            let row = find(table, &api);
            Use {
                known: row.is_some(),
                state: row.as_ref().map_or(State::Manual, |r| r.state),
                target: row.as_ref().map_or_default(|r| r.target.clone()),
                lost: row.as_ref().map_or_default(|r| r.lost.clone()),
                note: row.map_or_default(|r| r.note),
                api,
                places: Vec::new(),
            }
        });
        entry.places.push(place);
    }

    /// What was found, what is used most first.
    fn finish(self) -> Vec<Use> {
        let mut found: Vec<Use> = self.found.into_values().collect();
        for one in &mut found {
            one.places.sort();
        }
        found.sort_by(|a, b| b.places.len().cmp(&a.places.len()).then(a.api.cmp(&b.api)));
        found
    }

    /// Reads a file.
    fn php(&mut self, file: &PhpFile) {
        self.variables.clear();
        self.block(&file.statements);
        for function in &file.functions {
            self.function(function);
        }
        for class in &file.classes {
            for parent in class.extends.iter().chain(&class.implements).chain(&class.traits) {
                self.class(parent, class.span.line);
            }
            for method in &class.methods {
                self.function(method);
            }
        }
    }

    /// Reads a function.
    fn function(&mut self, function: &Function) {
        self.variables.clear();
        for parameter in &function.parameters {
            if let Some(ty) = &parameter.ty {
                self.variables.insert(
                    parameter.name.clone(),
                    ty.trim_start_matches(['?', '\\']).to_owned(),
                );
            }
            if let Some(default) = &parameter.default {
                self.expression(default);
            }
        }
        if let Some(body) = &function.body {
            self.block(body);
        }
    }

    /// Reads a block.
    fn block(&mut self, block: &Block) {
        let mut found: Vec<&Expr> = Vec::new();
        expressions(block, &mut |e| found.push(e));
        for expression in found {
            self.one(expression);
        }
    }

    /// Reads an expression with those inside it.
    fn expression(&mut self, expression: &Expr) {
        let mut found: Vec<&Expr> = Vec::new();
        expressions_of(expression, &mut |e| found.push(e));
        for expression in found {
            self.one(expression);
        }
    }

    /// Reads one expression, without those inside it.
    fn one(&mut self, expression: &Expr) {
        let line = expression.span.line;
        match &expression.kind {
            ExprKind::Assign(target, None, value) => {
                if let ExprKind::Var(name) = &target.kind {
                    let class = match &value.kind {
                        ExprKind::New(class, _) | ExprKind::StaticCall(class, _, _) => Some(class.clone()),
                        _ => None,
                    };
                    match class {
                        Some(class) => self.variables.insert(name.clone(), class),
                        None => self.variables.remove(name),
                    };
                }
            }
            ExprKind::Call(name, _) => {
                let short = name.rsplit('\\').next().unwrap_or(name);
                if self.functions.contains(&short.to_ascii_lowercase()) {
                    return;
                }
                if self.table.is_php_function(short) {
                    self.php_calls += 1;
                } else {
                    self.add(format!("{short}()"), line, |table, api| table.find(api).cloned());
                }
            }
            ExprKind::MethodCall(object, method, _) => self.method(object, method, line),
            ExprKind::StaticCall(class, method, _) => {
                if self.is_platform_class(class) {
                    let class = class.clone();
                    self.add(format!("{class}::{method}()"), line, |table, _| {
                        table.method(&class, method).cloned()
                    });
                }
            }
            ExprKind::New(class, _) | ExprKind::ClassConst(class, _) | ExprKind::StaticProperty(class, _) => {
                self.class(class, line);
            }
            ExprKind::Property(object, _) => {
                if let ExprKind::Var(name) = &object.kind
                    && matches!(name.as_str(), "CFG" | "SESSION")
                {
                    self.add(format!("${name}"), line, |table, api| table.find(api).cloned());
                }
            }
            _ => {}
        }
    }

    /// Notes the call of a method of a global or of a variable whose class is known.
    fn method(&mut self, object: &Expr, method: &str, line: usize) {
        let ExprKind::Var(name) = &object.kind else {
            if let ExprKind::Property(owner, property) = &object.kind
                && let ExprKind::Var(owner) = &owner.kind
                && GLOBALS.contains(&owner.as_str())
            {
                let class = format!("${owner}->{property}");
                self.add(format!("{class}->{method}()"), line, |table, _| {
                    table.method(&class, method).cloned()
                });
            }
            return;
        };
        if GLOBALS.contains(&name.as_str()) {
            let class = format!("${name}");
            self.add(format!("{class}->{method}()"), line, |table, _| {
                table.method(&class, method).cloned()
            });
        } else if let Some(class) = self.variables.get(name).cloned()
            && self.is_platform_class(&class)
            && !class.contains('|')
        {
            self.add(format!("{class}::{method}()"), line, |table, _| {
                table.method(&class, method).cloned()
            });
        }
    }

    /// Notes the use of a class.
    fn class(&mut self, class: &str, line: usize) {
        if self.is_platform_class(class) {
            self.add(class.to_owned(), line, |table, api| table.find(api).cloned());
        }
    }

    /// Whether a class is neither of the plugin, nor of PHP, nor one of the words for the class itself.
    fn is_platform_class(&self, class: &str) -> bool {
        let lower = class.to_ascii_lowercase();
        let own = matches!(
            lower.as_str(),
            "self"
                | "static"
                | "parent"
                | ""
                | "int"
                | "string"
                | "bool"
                | "array"
                | "float"
                | "mixed"
                | "object"
                | "callable"
                | "iterable"
        );
        !own && !self.classes.contains(&lower) && !self.table.is_php_class(&lower)
    }
}
