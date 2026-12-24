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

//! From the settings of administration to declared settings: their kind, their default, their group and their texts.

use super::{Context, asked_text, texts::Texts};
use crate::model::{Note, Setting, SettingKind, name};
use crate::php::{Argument, Expr, ExprKind, Resolver, Value, expressions};

/// The file of the settings.
const FILE: &str = "settings.php";

/// The longest text a setting takes unless it says it.
const TEXT: usize = 500;

/// The longest text of several lines.
const AREA: usize = 10_000;

/// The largest number a setting takes unless it says it.
const LARGEST: i64 = 1_000_000;

/// What a class of setting becomes.
enum Class {
    /// A heading: the settings after it are a group.
    Heading,
    /// A setting whose value is on or off.
    Boolean,
    /// A setting with a list of options.
    Choice,
    /// A setting of one line.
    Line,
    /// A setting of several lines.
    Area,
    /// A setting with format.
    Rich,
    /// A length of time, in seconds.
    Duration,
    /// Something with no kind of its own, and why.
    Other(&'static str),
    /// Not a setting.
    Page,
}

/// What the class of a setting is.
fn class(name: &str) -> Class {
    match name {
        "admin_setting_heading" | "admin_setting_description" => Class::Heading,
        "admin_setting_configcheckbox" => Class::Boolean,
        "admin_setting_configselect" | "admin_setting_configselect_with_advanced" => Class::Choice,
        "admin_setting_configtext"
        | "admin_setting_configtext_with_maxlength"
        | "admin_setting_configcolourpicker" => Class::Line,
        "admin_setting_configtextarea" => Class::Area,
        "admin_setting_confightmleditor" => Class::Rich,
        "admin_setting_configduration" => Class::Duration,
        "admin_setting_configpasswordunmask" | "admin_setting_encryptedpassword" => Class::Other(
            "is a secret, and settings are not encrypted: give it to the process in its environment, or keep it with \
             `kampus_common::crypto`",
        ),
        "admin_setting_configstoredfile" => Class::Other(
            "holds a file: keep it in a file area of the plugin, or in the appearance of the campus",
        ),
        "admin_setting_configmultiselect" | "admin_setting_configmulticheckbox" => {
            Class::Other("holds several options: declare one setting of yes or no for each")
        }
        _ if name.starts_with("admin_settingpage")
            || name.starts_with("admin_external")
            || name.starts_with("admin_category") =>
        {
            Class::Page
        }
        _ if name.starts_with("admin_setting") => {
            Class::Other("is of a kind of its own: choose among yes or no, options, a number and a text")
        }
        _ => Class::Page,
    }
}

/// Reads the settings of administration.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts) -> Vec<Setting> {
    let Some(file) = context.parsed.php.get(FILE) else {
        return Vec::new();
    };
    let mut made: Vec<(&str, &[Argument], usize)> = Vec::new();
    expressions(&file.statements, &mut |e| {
        if let ExprKind::New(class, arguments) = &e.kind {
            made.push((class.trim_start_matches('\\'), arguments, e.span.line));
        }
    });
    let mut resolver = Resolver::default();
    resolver.follow(&file.statements);
    let mut found: Vec<Setting> = Vec::new();
    let mut group = "general".to_owned();
    for (class_name, arguments, line) in made {
        let kind = class(class_name);
        if matches!(kind, Class::Page) {
            if class_name.starts_with("admin_external") {
                context.notes.push(Note::to_do(
                    FILE,
                    line,
                    "It adds a page to the administration: draw it among the pages of the web client, with the permission it \
                     asks for.",
                ));
            }
            continue;
        }
        let Some(Value::Text(whole)) = arguments.first().map(|a| resolver.value(&a.value)) else {
            context.notes.push(Note::to_do(
                FILE,
                line,
                "This setting has a name that is known only when the code runs: declare it by hand.",
            ));
            continue;
        };
        let short = whole.rsplit('/').next().unwrap_or(&whole);
        let short = short
            .strip_prefix(&format!("{}_", context.analysis.plugin.component))
            .unwrap_or(short)
            .to_owned();
        let code = name::snake(&short);
        if matches!(kind, Class::Heading) {
            let title = label(context, texts, arguments.get(1), &format!("group.{code}"));
            if title.is_some() {
                group = code;
            }
            continue;
        }
        let default = arguments.get(3).map_or(Value::Null, |a| resolver.value(&a.value));
        let Some(kind) = declared(context, texts, &kind, &code, &default, arguments, line) else {
            continue;
        };
        let summary = label(context, texts, arguments.get(1), &format!("setting.{code}"))
            .unwrap_or_else(|| name::sentence(&code.replace('_', " ")));
        texts.make(&format!("setting.{code}"), &summary);
        label(context, texts, arguments.get(2), &format!("setting.{code}.hint"));
        if group == "general" {
            texts.make("group.general", "General");
        }
        if found.iter().any(|s| s.name == code) {
            continue;
        }
        found.push(Setting {
            source: short,
            name: code,
            group: group.clone(),
            summary,
            kind,
        });
    }
    if !found.is_empty() {
        context.notes.push(Note::check(
            FILE,
            0,
            "The settings are set for the platform and for each campus; add a level to a setting when a category or a course \
             may have its own value.",
        ));
    }
    found
}

/// Names the text of an argument, and answers it in English.
pub(super) fn label(
    context: &Context<'_>,
    texts: &mut Texts,
    argument: Option<&Argument>,
    now: &str,
) -> Option<String> {
    let expression = &argument?.value;
    if let Some((key, component)) = asked_text(expression) {
        if context.is_own(&component) {
            let text = texts.english(&key)?;
            texts.name(&key, now, &text);
            return Some(text);
        }
        let text = name::sentence(&key.replace('_', " "));
        texts.make(now, &text);
        return Some(text);
    }
    match &expression.kind {
        ExprKind::Text(text) if !text.trim().is_empty() => {
            texts.make(now, text);
            Some(text.clone())
        }
        _ => None,
    }
}

/// The kind of a setting; none when it is left for a person.
fn declared(
    context: &mut Context<'_>,
    texts: &mut Texts,
    class: &Class,
    code: &str,
    default: &Value,
    arguments: &[Argument],
    line: usize,
) -> Option<SettingKind> {
    let unknown = matches!(default, Value::Code(_));
    if unknown {
        context.notes.push(Note::check(
            FILE,
            line,
            format!("The default of {code} is {}: choose it.", default.show()),
        ));
    }
    match class {
        Class::Boolean => Some(SettingKind::Boolean {
            default: !unknown && default.truthy(),
        }),
        Class::Rich => Some(SettingKind::RichText { max: AREA }),
        Class::Area => Some(SettingKind::Text {
            max: AREA,
            default: if unknown { String::new() } else { default.show() },
        }),
        Class::Duration => {
            context.notes.push(Note::check(
                FILE,
                line,
                format!("{code} is a number of seconds; say it in its hint, or keep it in days."),
            ));
            Some(SettingKind::Integer {
                min: 0,
                max: 366 * 86_400,
                default: default.int().unwrap_or(0),
            })
        }
        Class::Line => {
            let whole = arguments
                .get(4)
                .map(|a| Resolver::default().value(&a.value).show())
                .is_some_and(|ty| matches!(ty.as_str(), "PARAM_INT" | "PARAM_INTEGER"));
            if whole {
                let default = default.int().unwrap_or(0);
                Some(SettingKind::Integer {
                    min: 0.min(default),
                    max: LARGEST.max(default),
                    default,
                })
            } else {
                Some(SettingKind::Text {
                    max: TEXT,
                    default: if unknown { String::new() } else { default.show() },
                })
            }
        }
        Class::Choice => {
            let options = arguments.get(4).map(|a| &a.value);
            let kind = choice(context, texts, options, code, &default.show());
            if kind.is_none() {
                context.notes.push(Note::to_do(
                    FILE,
                    line,
                    format!("The options of {code} are known only when the code runs: declare the setting with those it has."),
                ));
            }
            kind
        }
        Class::Other(why) => {
            context
                .notes
                .push(Note::to_do(FILE, line, format!("The setting {code} {why}.")));
            texts.forget(code);
            None
        }
        Class::Heading | Class::Page => None,
    }
}

/// A list of options with their texts; none when it is not fixed.
pub(super) fn choice(
    context: &Context<'_>,
    texts: &mut Texts,
    options: Option<&Expr>,
    code: &str,
    default: &str,
) -> Option<SettingKind> {
    let ExprKind::Array(items) = &options?.kind else {
        return None;
    };
    let resolver = Resolver::default();
    let mut found: Vec<String> = Vec::new();
    for (position, item) in items.iter().enumerate() {
        let key = match &item.key {
            Some(key) => match resolver.value(key) {
                Value::Code(_) => return None,
                key => key.show(),
            },
            None => position.to_string(),
        };
        let option = if key.is_empty() {
            "none".to_owned()
        } else if key.bytes().all(|b| b.is_ascii_digit()) {
            key.clone()
        } else {
            name::snake(&key)
        };
        let argument = Argument {
            name: None,
            value: item.value.clone(),
            spread: false,
        };
        let now = format!("choice.{code}.{option}");
        if label(context, texts, Some(&argument), &now).is_none() {
            texts.make(&now, &name::sentence(&key));
        }
        found.push(option);
    }
    let default = if default.is_empty() {
        "none".to_owned()
    } else if default.bytes().all(|b| b.is_ascii_digit()) {
        default.to_owned()
    } else {
        name::snake(default)
    };
    let default = if found.contains(&default) {
        default
    } else {
        found.first()?.clone()
    };
    Some(SettingKind::Choice {
        options: found,
        default,
    })
}
