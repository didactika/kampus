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

//! From templates to views: what they show, with the elements of the design system in place of tags and classes, and with
//! what could not be turned said where it was.

mod read;

use std::collections::{BTreeMap, BTreeSet};

use super::{Context, texts::Texts};
use crate::model::{Element, Note, View, name};
use read::{Node, Piece, Reader, Template};

/// The icons of the design system for those of the platform, by the end of their name.
const ICONS: &[(&str, &str)] = &[
    ("add", "add"),
    ("plus", "add"),
    ("delete", "delete"),
    ("edit", "edit"),
    ("editstring", "edit"),
    ("hide", "visibility"),
    ("show", "visibility_off"),
    ("copy", "content_copy"),
    ("down", "arrow_downward"),
    ("up", "arrow_upward"),
    ("left", "arrow_back"),
    ("right", "arrow_forward"),
    ("next", "chevron_right"),
    ("previous", "chevron_left"),
    ("check", "check"),
    ("completion_complete", "check_circle"),
    ("completion_incomplete", "radio_button_unchecked"),
    ("block", "block"),
    ("lock", "lock"),
    ("locked", "lock"),
    ("unlock", "lock_open"),
    ("message", "mail"),
    ("email", "mail"),
    ("calendar", "calendar_month"),
    ("cohort", "groups"),
    ("group", "group"),
    ("groups", "groups"),
    ("user", "person"),
    ("folder", "folder"),
    ("download", "download"),
    ("upload", "upload"),
    ("search", "search"),
    ("settings", "settings"),
    ("cog", "settings"),
    ("gear", "settings"),
    ("info", "info"),
    ("help", "help"),
    ("warning", "warning"),
    ("risk_xss", "warning"),
    ("invalid", "error"),
    ("valid", "check_circle"),
    ("star", "star"),
    ("reload", "refresh"),
    ("refresh", "refresh"),
    ("link", "link"),
    ("home", "home"),
    ("print", "description"),
    ("report", "bar_chart"),
    ("grades", "grading"),
    ("preferences", "tune"),
    ("move", "drag_indicator"),
    ("close", "close"),
    ("cancel", "cancel"),
];

/// What a key of a text that has its own name now starts with, until every text has one.
const NAMED: char = '=';

/// Reads the templates.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts) -> Vec<View> {
    let mut found = Vec::new();
    let parsed = context.parsed;
    for file in &parsed.source.files {
        let Some(source) = file
            .path
            .strip_prefix("templates/")
            .and_then(|p| p.strip_suffix(".mustache"))
        else {
            continue;
        };
        let Some(text) = file.text() else { continue };
        let template = Reader::read(&text);
        let mut turner = Turner {
            texts,
            file: &file.path,
            view: name::snake(source),
            literals: 0,
            component: &context.analysis.plugin.component,
            short: &context.analysis.plugin.name,
            notes: Vec::new(),
        };
        let mut root = turner.nodes(&template.nodes);
        let mut notes = turner.notes;
        if template.crossed {
            notes.push(Note::to_do(
                &file.path,
                0,
                "A section opens a tag that another one closes, which a tree cannot say: check the \
                     order of this view.",
            ));
            root.push(Element::Pending {
                what: "Check the order of these pieces: the template opened tags in one section and closed \
                     them in another."
                    .to_owned(),
            });
        }
        context.notes.append(&mut notes);
        let (summary, example) = said(&template);
        found.push(View {
            source: source.to_owned(),
            name: name::snake(source),
            summary: if summary.is_empty() {
                name::sentence(&name::snake(source).replace('_', " "))
            } else {
                summary
            },
            root,
            example: example.map(renamed),
        });
    }
    set_apart(&mut found);
    found
}

/// Gives another name to a view whose file would have that of a view before it, but for the case of its letters: there are
/// systems that keep only one of the two.
fn set_apart(views: &mut [View]) {
    let file = |name: &str| name.replace('_', "");
    let (mut taken, mut names) = (BTreeSet::new(), BTreeSet::new());
    let mut others = BTreeMap::new();
    for view in &mut *views {
        let was = view.name.clone();
        let mut number = 2;
        while !taken.insert(file(&view.name)) {
            view.name = format!("{was}_{number}");
            number += 1;
        }
        if names.insert(was.clone()) && view.name != was {
            others.insert(was, view.name.clone());
        }
    }
    for element in views.iter_mut().flat_map(|view| &mut view.root) {
        element.visit_mut(&mut |e| {
            if let Element::View { name } = e
                && let Some(other) = others.get(name)
            {
                name.clone_from(other);
            }
        });
    }
}

/// What the comment of a template says: what it shows, and an example of its data.
fn said(template: &Template) -> (String, Option<serde_json::Value>) {
    let comment = &template.comment;
    let example = comment.rfind("Example context").and_then(|at| {
        let after = &comment[at..];
        let read = after[after.find('{')?..].trim_start();
        serde_json::Deserializer::from_str(read).into_iter().next()?.ok()
    });
    let said = comment
        .rsplit_once("If not, see")
        .map_or(comment.as_str(), |(_, after)| after);
    let summary = said
        .lines()
        .map(str::trim)
        .find(|l| {
            l.starts_with(char::is_alphabetic)
                && !l.starts_with("This file is part")
                && !l.starts_with("Example context")
                && !l.ends_with(':')
        })
        .unwrap_or("")
        .trim_end_matches('.')
        .to_owned();
    (summary, example)
}

/// An example with the names of Kampus.
fn renamed(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(fields) => fields
            .into_iter()
            .map(|(key, value)| (name::field(&key, true), renamed(value)))
            .collect(),
        serde_json::Value::Array(items) => items.into_iter().map(renamed).collect(),
        other => other,
    }
}

/// Gives every text its key of now.
pub(super) fn name_texts(views: &mut [View], keys: &BTreeMap<String, String>, component: &str) {
    for view in views {
        for element in &mut view.root {
            element.visit_mut(&mut |e| {
                let Element::Message { key, values } = e else {
                    return;
                };
                if let Some(named) = key.strip_prefix(NAMED) {
                    *key = format!("{component}.{named}");
                    return;
                }
                *key = keys
                    .get(key.as_str())
                    .cloned()
                    .unwrap_or_else(|| format!("{component}.{}", name::snake(key)));
                if let Some(base) = key.strip_suffix(".one") {
                    *key = base.to_owned();
                    if let [(alone, _)] = values.as_mut_slice() {
                        "n".clone_into(alone);
                    }
                }
            });
        }
    }
}

/// Turns the nodes of a template into elements.
struct Turner<'c, 'x> {
    /// The texts of the plugin.
    texts: &'x mut Texts,
    /// The file.
    file: &'c str,
    /// The name of the view.
    view: String,
    /// How many of its texts were written in place.
    literals: usize,
    /// The component of the plugin.
    component: &'c str,
    /// Its name alone.
    short: &'c str,
    /// What there is to know.
    notes: Vec<Note>,
}

impl Turner<'_, '_> {
    /// Some nodes.
    fn nodes(&mut self, nodes: &[Node]) -> Vec<Element> {
        nodes.iter().flat_map(|n| self.node(n)).collect()
    }

    /// A node, which may be nothing or several elements.
    fn node(&mut self, node: &Node) -> Vec<Element> {
        match node {
            Node::Text(text) => {
                let text = plain(text);
                if text.trim().is_empty() {
                    Vec::new()
                } else if text.contains(char::is_alphabetic) {
                    self.literals += 1;
                    let key = format!("{}.text_{}", self.view, self.literals);
                    self.texts.make(&key, text.trim());
                    vec![Element::Message {
                        key: format!("{NAMED}{key}"),
                        values: Vec::new(),
                    }]
                } else {
                    vec![Element::Literal { text }]
                }
            }
            Node::Value(path, html) => {
                if path == "uniqid" || path == "output" {
                    return Vec::new();
                }
                if *html {
                    self.notes.push(Note::check(self.file, 0, "These were written as HTML: they have to be rich text the server cleaned, or a view of their own.").of(path.clone()));
                }
                vec![Element::Value {
                    path: path_of(path),
                    html: *html,
                }]
            }
            Node::Section {
                path,
                inverted,
                children,
            } => {
                let children = self.nodes(children);
                if children.is_empty() {
                    return Vec::new();
                }
                let path = path_of(path);
                vec![if *inverted {
                    Element::Without { path, children }
                } else {
                    Element::Each { path, children }
                }]
            }
            Node::Partial(named) => {
                let (component, view) = named.split_once('/').unwrap_or((self.component, named));
                if component == self.component {
                    vec![Element::View {
                        name: name::snake(view),
                    }]
                } else {
                    self.pending(format!("the view {named} of the platform"))
                }
            }
            Node::Helper(helper, inside) => self.helper(helper, inside),
            Node::Tag {
                name,
                attributes,
                children,
            } => self.tag(name, attributes, children),
        }
    }

    /// Something a person has to do.
    fn pending(&mut self, what: String) -> Vec<Element> {
        self.notes.push(
            Note::to_do(
                self.file,
                0,
                "The view leaves a place for these: put what does the same in Kampus.",
            )
            .of(what.clone()),
        );
        vec![Element::Pending { what }]
    }

    /// A helper of the platform.
    fn helper(&mut self, helper: &str, inside: &str) -> Vec<Element> {
        match helper {
            "str" | "cleanstr" => self.message(inside),
            "pix" => {
                let asked = inside.split(',').next().unwrap_or("").trim();
                let last = asked.rsplit('/').next().unwrap_or(asked);
                let icon = ICONS.iter().find(|(old, _)| *old == last).map(|(_, icon)| *icon);
                if icon.is_none() {
                    self.notes.push(Note::to_do(
                        self.file,
                        0,
                        format!("The icon {asked} has no known equal: choose one of the design system."),
                    ));
                }
                vec![Element::Icon {
                    name: icon.unwrap_or("extension").to_owned(),
                }]
            }
            "js" => {
                let modules: Vec<&str> = inside
                    .split('\'')
                    .skip(1)
                    .step_by(2)
                    .filter(|m| m.contains('/'))
                    .collect();
                self.notes.push(Note::to_do(
                    self.file,
                    0,
                    format!(
                        "It starts a script ({}): what answers to a click is a component of the \
                             browser, with its own state.",
                        if modules.is_empty() {
                            "written in place".to_owned()
                        } else {
                            modules.join(", ")
                        }
                    ),
                ));
                Vec::new()
            }
            "userdate" => {
                let value = values(inside).into_iter().next();
                self.notes.push(Note::check(
                    self.file,
                    0,
                    "It writes a date with a format of its own: dates are written as the language of \
                         the reader writes them.",
                ));
                value.map_or_default(|path| vec![Element::Value { path, html: false }])
            }
            _ => read::pieces(inside).iter().flat_map(|p| self.piece(p)).collect(),
        }
    }

    /// A piece of an attribute or a helper.
    fn piece(&mut self, piece: &Piece) -> Vec<Element> {
        match piece {
            Piece::Text(text) => vec![Element::Literal { text: plain(text) }],
            Piece::Value(path) => vec![Element::Value {
                path: path_of(path),
                html: false,
            }],
            Piece::Helper(helper, inside) => self.helper(helper, inside),
        }
    }

    /// A text: `key, component, values`.
    fn message(&mut self, inside: &str) -> Vec<Element> {
        let mut parts = inside.splitn(3, ',').map(str::trim);
        let key = parts.next().unwrap_or("");
        let component = parts.next().unwrap_or("core");
        let given = parts.next().unwrap_or("");
        if key.contains("{{") {
            return self.pending(format!("the text whose key is {key}"));
        }
        let values: Vec<(String, String)> =
            if given.trim_start().starts_with('{') && !given.trim_start().starts_with("{{") {
                given
                    .split('"')
                    .skip(1)
                    .step_by(2)
                    .zip(given.split('"').skip(2).step_by(2))
                    .filter(|(_, after)| after.trim_start().starts_with(':'))
                    .filter_map(|(named, _)| {
                        let after = given.split_once(&format!("\"{named}\""))?.1;
                        Some((name::snake(named), values(after).into_iter().next()?))
                    })
                    .collect()
            } else {
                values(given)
                    .into_iter()
                    .take(1)
                    .map(|path| ("value".to_owned(), path))
                    .collect()
            };
        let own = component == self.component || component == self.short;
        let key = if own {
            key.to_owned()
        } else {
            let word = format!("word.{}", name::snake(key));
            self.texts.make(&word, &name::sentence(&key.replace('_', " ")));
            self.notes.push(Note::check(self.file, 0, "These texts were of the platform: their words are written again in the texts of the plugin.").of(key));
            format!("{NAMED}{word}")
        };
        vec![Element::Message { key, values }]
    }

    /// An element of HTML.
    #[allow(clippy::too_many_lines, reason = "one arm for each kind of element")]
    fn tag(&mut self, tag: &str, attributes: &[(String, Vec<Piece>)], children: &[Node]) -> Vec<Element> {
        let of = |named: &str| -> String {
            attributes
                .iter()
                .find(|(n, _)| n == named)
                .map_or_default(|(_, pieces)| {
                    pieces
                        .iter()
                        .map(|p| match p {
                            Piece::Text(text) => text.as_str(),
                            _ => " ",
                        })
                        .collect()
                })
        };
        let classes = of("class");
        let has = |named: &str| classes.split_whitespace().any(|c| c == named);
        let children_of = |this: &mut Self| this.nodes(children);
        if let Some(tone) = ["info", "success", "warning", "danger"]
            .into_iter()
            .find(|t| has(&format!("alert-{t}")))
        {
            let tone = if tone == "danger" { "error" } else { tone };
            let children = children_of(self);
            return vec![Element::Notice { tone, children }];
        }
        match tag {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = tag.as_bytes().get(1).map_or(2, |b| b - b'0');
                let children = children_of(self);
                vec![Element::Heading { level, children }]
            }
            "p" | "small" => {
                let children = children_of(self);
                vec![Element::Text {
                    quiet: tag == "small" || has("text-muted") || has("dimmed_text"),
                    children,
                }]
            }
            "ul" | "ol" | "dl" => {
                let children = children_of(self);
                vec![Element::List { children }]
            }
            "li" | "dt" | "dd" => {
                let children = children_of(self);
                vec![Element::Item { children }]
            }
            "table" => {
                let mut rows = Vec::new();
                self.rows(children, &mut rows);
                vec![Element::Table { rows }]
            }
            "a" => {
                let to = attributes
                    .iter()
                    .find(|(n, _)| n == "href")
                    .map_or_default(|(_, pieces)| {
                        pieces.iter().flat_map(|p| self.piece(p)).collect::<Vec<_>>()
                    });
                let children = children_of(self);
                let nowhere = matches!(to.as_slice(), [] | [Element::Literal { .. }])
                    && to
                        .iter()
                        .all(|e| matches!(e, Element::Literal { text } if text.starts_with('#')));
                if nowhere {
                    vec![Element::Button {
                        action: Some(of("data-action")).filter(|a| !a.trim().is_empty()),
                        main: has("btn-primary"),
                        children,
                    }]
                } else {
                    vec![Element::Link { to, children }]
                }
            }
            "button" => {
                let children = children_of(self);
                vec![Element::Button {
                    action: Some(of("data-action")).filter(|a| !a.trim().is_empty()),
                    main: has("btn-primary"),
                    children,
                }]
            }
            "span" if has("badge") => {
                let children = children_of(self);
                vec![Element::Badge { children }]
            }
            "i" | "span" if children.is_empty() => {
                let icon = classes
                    .split_whitespace()
                    .find_map(|c| c.strip_prefix("fa-"))
                    .and_then(|c| ICONS.iter().find(|(old, _)| *old == c));
                icon.map_or_default(|(_, icon)| {
                    vec![Element::Icon {
                        name: (*icon).to_owned(),
                    }]
                })
            }
            "br" | "hr" | "wbr" | "col" | "colgroup" | "meta" | "link" => Vec::new(),
            "img" | "video" | "audio" | "iframe" | "canvas" | "svg" | "object" | "embed" => {
                self.pending(format!("a picture or a medium ({tag})"))
            }
            "form" | "input" | "select" | "textarea" | "fieldset" | "label" => {
                self.pending(format!("a form or a field ({tag})"))
            }
            "span" | "strong" | "b" | "em" | "u" | "abbr" | "time" | "code" | "sup" | "sub"
            | "label-text" => children_of(self),
            _ => {
                let mut children = children_of(self);
                let beside = has("d-flex") && !has("flex-column")
                    || has("row")
                    || has("d-inline-flex")
                    || has("btn-group");
                match (children.len(), beside) {
                    (0, _) => children,
                    (1, _) => vec![children.remove(0)],
                    (_, true) => vec![Element::Row { children }],
                    (_, false) => vec![Element::Stack { children }],
                }
            }
        }
    }

    /// The rows of a table, those inside its sections and its parts too.
    fn rows(&mut self, nodes: &[Node], rows: &mut Vec<Element>) {
        for node in nodes {
            match node {
                Node::Tag { name, children, .. } if name == "tr" => {
                    let head = children
                        .iter()
                        .any(|c| matches!(c, Node::Tag { name, .. } if name == "th"))
                        && !children
                            .iter()
                            .any(|c| matches!(c, Node::Tag { name, .. } if name == "td"));
                    let cells = children
                        .iter()
                        .filter_map(|c| match c {
                            Node::Tag { children, .. } => Some(Element::Stack {
                                children: self.nodes(children),
                            }),
                            _ => None,
                        })
                        .collect();
                    rows.push(Element::Cells { head, cells });
                }
                Node::Tag { children, .. } => self.rows(children, rows),
                Node::Section {
                    path,
                    inverted,
                    children,
                } => {
                    let mut inside = Vec::new();
                    self.rows(children, &mut inside);
                    if inside.is_empty() {
                        continue;
                    }
                    let path = path_of(path);
                    rows.push(if *inverted {
                        Element::Without {
                            path,
                            children: inside,
                        }
                    } else {
                        Element::Each {
                            path,
                            children: inside,
                        }
                    });
                }
                _ => {}
            }
        }
    }
}

/// The path of a value with the names of Kampus.
fn path_of(path: &str) -> String {
    if path == "." {
        return path.to_owned();
    }
    path.split('.')
        .map(|part| name::field(part, true))
        .collect::<Vec<_>>()
        .join(".")
}

/// The paths of the values in a text.
fn values(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for piece in read::pieces(text) {
        match piece {
            Piece::Value(path) => found.push(path_of(&path)),
            Piece::Helper(_, inside) => found.extend(values(&inside)),
            Piece::Text(_) => {}
        }
    }
    found
}

/// A text with its spaces and its entities as people read them.
fn plain(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_whitespace() {
            if !clean.ends_with(' ') {
                clean.push(' ');
            }
        } else {
            clean.push(c);
        }
    }
    for (entity, letter) in [
        ("&nbsp;", " "),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&times;", "×"),
        ("&hellip;", "…"),
        ("&mdash;", "—"),
        ("&ndash;", "–"),
        ("&middot;", "·"),
        ("&amp;", "&"),
    ] {
        clean = clean.replace(entity, letter);
    }
    clean
}
