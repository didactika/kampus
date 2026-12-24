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

//! The functions and the classes of a plugin.

use serde::Serialize;

use super::{FileReport, Parsed, Plugin, Role};
use crate::php::{ClassDecl, ClassKind, Function, Span};

/// A function, or a method of a class.
#[derive(Debug, Clone, Serialize)]
pub struct FunctionSymbol {
    /// Its name.
    pub name: String,
    /// Its file.
    pub file: String,
    /// Its first line.
    pub line: usize,
    /// How many lines it takes.
    pub lines: usize,
    /// Its parameters.
    pub parameters: Vec<String>,
    /// What the platform calls it for, when it does: the name without the prefix of the plugin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,
}

/// A class, an interface, a trait or an enumeration.
#[derive(Debug, Clone, Serialize)]
pub struct ClassSymbol {
    /// Its whole name.
    pub name: String,
    /// What it is.
    pub kind: ClassKind,
    /// Its file.
    pub file: String,
    /// Its first line.
    pub line: usize,
    /// The class it extends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    /// The interfaces it implements.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub implements: Vec<String>,
    /// Its methods.
    pub methods: Vec<FunctionSymbol>,
}

/// Reads the functions and the classes of every file that is code of the plugin.
pub(super) fn read(
    parsed: &Parsed,
    plugin: &Plugin,
    files: &[FileReport],
) -> (Vec<FunctionSymbol>, Vec<ClassSymbol>) {
    let prefixes = plugin.function_prefixes();
    let mut functions = Vec::new();
    let mut classes = Vec::new();
    for file in files {
        if matches!(file.role, Role::Vendored | Role::Test) {
            continue;
        }
        let Some(php) = parsed.php.get(&file.path) else {
            continue;
        };
        let text = parsed.source.text(&file.path).unwrap_or_default();
        for function in &php.functions {
            let mut symbol = function_symbol(function, &file.path, &text);
            if file.path == "lib.php" {
                symbol.callback = prefixes
                    .iter()
                    .find_map(|p| function.name.strip_prefix(p.as_str()))
                    .filter(|name| is_callback(name))
                    .map(ToOwned::to_owned);
            }
            functions.push(symbol);
        }
        for class in &php.classes {
            classes.push(class_symbol(class, &file.path, &text));
        }
    }
    (functions, classes)
}

/// The names, or their beginnings with `*`, of the functions the platform looks for in a plugin.
const CALLBACKS: &[&str] = &[
    "add_instance",
    "update_instance",
    "delete_instance",
    "supports",
    "get_coursemodule_info",
    "cm_info_*",
    "pluginfile",
    "get_file_areas",
    "get_file_info",
    "extend_navigation*",
    "extend_settings_navigation",
    "myprofile_navigation",
    "before_*",
    "after_*",
    "standard_*",
    "render_navbar_output",
    "grade_item_*",
    "update_grades",
    "reset_*",
    "get_completion_*",
    "core_calendar_*",
    "get_fontawesome_icon_map",
    "output_fragment_*",
    "inplace_editable",
    "user_preferences",
    "page_type_list",
    "get_view_actions",
    "get_post_actions",
    "user_outline",
    "user_complete",
    "scale_used*",
    "pre_*",
    "check_updates_since",
    "coursemodule_*",
    "cron",
];

/// Whether the platform looks for a function of this name in a plugin.
fn is_callback(name: &str) -> bool {
    CALLBACKS.iter().any(|known| {
        known
            .strip_suffix('*')
            .map_or(*known == name, |start| name.starts_with(start))
    })
}

/// How many lines a piece of code takes.
fn lines(span: Span, text: &str) -> usize {
    text.get(span.start..span.end)
        .map_or(1, |t| t.lines().count().max(1))
}

/// A function, as the analysis tells it.
fn function_symbol(function: &Function, file: &str, text: &str) -> FunctionSymbol {
    FunctionSymbol {
        name: function.name.clone(),
        file: file.to_owned(),
        line: function.span.line,
        lines: lines(function.span, text),
        parameters: function.parameters.iter().map(|p| p.name.clone()).collect(),
        callback: None,
    }
}

/// A class, as the analysis tells it.
fn class_symbol(class: &ClassDecl, file: &str, text: &str) -> ClassSymbol {
    ClassSymbol {
        name: class.full_name.clone(),
        kind: class.kind,
        file: file.to_owned(),
        line: class.span.line,
        extends: class.extends.clone(),
        implements: class.implements.clone(),
        methods: class
            .methods
            .iter()
            .map(|m| function_symbol(m, file, text))
            .collect(),
    }
}
