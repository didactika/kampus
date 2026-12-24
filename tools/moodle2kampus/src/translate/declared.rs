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

//! The lists a plugin declares in the files of its `db` folder, with the line of each entry.

use crate::php::{Block, Expr, ExprKind, PhpFile, Resolver, StmtKind, Value};

/// An entry of a list.
#[derive(Debug, Clone)]
pub(super) struct Entry {
    /// Its key.
    pub(super) key: String,
    /// Its value.
    pub(super) value: Value,
    /// Its line.
    pub(super) line: usize,
}

impl Entry {
    /// A text of the entry.
    pub(super) fn text(&self, name: &str) -> Option<&str> {
        self.value.get(name).and_then(Value::text)
    }
}

/// The entries of the list a file gives to a variable.
pub(super) fn entries(file: &PhpFile, variable: &str) -> Vec<Entry> {
    let mut resolver = Resolver::default();
    resolver.follow(&file.statements);
    let mut lines = Vec::new();
    places(&file.statements, variable, &resolver, &mut lines);
    resolver
        .variables
        .get(variable)
        .map_or_default(|list| list.items().to_vec())
        .into_iter()
        .map(|(key, value)| {
            let line = lines.iter().find(|(k, _)| *k == key).map_or(1, |(_, line)| *line);
            Entry { key, value, line }
        })
        .collect()
}

/// The line of each key a block gives to a variable.
fn places(block: &Block, variable: &str, resolver: &Resolver, lines: &mut Vec<(String, usize)>) {
    for statement in block {
        match &statement.kind {
            StmtKind::Expr(Expr {
                kind: ExprKind::Assign(target, _, value),
                ..
            }) => match (&target.kind, &value.kind) {
                (ExprKind::Var(name), ExprKind::Array(items)) if name == variable => {
                    for (position, item) in items.iter().enumerate() {
                        match &item.key {
                            Some(key) => lines.push((resolver.value(key).show(), key.span.line)),
                            None => lines.push((position.to_string(), item.value.span.line)),
                        }
                    }
                }
                (ExprKind::Index(base, Some(key)), _) if matches!(&base.kind, ExprKind::Var(n) if n == variable) =>
                {
                    lines.push((resolver.value(key).show(), target.span.line));
                }
                _ => {}
            },
            StmtKind::If(choice) => {
                for (_, inside) in &choice.branches {
                    places(inside, variable, resolver, lines);
                }
            }
            StmtKind::Block(inside) => places(inside, variable, resolver, lines),
            _ => {}
        }
    }
}

/// The names in a value that joins them with `|` or `+`, or in a list.
pub(super) fn flags(value: &Value) -> Vec<String> {
    match value {
        Value::List(items) => items.iter().flat_map(|(_, v)| flags(v)).collect(),
        Value::Code(text) | Value::Text(text) => text
            .split(['|', '+'])
            .map(|part| part.trim().trim_matches(['(', ')']).to_owned())
            .filter(|part| !part.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}
