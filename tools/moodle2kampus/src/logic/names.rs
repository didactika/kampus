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

//! The names a plugin gives to things that have another one in Kampus, and its constants outside classes.

use super::value::Fixed;
use super::{Program, known};
use crate::php::{Block, Expr, ExprKind, PhpFile, Resolver, Stmt, StmtKind, expressions};

/// The constants a file gives a value to outside a class; none for the value of one that depends on something, or that a
/// page gives, which holds while that page is asked for and not in the rest of the plugin.
pub(super) fn constants(file: &PhpFile) -> Vec<(String, Option<Fixed>)> {
    let mut resolver = Resolver::default();
    resolver.follow(&file.statements);
    let is_page = is_page(&file.statements);
    let mut found: Vec<(String, Option<Fixed>)> = resolver
        .constants
        .iter()
        .map(|(name, value)| {
            let is_plain = !is_page && file.statements.iter().any(|s| gives(s, name));
            (name.clone(), known(value).filter(|_| is_plain))
        })
        .collect();
    expressions(&file.statements, &mut |e| {
        if let Some(name) = defined(e)
            && !found.iter().any(|(given, _)| given == name)
        {
            found.push((name.to_owned(), None));
        }
    });
    found
}

/// Whether some statements are those of a page or of a command: they bring the platform.
fn is_page(block: &Block) -> bool {
    let mut brings = false;
    expressions(block, &mut |e| {
        brings |= matches!(&e.kind, ExprKind::Text(text) if text.ends_with("config.php"));
    });
    brings
}

/// The constant an expression gives a value to.
fn defined(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Call(name, arguments) if name == "define" => match &arguments.first()?.value.kind {
            ExprKind::Text(constant) => Some(constant),
            _ => None,
        },
        _ => None,
    }
}

/// Whether a statement gives a constant its value whatever happens, or only when it has none yet.
fn gives(statement: &Stmt, name: &str) -> bool {
    match &statement.kind {
        StmtKind::Expr(e) => defined(e) == Some(name),
        StmtKind::Const(constants) => constants.iter().any(|(constant, _)| constant == name),
        StmtKind::If(choice) => match choice.branches.as_slice() {
            [(condition, block)] => {
                let is_not_there = matches!(&condition.kind, ExprKind::Unary(operator, inner) if operator == "!"
                    && matches!(&inner.kind, ExprKind::Call(called, arguments) if called == "defined"
                        && matches!(arguments.first().map(|a| &a.value.kind), Some(ExprKind::Text(c)) if c == name)));
                is_not_there && block.iter().any(|s| gives(s, name))
            }
            _ => false,
        },
        _ => false,
    }
}

impl Program<'_> {
    /// A text as it is now: another one when it is the name of something that has a new name; why it is not known, when
    /// it is not.
    pub(super) fn renamed(&self, text: String) -> Result<String, &'static str> {
        let is_word =
            |word: &str| !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        let is_permission = |word: &str| {
            word.split_once('/').is_some_and(|(of, rest)| {
                is_word(of) && rest.split_once(':').is_some_and(|(plugin, _)| is_word(plugin))
            })
        };
        let of_plugin = |name: &str| format!("{}.{name}", self.component());
        if self.tables.iter().any(|table| table.source == text) {
            return Err("it gives the name of a table, which is another one now");
        }
        if self.is_own(&text) {
            return if text.contains('_') {
                Ok(self.component().to_owned())
            } else {
                Err("it gives the name of the plugin, which is another one now")
            };
        }
        let is_made_of = |component: &String| {
            text.strip_prefix(component.as_str())
                .and_then(|rest| rest.chars().next())
                .is_some_and(|c| !c.is_ascii_alphanumeric())
        };
        if text.contains(".php") {
            return Err("it gives the address of a page, which is another one now");
        }
        if self.components.iter().any(|c| c.contains('_') && is_made_of(c)) {
            return Err("it gives a name made of that of the plugin, which is another one now");
        }
        if is_permission(&text) {
            return self
                .model
                .permission_from(&text)
                .map(|permission| of_plugin(&permission.name))
                .ok_or("it gives the name of a permission of the platform, which is another one now");
        }
        if text.contains('\\') && text.trim_start_matches('\\').split('\\').all(is_word) {
            let class = text.trim_start_matches('\\');
            return self
                .model
                .events
                .iter()
                .find(|event| event.source.trim_start_matches('\\').eq_ignore_ascii_case(class))
                .map(|event| of_plugin(&event.name))
                .ok_or("it gives the name of a class, which is another thing now");
        }
        Ok(text)
    }
}
