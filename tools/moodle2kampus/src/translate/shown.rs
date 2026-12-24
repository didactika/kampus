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
use crate::model::{ColumnKind, Grade, Note, Setting, SettingKind, Shown, Table, name};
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

/// The settings that are the dates of a course module, by the name the core reads them.
const DATES: &[&str] = &["opens_at", "due_at", "cutoff_at", "closes_at"];

/// The settings that are its limits, whole numbers of which 0 is none.
const LIMITS: &[&str] = &["time_limit_seconds", "attempts"];

/// The highest grade a course module may ask for.
const HIGHEST: i64 = 1_000;

/// Reads what the type of the plugin shows.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts, tables: &[Table]) -> Option<Shown> {
    let plugin = &context.analysis.plugin;
    match plugin.kind.target.kind {
        "widget" => Some(widget(context, texts)),
        "activity" => Some(activity(context, texts, tables)),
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
                grade: None,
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
        grade: None,
    }
}

/// What an activity supports and what each course module of it keeps.
fn activity(context: &mut Context<'_>, texts: &mut Texts, tables: &[Table]) -> Shown {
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
    let graded = has("FEATURE_GRADE_HAS_GRADE");
    let mut features = vec!["COPY"];
    for (feature, name) in [
        ("FEATURE_GRADE_HAS_GRADE", "GRADING"),
        ("FEATURE_GROUPS", "GROUPS"),
        ("FEATURE_NO_VIEW_LINK", "INLINE"),
    ] {
        if has(feature) {
            features.push(name);
        }
    }
    let row = tables.iter().find(|t| t.source == plugin.name);
    let introduced = row.is_some_and(|t| t.columns.iter().any(|c| c.source == "intro"));
    let whole = row.is_some_and(|t| {
        t.columns
            .iter()
            .any(|c| c.source == "grade" && matches!(c.kind, ColumnKind::Integer { .. }))
    });
    if has("FEATURE_COMPLETION_HAS_RULES") {
        context.notes.push(Note::to_do(
            "lib.php",
            0,
            "It has rules of completion of its own: declare them as rules of progress, and tell `progress` when a person meets \
             them.",
        ));
    }
    let class = format!("{}_mod_form", plugin.component);
    let mut fields = context
        .method(&class, "definition")
        .map_or_default(|(path, form)| fields(context, texts, path, form, None));
    fields.iter_mut().for_each(of_the_contract);
    if introduced {
        let kind = SettingKind::Content { max: 100_000 };
        fields.insert(0, added(texts, "intro", "introduction", "Introduction", kind));
    }
    let limited = |f: &Setting| DATES.contains(&f.name.as_str()) || LIMITS.contains(&f.name.as_str());
    if does && fields.iter().any(limited) {
        features.push("EXCEPTIONS");
    }
    Shown {
        pages: Vec::new(),
        single: false,
        does,
        features,
        grade: graded.then(|| grade(texts, &mut fields, whole)),
        fields,
    }
}

/// A setting its form has without saying it.
fn added(texts: &mut Texts, source: &str, name: &str, summary: &str, kind: SettingKind) -> Setting {
    texts.make(&format!("setting.{name}"), summary);
    Setting {
        source: source.to_owned(),
        name: name.to_owned(),
        group: String::new(),
        summary: summary.to_owned(),
        kind,
    }
}

/// Gives the dates and the limits of a course module the names and the kinds the core reads them by, and another name to
/// what is called as one of them and is not.
fn of_the_contract(field: &mut Setting) {
    if field.name == "max_attempts" && limit(&field.kind).is_some() {
        "attempts".clone_into(&mut field.name);
    }
    let name = field.name.as_str();
    if LIMITS.contains(&name) {
        match limit(&field.kind) {
            Some(kind) => field.kind = kind,
            None => field.name.push_str("_value"),
        }
    } else if DATES.contains(&name) && field.kind != SettingKind::Instant {
        field.name.push_str("_value");
    }
}

/// A limit as a whole number from 0; none for what is not one.
fn limit(kind: &SettingKind) -> Option<SettingKind> {
    match kind {
        SettingKind::Integer { min: 0, .. } => Some(kind.clone()),
        SettingKind::Choice { options, default } => {
            let numbers: Option<Vec<i64>> = options.iter().map(|o| o.parse().ok()).collect();
            Some(SettingKind::Integer {
                min: 0,
                max: numbers?.into_iter().max()?,
                default: default.parse().ok()?,
            })
        }
        _ => None,
    }
}

/// The grade of an activity, with its two settings: those the form has, or new ones.
fn grade(texts: &mut Texts, fields: &mut Vec<Setting>, whole: bool) -> Grade {
    let mut named = |source: &str, name: &str, summary: &str, whole: bool, default: i64| {
        let is_number = |kind: &SettingKind| {
            matches!(
                kind,
                SettingKind::Integer { min: 0, .. } | SettingKind::Decimal { min: 0, .. }
            )
        };
        if fields.iter().any(|f| f.name == name && is_number(&f.kind)) {
            return name.to_owned();
        }
        for field in fields.iter_mut().filter(|f| f.name == name) {
            field.name.push_str("_value");
        }
        let (min, max) = (0, HIGHEST);
        let kind = if whole {
            SettingKind::Integer { min, max, default }
        } else {
            SettingKind::Decimal { min, max, default }
        };
        fields.push(added(texts, source, name, summary, kind));
        name.to_owned()
    };
    Grade {
        max: named("grade", "grade", "Highest grade", whole, 100),
        pass: named("gradepass", "grade_pass", "Grade to pass", false, 0),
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
    /// The elements that take a number with decimals.
    decimal: Vec<String>,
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
                "setType" if text(1).is_some_and(|t| t.show() == "PARAM_FLOAT") => {
                    form.decimal.extend(text(0).map(|t| t.show()));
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
        decimal,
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
            "header" | "static" | "html" | "hidden" | "submit" | "button" | "modgrade"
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
            "text" | "float" if element == "float" || decimal.contains(&source) => {
                Some(SettingKind::Decimal {
                    min: 0,
                    max: 1_000_000,
                    default: default.int().unwrap_or(0),
                })
            }
            "duration" => Some(SettingKind::Integer {
                min: 0,
                max: 31_536_000,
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
            "editor" if prefix.is_none() => Some(SettingKind::Content { max: 100_000 }),
            "editor" => Some(SettingKind::RichText { max: 50_000 }),
            "date_time_selector" | "date_selector" => Some(SettingKind::Instant),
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
