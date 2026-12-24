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

//! What a widget, an activity or an outline shows: the pages it goes on, what it supports and what whoever places it
//! sets, from its class, its callbacks and its form.

use super::settings::{choice, label};
use super::{Context, texts::Texts};
use crate::model::{Note, Setting, SettingKind, Shown, name};
use crate::php::{Argument, ExprKind, Function, Resolver, StmtKind, Value, expressions};

/// The home, among the kinds of page.
const HOME: &str = "customise.dashboard";

/// The page of a course.
const COURSE: &str = "courses.course";

/// The fields every activity has, which are of its course module.
const OF_THE_CORE: &[&str] = &[
    "name",
    "intro",
    "introeditor",
    "showdescription",
    "visible",
    "cmidnumber",
    "groupmode",
    "groupingid",
    "completion",
    "completionexpected",
    "id",
    "instance",
    "course",
    "section",
    "module",
    "modulename",
    "add",
    "update",
    "return",
    "sr",
];

/// Reads what the type of the plugin shows.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts) -> Option<Shown> {
    let plugin = &context.analysis.plugin;
    match plugin.kind.target.kind {
        "widget" => Some(widget(context, texts)),
        "activity" => Some(activity(context, texts)),
        "outline" => {
            context.notes.push(Note::to_do(
                "lib.php",
                0,
                "An outline draws every section and activity from the content of the course it is given: draw it in \
                 `web/src`, from the view of now.",
            ));
            Some(Shown {
                pages: Vec::new(),
                single: false,
                does: false,
                features: Vec::new(),
                fields: Vec::new(),
            })
        }
        _ => None,
    }
}

/// The value a method answers, when it is fixed.
fn answer(context: &Context<'_>, class: &str, method: &str) -> Option<Value> {
    let (_, function) = context.method(class, method)?;
    function.body.as_ref()?.iter().find_map(|s| match &s.kind {
        StmtKind::Return(Some(answer)) => Some(Resolver::default().value(answer)),
        _ => None,
    })
}

/// What a widget shows.
fn widget(context: &mut Context<'_>, texts: &mut Texts) -> Shown {
    let class = context.analysis.plugin.component.clone();
    let mut pages = Vec::new();
    if let Some(formats) = answer(context, &class, "applicable_formats") {
        for (format, allowed) in formats.items() {
            if !allowed.truthy() {
                continue;
            }
            let page: &[&str] = match format.split('-').next().unwrap_or(format) {
                "all" => &[HOME, COURSE],
                "site" | "my" => &[HOME],
                "course" => &[COURSE],
                _ => &[],
            };
            if page.is_empty() {
                context.notes.push(Note::check(
                    &format!("{class}.php"),
                    0,
                    format!("It went on {format}, which holds no widgets."),
                ));
            }
            for page in page {
                if !pages.contains(page) {
                    pages.push(*page);
                }
            }
        }
    }
    if pages.is_empty() {
        pages = vec![HOME, COURSE];
    }
    let several = answer(context, &class, "instance_allow_multiple").is_some_and(|v| v.truthy());
    let fields = context
        .method(&format!("{class}_edit_form"), "specific_definition")
        .map_or_default(|(path, form)| fields(context, texts, path, form, Some("config_")));
    Shown {
        pages,
        single: !several,
        does: false,
        features: Vec::new(),
        fields,
    }
}

/// What an activity supports and what each course module of it keeps.
fn activity(context: &mut Context<'_>, texts: &mut Texts) -> Shown {
    let plugin = &context.analysis.plugin;
    let supported = context
        .parsed
        .php
        .get("lib.php")
        .and_then(|f| {
            f.functions
                .iter()
                .find(|f| f.name == format!("{}_supports", plugin.name))
        })
        .map_or_default(supports);
    let does = !supported
        .iter()
        .any(|(feature, value)| feature == "FEATURE_MOD_ARCHETYPE" && value.contains("RESOURCE"));
    let has = |feature: &str| supported.iter().any(|(f, v)| f == feature && v == "true");
    let mut features = vec!["copy"];
    if has("FEATURE_GRADE_HAS_GRADE") {
        features.push("grading");
    }
    if does && has("FEATURE_GROUPS") {
        features.push("exceptions");
    }
    if has("FEATURE_COMPLETION_HAS_RULES") {
        context.notes.push(Note::to_do(
            "lib.php",
            0,
            "It has rules of completion of its own: declare them as rules of progress, and tell `progress` when a person meets \
             them.",
        ));
    }
    let class = format!("{}_mod_form", plugin.component);
    let fields = context
        .method(&class, "definition")
        .map_or_default(|(path, form)| fields(context, texts, path, form, None));
    Shown {
        pages: Vec::new(),
        single: false,
        does,
        features,
        fields,
    }
}

/// What a function answers for each constant it compares with, as it is written.
fn supports(function: &Function) -> Vec<(String, String)> {
    let resolver = Resolver::default();
    let mut found = Vec::new();
    let Some(body) = &function.body else { return found };
    for statement in body {
        match &statement.kind {
            StmtKind::Switch(_, cases) => {
                let mut waiting: Vec<String> = Vec::new();
                for (case, block) in cases {
                    if let Some(case) = case {
                        waiting.push(resolver.value(case).show());
                    }
                    let answer = block.iter().find_map(|s| match &s.kind {
                        StmtKind::Return(Some(answer)) => Some(resolver.value(answer).show()),
                        _ => None,
                    });
                    if let Some(answer) = answer {
                        found.extend(waiting.drain(..).map(|c| (c, answer.clone())));
                    }
                }
            }
            StmtKind::Return(Some(answer)) => {
                if let ExprKind::Match(_, arms) = &answer.kind {
                    for (taken, value) in arms {
                        for case in taken {
                            found.push((resolver.value(case).show(), resolver.value(value).show()));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    found
}

/// What the function of a form adds to it.
#[derive(Default)]
struct Form<'f> {
    /// The arguments of each element, with their line.
    added: Vec<(&'f [Argument], usize)>,
    /// The elements that take a whole number.
    whole: Vec<String>,
    /// The values each element starts with.
    defaults: Vec<(String, Value)>,
}

impl<'f> Form<'f> {
    /// Reads the function.
    fn read(function: &'f Function) -> Self {
        let mut form = Self::default();
        let resolver = Resolver::default();
        let Some(body) = &function.body else { return form };
        expressions(body, &mut |e| {
            let ExprKind::MethodCall(_, method, arguments) = &e.kind else {
                return;
            };
            let text = |at: usize| arguments.get(at).map(|a| resolver.value(&a.value));
            match method.as_str() {
                "addElement" => form.added.push((arguments, e.span.line)),
                "setType" if text(1).is_some_and(|t| t.show() == "PARAM_INT") => {
                    form.whole.extend(text(0).map(|t| t.show()));
                }
                "setDefault" => {
                    if let (Some(name), Some(value)) = (text(0), text(1)) {
                        form.defaults.push((name.show(), value));
                    }
                }
                _ => {}
            }
        });
        form
    }
}

/// The fields of a form that are settings; with a prefix, only those that have it.
fn fields(
    context: &mut Context<'_>,
    texts: &mut Texts,
    path: &str,
    form: &Function,
    prefix: Option<&str>,
) -> Vec<Setting> {
    let resolver = Resolver::default();
    let Form {
        added,
        whole,
        defaults,
    } = Form::read(form);
    let mut found: Vec<Setting> = Vec::new();
    for (arguments, line) in added {
        let (Some(element), Some(source)) = (
            arguments.first().map(|a| resolver.value(&a.value).show()),
            arguments.get(1).map(|a| resolver.value(&a.value).show()),
        ) else {
            continue;
        };
        if matches!(
            element.as_str(),
            "header" | "static" | "html" | "hidden" | "submit" | "button"
        ) {
            continue;
        }
        let short = match prefix {
            Some(prefix) => match source.strip_prefix(prefix) {
                Some(short) => short.to_owned(),
                None => continue,
            },
            None if OF_THE_CORE.contains(&source.as_str()) => continue,
            None => source.clone(),
        };
        let code = name::column(&short);
        let default = defaults
            .iter()
            .find(|(n, _)| *n == source)
            .map_or(Value::Null, |(_, v)| v.clone());
        let kind = match element.as_str() {
            "checkbox" | "advcheckbox" | "selectyesno" => Some(SettingKind::Boolean {
                default: default.truthy() && !matches!(default, Value::Code(_)),
            }),
            "text" if whole.contains(&source) => Some(SettingKind::Integer {
                min: 0,
                max: 1_000_000,
                default: default.int().unwrap_or(0),
            }),
            "text" | "url" => Some(SettingKind::Text {
                max: 500,
                default: default.text().unwrap_or("").to_owned(),
            }),
            "textarea" => Some(SettingKind::Text {
                max: 10_000,
                default: default.text().unwrap_or("").to_owned(),
            }),
            "editor" => Some(SettingKind::RichText { max: 50_000 }),
            "date_time_selector" | "date_selector" => Some(SettingKind::Text {
                max: 40,
                default: String::new(),
            }),
            "select" => choice(
                context,
                texts,
                arguments.get(3).map(|a| &a.value),
                &code,
                &default.show(),
            ),
            _ => None,
        };
        let Some(kind) = kind else {
            context.notes.push(Note::to_do(
                path,
                line,
                format!(
                    "The field {short} ({element}) has no kind of setting of its own: declare it by hand."
                ),
            ));
            continue;
        };
        let summary = label(context, texts, arguments.get(2), &format!("setting.{code}"))
            .unwrap_or_else(|| name::sentence(&code.replace('_', " ")));
        texts.make(&format!("setting.{code}"), &summary);
        if !found.iter().any(|s| s.name == code) {
            found.push(Setting {
                source: short,
                name: code,
                group: String::new(),
                summary,
                kind,
            });
        }
    }
    found
}
