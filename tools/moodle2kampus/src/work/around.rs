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

//! What is around a function of the plugin, which whoever writes it would have to look for: the constants and the
//! properties it uses, who calls it, and the names of now of the texts, permissions, settings, events and views it names.

use std::collections::{BTreeMap, BTreeSet};

use super::offered::words;
use super::{Named, Original};
use crate::analysis::Parsed;
use crate::model::{Element, Model, SettingKind};
use crate::php::{Block, ClassDecl, Expr, ExprKind, Function, Part, expressions};
use crate::write::text::constant;

/// The longest declaration, in lines.
const LONGEST: usize = 40;

/// How far what a function calls is followed.
const DEEP: usize = 2;

/// How many places that call a function are told.
const PLACES: usize = 8;

/// How many names of one kind are told.
const NAMES: usize = 30;

/// A function of the plugin with its class.
#[derive(Debug, Clone, Copy)]
pub(super) struct Inside<'p> {
    /// Its class.
    pub(super) class: Option<&'p ClassDecl>,
    /// Itself.
    pub(super) function: &'p Function,
}

impl<'p> Inside<'p> {
    /// The function that starts at a line of a file.
    pub(super) fn find(parsed: &'p Parsed, file: &str, line: usize) -> Option<Self> {
        let php = parsed.php.get(file)?;
        let of = |class, functions: &'p [Function]| {
            functions
                .iter()
                .find(|f| f.span.line == line)
                .map(|function| Self { class, function })
        };
        of(None, &php.functions).or_else(|| {
            php.classes
                .iter()
                .find_map(|class| of(Some(class), &class.methods))
        })
    }
}

/// A call of some code of the plugin.
#[derive(Debug)]
struct Asked<'p> {
    /// Its file.
    path: &'p str,
    /// Its line.
    line: usize,
    /// The function it is in, or the file.
    from: String,
}

/// The code of a plugin, read once for all its packages.
#[derive(Debug)]
pub(super) struct Code<'p> {
    /// Its files as they were read.
    parsed: &'p Parsed,
    /// The text of each file.
    texts: BTreeMap<&'p str, String>,
    /// The calls of what is not a test, by the name in lower case and whether it is a method.
    calls: BTreeMap<(String, bool), Vec<Asked<'p>>>,
    /// The files that give a value to each constant outside a class.
    constants: BTreeMap<String, Vec<&'p str>>,
}

impl<'p> Code<'p> {
    /// Reads the code of a plugin.
    pub(super) fn read(parsed: &'p Parsed) -> Self {
        let text = |path: &'p String| (path.as_str(), parsed.source.text(path).unwrap_or_default());
        let texts: BTreeMap<&str, String> = parsed.php.keys().map(text).collect();
        let mut constants: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for (path, text) in &texts {
            for name in text.lines().filter_map(|line| given(line.trim_start())) {
                let files = constants.entry(name.to_owned()).or_default();
                if files.last() != Some(path) {
                    files.push(path);
                }
            }
        }
        Self {
            parsed,
            texts,
            calls: every_call(parsed),
            constants,
        }
    }

    /// The text of a file; empty when it is not one.
    pub(super) fn text(&self, path: &str) -> &str {
        self.texts.get(path).map_or("", String::as_str)
    }
}

/// The calls of the code of a plugin, without its tests.
fn every_call(parsed: &Parsed) -> BTreeMap<(String, bool), Vec<Asked<'_>>> {
    let mut found: BTreeMap<(String, bool), Vec<Asked<'_>>> = BTreeMap::new();
    for (path, file) in &parsed.php {
        if path.starts_with("tests/") || path.contains("/tests/") {
            continue;
        }
        let mut look = |block: &Block, from: &str| {
            expressions(block, &mut |e| {
                if let Some((name, is_method)) = call(e) {
                    let calls = found.entry((name.to_ascii_lowercase(), is_method)).or_default();
                    calls.push(Asked {
                        path,
                        line: e.span.line,
                        from: from.to_owned(),
                    });
                }
            });
        };
        look(&file.statements, path);
        for function in &file.functions {
            look(function.body.as_ref().unwrap_or(&Block::new()), &function.name);
        }
        for class in &file.classes {
            for method in &class.methods {
                let name = format!("{}::{}", class.full_name, method.name);
                look(method.body.as_ref().unwrap_or(&Block::new()), &name);
            }
        }
    }
    found
}

/// The last part of the name of a class.
fn short(class: &str) -> &str {
    class.rsplit('\\').next().unwrap_or(class)
}

/// The classes of the plugin with their files.
fn classes(parsed: &Parsed) -> impl Iterator<Item = (&str, &ClassDecl)> {
    parsed
        .php
        .iter()
        .flat_map(|(path, file)| file.classes.iter().map(move |class| (path.as_str(), class)))
}

/// A class and those it extends, with their files.
fn above<'p>(parsed: &'p Parsed, of: Option<&'p ClassDecl>) -> Vec<(&'p str, &'p ClassDecl)> {
    let mut found: Vec<(&str, &ClassDecl)> = Vec::new();
    let mut next = of.map(|class| class.full_name.clone());
    while let Some(name) = next.take().filter(|_| found.len() < 8) {
        if let Some(class) = classes(parsed).find(|(_, c)| c.full_name == name) {
            next.clone_from(&class.1.extends);
            found.push(class);
        }
    }
    found
}

/// The lines of a declaration that starts where a line says so, with what is said over it.
fn declared(text: &str, first: usize, starts: impl Fn(&str) -> bool) -> Option<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let at = (first..lines.len()).find(|&at| starts(lines[at].trim_start()))?;
    let end = (at..lines.len()).find(|&end| lines[end].trim_end().ends_with(';'))?;
    let mut from = at;
    if at > 0 && lines[at - 1].trim_end().ends_with("*/") {
        from = (0..at)
            .rev()
            .find(|&up| lines[up].trim_start().starts_with("/*"))?;
    }
    (end - from < LONGEST).then(|| (at + 1, lines[from..=end].join("\n")))
}

/// Whether a line declares something with a name, before what it is worth.
fn names(line: &str, name: &str) -> bool {
    let before = line.split(['=', ';']).next().unwrap_or_default();
    before.split_whitespace().next_back() == Some(name)
}

/// What a constant or a property is, in the class that declares it.
fn member(code: &Code<'_>, places: &[(&str, &ClassDecl)], name: &str, is_constant: bool) -> Option<Original> {
    let (path, class) = places.iter().find(|(_, class)| {
        if is_constant {
            class.constants.iter().any(|c| c.name == name)
        } else {
            class.properties.iter().any(|p| p.name == name)
        }
    })?;
    let written = if is_constant {
        name.to_owned()
    } else {
        format!("${name}")
    };
    let (line, text) = declared(code.text(path), class.span.line.saturating_sub(1), |line| {
        names(line, &written) && line.contains("const ") == is_constant
    })?;
    Some(Original {
        name: format!("{}::{written}", class.full_name),
        file: (*path).to_owned(),
        line,
        text,
    })
}

/// The constant a line gives a value to.
fn given(line: &str) -> Option<&str> {
    if let Some(rest) = line.strip_prefix("define(") {
        return words(rest).next();
    }
    let before = line.strip_prefix("const ")?.split(['=', ';']).next()?;
    before.split_whitespace().next_back()
}

/// The constant a file of the plugin gives a value to outside a class.
fn defined(code: &Code<'_>, name: &str) -> Option<Original> {
    code.constants.get(name)?.iter().find_map(|path| {
        let (line, text) = declared(code.text(path), 0, |line| given(line) == Some(name))?;
        Some(Original {
            name: name.to_owned(),
            file: (*path).to_owned(),
            line,
            text,
        })
    })
}

/// The constants, the properties and the constructor a function relies on.
pub(super) fn relied_on(code: &Code<'_>, inside: Inside<'_>) -> Vec<Original> {
    let parsed = code.parsed;
    let own = above(parsed, inside.class);
    let mut found: Vec<Original> = Vec::new();
    let block = inside.function.body.as_ref();
    expressions(block.unwrap_or(&Block::new()), &mut |e| {
        let one = match &e.kind {
            ExprKind::ClassConst(of, name) => match of.to_ascii_lowercase().as_str() {
                "self" | "static" | "parent" => member(code, &own, name, true),
                _ => {
                    let class = classes(parsed).find(|(_, c)| c.full_name == *of || c.name == *of);
                    member(code, &above(parsed, class.map(|(_, c)| c)), name, true)
                }
            },
            ExprKind::Const(name) => defined(code, short(name)),
            ExprKind::Property(object, name) if matches!(&object.kind, ExprKind::Var(this) if this == "this") => {
                member(code, &own, name, false)
            }
            ExprKind::StaticProperty(_, name) => member(code, &own, name, false),
            _ => None,
        };
        found.extend(one);
    });
    if let (true, Some((path, class, made))) = (keeps(inside.function), constructor(&own)) {
        let text = code.text(path);
        let text = text.get(made.span.start..made.span.end).unwrap_or_default();
        if made.span != inside.function.span && text.lines().count() <= LONGEST {
            found.push(Original {
                name: format!("{}::__construct", class.full_name),
                file: path.to_owned(),
                line: made.span.line,
                text: text.to_owned(),
            });
        }
    }
    found.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    found.dedup();
    found
}

/// The name of what an expression calls, and whether it is a method: which object it is asked of is not known.
fn call(e: &Expr) -> Option<(&str, bool)> {
    match &e.kind {
        ExprKind::Call(name, _) => Some((short(name), false)),
        ExprKind::MethodCall(_, name, _) | ExprKind::StaticCall(_, name, _) => Some((name, true)),
        _ => None,
    }
}

/// The places of the plugin that call a function, with the statement around each call; its tests are not among them.
pub(super) fn callers(code: &Code<'_>, inside: Inside<'_>) -> Vec<Original> {
    let named = (inside.function.name.to_ascii_lowercase(), inside.class.is_some());
    let mut places: Vec<&Asked<'_>> = code.calls.get(&named).into_iter().flatten().collect();
    places.sort_by_key(|one| (one.path, one.line));
    places.dedup_by_key(|one| (one.path, one.line));
    let around = |one: &Asked<'_>| {
        let from = one.line.saturating_sub(3);
        let lines = code.text(one.path).lines().skip(from);
        lines.take(one.line + 3 - from).collect::<Vec<_>>().join("\n")
    };
    let found = places.into_iter().take(PLACES).map(|one| Original {
        name: one.from.clone(),
        file: one.path.to_owned(),
        line: one.line,
        text: around(one),
    });
    found.collect()
}

/// The functions of the plugin a function calls that were not converted, by what tells whether one was.
pub(super) fn left_out(
    code: &Code<'_>,
    inside: Inside<'_>,
    is_converted: impl Fn(&str, usize) -> bool,
) -> Vec<Original> {
    let parsed = code.parsed;
    let mut found: Vec<Original> = Vec::new();
    let mut named = asked(inside.function);
    if keeps(inside.function) {
        let own = above(parsed, inside.class);
        named.extend(constructor(&own).into_iter().flat_map(|(_, _, made)| asked(made)));
    }
    for _ in 0..DEEP {
        let mut next = Vec::new();
        for (path, class, function) in functions(parsed) {
            let is_named = named.iter().any(|(name, method)| {
                *method == class.is_some() && name.eq_ignore_ascii_case(&function.name)
            });
            let text = code.text(path);
            let text = text
                .get(function.span.start..function.span.end)
                .unwrap_or_default();
            let is_there = |one: &Original| one.file == *path && one.line == function.span.line;
            if !is_named
                || path.starts_with("tests/")
                || std::ptr::eq(function, inside.function)
                || text.lines().count() > LONGEST
                || is_converted(path, function.span.line)
                || found.iter().any(is_there)
            {
                continue;
            }
            next.extend(asked(function));
            found.push(Original {
                name: class.map_or_else(
                    || function.name.clone(),
                    |class| format!("{}::{}", class.full_name, function.name),
                ),
                file: path.to_owned(),
                line: function.span.line,
                text: text.to_owned(),
            });
        }
        named = next;
    }
    found.truncate(PLACES);
    found
}

/// Whether a function reads or changes something of its object.
fn keeps(function: &Function) -> bool {
    let mut found = false;
    if let Some(body) = &function.body {
        expressions(body, &mut |e| {
            found |= matches!(&e.kind, ExprKind::Property(object, _)
                if matches!(&object.kind, ExprKind::Var(this) if this == "this"));
        });
    }
    found
}

/// How an object is made: the first constructor of its class and of those above it.
fn constructor<'p>(own: &[(&'p str, &'p ClassDecl)]) -> Option<(&'p str, &'p ClassDecl, &'p Function)> {
    own.iter().find_map(|(path, class)| {
        let made = class.methods.iter().find(|m| m.name == "__construct")?;
        Some((*path, *class, made))
    })
}

/// The functions of a plugin, each with its file and its class.
fn functions(parsed: &Parsed) -> impl Iterator<Item = (&str, Option<&ClassDecl>, &Function)> {
    parsed.php.iter().flat_map(|(path, file)| {
        let own = file.functions.iter().map(move |f| (path.as_str(), None, f));
        let of_classes = file
            .classes
            .iter()
            .flat_map(move |c| c.methods.iter().map(move |f| (path.as_str(), Some(c), f)));
        own.chain(of_classes)
    })
}

/// The names of what a function calls, and whether each one is a method.
fn asked(function: &Function) -> Vec<(&str, bool)> {
    let mut named = Vec::new();
    let Some(body) = &function.body else {
        return named;
    };
    expressions(body, &mut |e| named.extend(call(e)));
    named
}

/// The values some pieces of a view show, each list with what it shows of each of its elements.
fn shown(pieces: &[Element], found: &mut Vec<String>) {
    let mut add = |value: String| {
        let is_there = |one: &String| *one == value || one.starts_with(&format!("{value} ["));
        if !found.iter().any(is_there) {
            found.push(value);
        }
    };
    for piece in pieces {
        match piece {
            Element::Value { path, .. } => add(path.clone()),
            Element::Message { values, .. } => values.iter().for_each(|(_, path)| add(path.clone())),
            Element::Without { path, children } => {
                let mut inside = Vec::new();
                shown(children, &mut inside);
                inside.push(path.clone());
                inside.into_iter().for_each(&mut add);
            }
            Element::Each { path, children } => {
                let mut inside = Vec::new();
                shown(children, &mut inside);
                add(format!("{path} [{}]", inside.join(", ")));
            }
            _ => {
                let mut inside = Vec::new();
                shown(piece.inside(), &mut inside);
                if let Element::Link { to, .. } = piece {
                    shown(to, &mut inside);
                }
                inside.into_iter().for_each(&mut add);
            }
        }
    }
}

/// The texts a function writes: whole, or the beginning of one that is put together.
fn written(function: &Function) -> (BTreeSet<&str>, BTreeSet<&str>) {
    let (mut whole, mut beginnings) = (BTreeSet::new(), BTreeSet::new());
    let Some(body) = &function.body else {
        return (whole, beginnings);
    };
    expressions(body, &mut |e| match &e.kind {
        ExprKind::Text(text) => {
            whole.insert(text.as_str());
        }
        ExprKind::Template(parts) => {
            if let Some(Part::Text(text)) = parts.first() {
                beginnings.insert(text.as_str());
            }
        }
        ExprKind::Binary(operator, left, _) if operator == "." => {
            if let ExprKind::Text(text) = &left.kind {
                beginnings.insert(text.as_str());
            }
        }
        ExprKind::Property(_, name) => {
            whole.insert(name.as_str());
        }
        ExprKind::StaticCall(class, ..) | ExprKind::New(class, _) => {
            whole.insert(class.trim_start_matches('\\'));
        }
        _ => {}
    });
    beginnings.retain(|text| text.len() > 2);
    (whole, beginnings)
}

/// What a setting takes, in words.
fn takes(kind: &SettingKind) -> String {
    match kind {
        SettingKind::Boolean { default } => {
            format!("yes or no, {} by default", if *default { "yes" } else { "no" })
        }
        SettingKind::Choice { options, default } => {
            format!("one of {}, {default:?} by default", options.join(", "))
        }
        SettingKind::Integer { min, max, default } => {
            format!("a whole number from {min} to {max}, {default} by default")
        }
        SettingKind::Decimal { min, max, default } => {
            format!("a number from {min} to {max}, {default} by default")
        }
        SettingKind::Text { default, .. } => format!("a text, {default:?} by default"),
        SettingKind::RichText { .. } | SettingKind::Content { .. } => "a text with format".to_owned(),
        SettingKind::Instant => "an instant, or none".to_owned(),
    }
}

/// Whether a text of the plugin names something: as a text between quotes or as a property.
fn mentions(text: &str, was: &str) -> bool {
    [format!("'{was}'"), format!("\"{was}\"")]
        .iter()
        .any(|quoted| text.contains(quoted))
        || text.match_indices(&format!("->{was}")).any(|(at, found)| {
            let after = text[at + found.len()..].chars().next();
            !after.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '(')
        })
}

/// The settings some names are of, each with its constant of now and what it takes; one that has no place says why.
fn settings(model: &Model, is_named: impl Fn(&str) -> bool) -> Vec<(&str, String, String)> {
    let mut found = Vec::new();
    for setting in model.settings.iter().filter(|s| is_named(&s.source)) {
        let is = format!("crate::settings::campus::{}", constant(&setting.name));
        let about = format!("{}: {}", setting.summary, takes(&setting.kind));
        found.push((setting.source.as_str(), is, about));
    }
    for note in &model.notes {
        let named = note.text.strip_prefix("The setting ");
        let was = named.and_then(|rest| rest.split(' ').next()).unwrap_or_default();
        if !was.is_empty() && is_named(was) && !model.settings.iter().any(|s| s.source == was) {
            found.push((was, "nothing".to_owned(), note.text.clone()));
        }
    }
    found
}

/// The names a function uses that are others now, with those of what it relies on.
pub(super) fn renamed(model: &Model, inside: Inside<'_>, source: &str, around: &[Original]) -> Vec<Named> {
    let (whole, beginnings) = written(inside.function);
    let is_named = |was: &str| {
        whole.contains(was)
            || beginnings.iter().any(|b| was.starts_with(b))
            || around.iter().any(|one| mentions(&one.text, was))
    };
    let says = |word: &str| source.contains(word) || around.iter().any(|one| one.text.contains(word));
    let component = &model.identity.component;
    let mut found = Vec::new();
    let mut add = |kind: &str, was: &str, is: String, about: String| {
        found.push(Named {
            kind: kind.to_owned(),
            was: was.to_owned(),
            is,
            about,
        });
    };
    let shows = ["get_string", "lang_string", "exception", "print_error"]
        .iter()
        .any(|w| says(w));
    if shows {
        let said = model.strings.get("en");
        let keys = model.text_keys.iter().filter(|(was, _)| is_named(was));
        for (was, key) in keys.take(NAMES) {
            let text = said.and_then(|s| s.get(key));
            add("text", was, key.clone(), text.cloned().unwrap_or_default());
        }
    }
    for permission in model
        .permissions
        .iter()
        .filter(|p| !p.source.is_empty() && is_named(&p.source))
    {
        let is = format!("crate::permissions::{}", constant(&permission.name));
        add("permission", &permission.source, is, permission.summary.clone());
    }
    if says("config") {
        for (was, is, about) in settings(model, is_named) {
            add("setting", was, is, about);
        }
    }
    for event in &model.events {
        let was = event.source.trim_start_matches('\\');
        if whole.iter().any(|text| text.eq_ignore_ascii_case(was)) {
            let payload = if event.fields.is_empty() {
                "nothing".to_owned()
            } else {
                event.fields.join(", ")
            };
            let about = format!("{}. Its payload has {payload}", event.summary);
            add(
                "event",
                was,
                format!("crate::events::{}", constant(&event.name)),
                about,
            );
        }
    }
    for notification in model
        .notifications
        .iter()
        .filter(|n| whole.contains(n.source.as_str()))
    {
        let is = format!("{component}.{}", notification.name);
        add(
            "notification",
            &notification.source,
            is,
            notification.summary.clone(),
        );
    }
    for view in &model.views {
        if whole.iter().any(|text| {
            text.rsplit_once('/')
                .is_some_and(|(_, name)| view.source.ends_with(name))
                && text.contains('/')
        }) {
            let example = view
                .example
                .as_ref()
                .map_or_default(|e| format!(". For example: {e}"));
            let mut values = Vec::new();
            shown(&view.root, &mut values);
            let about = format!(
                "{}. The function answers its data and the client draws it. It shows {}{example}",
                view.summary,
                values.join(", ")
            );
            add(
                "view",
                &view.source,
                format!("views/{}", view.name),
                about.trim().to_owned(),
            );
        }
    }
    found
}
