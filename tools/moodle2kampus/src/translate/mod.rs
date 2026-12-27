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

//! From what a plugin declares to the model of its converted form, one translator for each kind of declaration.

mod caches;
mod declared;
pub(crate) mod events;
mod flags;
mod instance;
mod messages;
mod observers;
pub(crate) mod operations;
mod permissions;
pub(crate) mod pieces;
mod privacy;
mod schema;
mod settings;
mod shown;
mod tasks;
mod templates;
mod texts;
mod upgrades;

use crate::analysis::{Analysis, Parsed};
use crate::equivalence::Table as Equivalences;
use crate::failure::Result;
use crate::model::{Identity, Model, Note, NoteState, name};
use crate::php::{ClassDecl, Expr, ExprKind, Function, Resolver, StmtKind, Value};
use texts::Texts;

/// What whoever converts chooses.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// The version whose tables are the first upgrade step, when somebody already converted it; the present one when
    /// it is not given.
    pub from: Option<i64>,
}

/// The plugins Kampus brings.
const OF_KAMPUS: &str = include_str!("../../data/kampus-plugins.txt");

/// Whether Kampus brings a plugin with a name, which a campus cannot have twice.
pub(crate) fn is_of_kampus(component: &str) -> bool {
    OF_KAMPUS.lines().any(|own| own == component)
}

/// What every translator reads, and the notes they leave.
struct Context<'p> {
    /// The plugin.
    parsed: &'p Parsed,
    /// What is known of it.
    analysis: &'p Analysis,
    /// What each part of the platform is.
    equivalences: &'p Equivalences,
    /// What whoever converts chose.
    options: &'p Options,
    /// What there is to know.
    notes: Vec<Note>,
}

impl<'p> Context<'p> {
    /// A class of the plugin, with its file.
    fn class(&self, name: &str) -> Option<(&'p str, &'p ClassDecl)> {
        let name = name.trim_start_matches('\\');
        self.parsed.php.iter().find_map(|(path, file)| {
            file.classes
                .iter()
                .find(|c| c.full_name.eq_ignore_ascii_case(name))
                .map(|c| (path.as_str(), c))
        })
    }

    /// A method of a class of the plugin, or of one it extends.
    fn method(&self, class: &str, method: &str) -> Option<(&'p str, &'p Function)> {
        let mut class = class.to_owned();
        for _ in 0..8 {
            let (path, declared) = self.class(&class)?;
            if let Some(found) = declared
                .methods
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(method))
            {
                return Some((path, found));
            }
            class.clone_from(declared.extends.as_ref()?);
        }
        None
    }

    /// What a class is for, in one sentence.
    fn summary_of(&self, class: &str) -> String {
        self.class(class)
            .and_then(|(_, c)| c.doc.as_ref())
            .map(|d| d.first_sentence().trim_end_matches('.').to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                let short = class.rsplit('\\').next().unwrap_or(class);
                name::sentence(&name::snake(short).replace('_', " "))
            })
    }

    /// Whether a component is this plugin.
    fn is_own(&self, component: &str) -> bool {
        let plugin = &self.analysis.plugin;
        component == plugin.component || (plugin.kind.code == "mod" && component == plugin.name)
    }
}

/// The key of the text an expression asks for, and its component; none when it asks for none.
fn asked_text(expression: &Expr) -> Option<(String, String)> {
    let arguments = match &expression.kind {
        ExprKind::Call(name, arguments) if name == "get_string" => arguments,
        ExprKind::New(class, arguments) if class == "lang_string" => arguments,
        _ => return None,
    };
    let resolver = Resolver::default();
    let text = |at: usize| match arguments.get(at).map(|a| resolver.value(&a.value)) {
        Some(Value::Text(text)) => Some(text),
        _ => None,
    };
    Some((text(0)?, text(1).unwrap_or_else(|| "core".to_owned())))
}

/// The key and the text a method answers, when it answers one of the plugin.
fn named_text(
    context: &Context<'_>,
    texts: &Texts,
    class: &str,
    method: &str,
) -> (Option<String>, Option<String>) {
    let asked = context
        .method(class, method)
        .and_then(|(_, m)| m.body.as_ref())
        .and_then(|body| {
            body.iter().find_map(|s| match &s.kind {
                StmtKind::Return(Some(answer)) => asked_text(answer),
                _ => None,
            })
        });
    match asked {
        Some((key, component)) if context.is_own(&component) => {
            let text = texts.english(&key);
            (Some(key), text)
        }
        _ => (None, None),
    }
}

/// Translates what a plugin declares.
///
/// # Errors
///
/// When the file of its tables cannot be read.
pub fn translate(
    parsed: &Parsed,
    analysis: &Analysis,
    equivalences: &Equivalences,
    options: &Options,
) -> Result<Model> {
    let mut context = Context {
        parsed,
        analysis,
        equivalences,
        options,
        notes: Vec::new(),
    };
    let mut texts = Texts::read(&mut context);
    let identity = identity(&mut context, &mut texts);
    let (mut tables, mut steps) = tables(&mut context)?;
    instance::tie(&mut context, &mut tables, &mut steps);
    let mut permissions = permissions::read(&mut context, &mut texts);
    let settings = settings::read(&mut context, &mut texts);
    if !settings.is_empty() {
        let configuring = permissions::configuring();
        texts.make("configure.permission", &configuring.summary);
        permissions.push(configuring);
    }
    let events = events::read(&mut context, &mut texts, &tables);
    let listeners = observers::read(&mut context);
    let jobs = tasks::read(&mut context, &mut texts);
    let notifications = messages::read(&mut context, &mut texts);
    let operations = operations::read(&mut context);
    let pieces = pieces::read(&context, &operations, &jobs, &listeners);
    let personal = privacy::read(&mut context, &mut texts, &tables);
    let caches = caches::read(&mut context);
    let shown = shown::read(&mut context, &mut texts, &tables);
    let mut views = templates::read(&mut context, &mut texts);
    let (strings, text_keys) = texts.write(&mut context, &identity.component);
    templates::name_texts(&mut views, &text_keys, &identity.component);
    let mut model = Model {
        identity,
        tables,
        steps,
        permissions,
        settings,
        events,
        listeners,
        jobs,
        notifications,
        operations,
        pieces,
        personal,
        caches,
        shown,
        strings,
        text_keys,
        views,
        notes: Note::gathered(context.notes),
    };
    crate::logic::write(parsed, analysis, equivalences, &mut model);
    Ok(model)
}

/// Reads the tables and their changes.
fn tables(context: &mut Context<'_>) -> Result<(Vec<crate::model::Table>, Vec<crate::model::Step>)> {
    let Some(text) = context.parsed.source.text(schema::FILE) else {
        return Ok((Vec::new(), Vec::new()));
    };
    let sources = schema::read(&text)?;
    let plugin = &context.analysis.plugin;
    let mut prefixes = vec![format!("{}_", plugin.component), format!("{}_", plugin.name)];
    prefixes.dedup();
    let flags = flags::Flags::read(context.parsed);
    let mut translator = schema::Translator {
        sources: &sources,
        prefixes: prefixes.clone(),
        flags: &flags,
        notes: Vec::new(),
    };
    let versions = context
        .parsed
        .php
        .get(upgrades::FILE)
        .and_then(|f| f.functions.iter().find(|f| f.name.ends_with("_upgrade")))
        .map_or_default(upgrades::read);
    let (before, steps) = upgrades::steps(&versions, context.options.from, &mut translator);
    let notes = std::mem::take(&mut translator.notes);
    let mut first = schema::Translator {
        sources: &before,
        prefixes,
        flags: &flags,
        notes,
    };
    let tables = first.tables();
    context.notes.append(&mut first.notes);
    Ok((tables, steps))
}

/// A name of its own for what a class declares: with the plugin inside it that has the class, or with a number, when
/// another one has the name.
fn apart(name: String, class: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(&name) {
        return name;
    }
    let inside = class.trim_start_matches('\\').split('\\').next().unwrap_or("");
    let inside = inside.split_once('_').map_or(inside, |(_, name)| name);
    let longer = format!("{}_{name}", name::snake(inside));
    let mut unique = longer.clone();
    let mut number = 2;
    while taken(&unique) {
        unique = format!("{longer}_{number}");
        number += 1;
    }
    unique
}

/// Tells of the other plugins: those it carries in its folders and those it needs.
fn others(context: &mut Context<'_>) {
    for other in &context.parsed.source.carried {
        context.notes.push(Note::to_do(
            &other.folder,
            0,
            format!(
                "This folder has another plugin, {}: convert it on its own.",
                other.component
            ),
        ));
    }
    for dependency in &context.analysis.plugin.dependencies {
        context.notes.push(Note {
            state: NoteState::Do,
            file: "version.php".to_owned(),
            line: 0,
            text: format!(
                "It needs {}: convert that one first, and say it in `version.toml` when it has something this one asks for.",
                dependency.component
            ),
            list: Vec::new(),
        });
    }
}

/// Who the converted plugin is.
fn identity(context: &mut Context<'_>, texts: &mut Texts) -> Identity {
    let plugin = &context.analysis.plugin;
    let kind = plugin.kind.target.kind;
    let named = plugin.name_now();
    let component = plugin.component_now();
    if !plugin.kind.target.note.is_empty() {
        context
            .notes
            .push(Note::check("version.php", 0, plugin.kind.target.note));
    }
    if is_of_kampus(&component) {
        context.notes.push(Note::to_do(
            "version.php",
            0,
            format!(
                "Kampus brings a plugin called {component}, and a campus cannot have two with one name: use that one, or give \
                 this one another name before it is converted."
            ),
        ));
    }
    let title = plugin
        .title
        .clone()
        .unwrap_or_else(|| name::sentence(&plugin.name.replace('_', " ")));
    let title_key = if texts.english("pluginname").is_some() {
        "pluginname"
    } else {
        "modulename"
    };
    texts.name(title_key, "name", &title);
    if title_key == "pluginname" {
        texts.forget("modulename");
    }
    let about = ["plugindescription", "modulename_help", "pluginname_help"]
        .into_iter()
        .find(|key| texts.english(key).is_some());
    let summary = context
        .parsed
        .source
        .text("README.md")
        .and_then(|text| {
            text.lines()
                .map(str::trim)
                .find(|l| l.starts_with(char::is_alphabetic))
                .map(|l| {
                    l.find(". ")
                        .map_or(l, |end| &l[..end])
                        .trim_end_matches('.')
                        .to_owned()
                })
        })
        .filter(|s| s.chars().count() <= 200)
        .unwrap_or_else(|| title.clone());
    let same = if summary == title { title_key } else { "" };
    texts.name(about.unwrap_or(same), "about", &summary);
    others(context);
    let license = plugin.license.clone().unwrap_or_else(|| {
        context.notes.push(Note::to_do(
            "version.php",
            0,
            "Its files do not say its licence: ask whoever holds its rights before using it. It is kept as GPL-3.0-or-later, \
             the one the plugins of its platform have.",
        ));
        "GPL-3.0-or-later".to_owned()
    });
    if license == "GPL-2.0-only" {
        context.notes.push(Note::to_do(
            "version.php",
            0,
            "Its licence, GPL-2.0-only, does not go with that of Kampus: ask its authors for another before using it.",
        ));
    }
    Identity {
        kind,
        service: match name::pascal(&named).as_str() {
            "Self" => "SelfService".to_owned(),
            service => service.to_owned(),
        },
        name: named,
        component,
        version: version(plugin.release.as_deref()),
        maturity: plugin.maturity.unwrap_or("stable"),
        summary,
        license,
        copyrights: plugin.copyrights.clone(),
        source: plugin.component.clone(),
        source_version: match (&plugin.release, plugin.version) {
            (Some(release), Some(version)) => format!("{release} ({version})"),
            (Some(release), None) => release.clone(),
            (None, Some(version)) => version.to_string(),
            (None, None) => "unknown".to_owned(),
        },
    }
}

/// The semantic version in the name of a release; `1.0.0` when it has none.
fn version(release: Option<&str>) -> String {
    let release = release.unwrap_or("");
    let start = release
        .find(|c: char| c.is_ascii_digit())
        .unwrap_or(release.len());
    let numbers: Vec<u64> = release[start..]
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .next()
        .unwrap_or("")
        .split('.')
        .map_while(|n| n.parse().ok())
        .take(3)
        .collect();
    let part = |at: usize| numbers.get(at).copied().unwrap_or(0);
    if numbers.is_empty() {
        "1.0.0".to_owned()
    } else {
        format!("{}.{}.{}", part(0), part(1), part(2))
    }
}
