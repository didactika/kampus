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

//! A component of React for each view: a server component that receives its data, shows it with the elements of the
//! design system and says where a person has to finish it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::data::{self, Group, Kind, Section};
use super::jsx::Jsx;
use crate::model::{Element, Model, View, name};
use crate::write::text::sentence;

/// Writes the views, by the name of their file.
pub(super) fn write(model: &Model, head: &str) -> BTreeMap<String, String> {
    let known: BTreeMap<&str, bool> = model
        .views
        .iter()
        .map(|view| (view.name.as_str(), reads(model, view, &mut BTreeSet::new())))
        .collect();
    let views = |rounds: &BTreeSet<(String, String)>| -> Vec<(&View, Component)> {
        let writes = |view| (view, component(view, &known, rounds, head));
        model.views.iter().map(writes).collect()
    };
    let mut written = views(&BTreeSet::new());
    let rounds = rounds(&written);
    if !rounds.is_empty() {
        written = views(&rounds);
    }
    written
        .into_iter()
        .map(|(view, component)| (format!("{}.tsx", name::pascal(&view.name)), component.text))
        .collect()
}

/// A view that was written.
struct Component {
    /// Its file.
    text: String,
    /// Whether it shows something of its own.
    has_own: bool,
    /// The views that take the same data as it, by the type of their data.
    with: BTreeSet<String>,
}

/// Writes one view, with the views that are inside themselves by way of others.
fn component(
    view: &View,
    known: &BTreeMap<&str, bool>,
    rounds: &BTreeSet<(String, String)>,
    head: &str,
) -> Component {
    let writer = Writer {
        view,
        known,
        rounds,
        imports: BTreeSet::new(),
        ours: BTreeMap::new(),
        scopes: vec![Scope {
            variable: "data".to_owned(),
            group: Group::default(),
            example: view.example.as_ref(),
            single: false,
        }],
        speaks: false,
    };
    writer.write(head)
}

/// The pairs of a view and one inside it that has the first one inside in turn: the type of one of the two cannot be made
/// from that of the other.
fn rounds(written: &[(&View, Component)]) -> BTreeSet<(String, String)> {
    let mut pairs = Vec::new();
    for (view, component) in written {
        let of = format!("{}Data", name::pascal(&view.name));
        let inside = component.with.iter();
        pairs.extend(inside.map(|with| (component.has_own, of.clone(), with.clone())));
    }
    pairs.sort();
    let mut kept: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut found = BTreeSet::new();
    for (_, of, with) in pairs {
        let mut reached = BTreeSet::new();
        let mut waiting = vec![with.clone()];
        while let Some(next) = waiting.pop() {
            if reached.insert(next.clone()) {
                waiting.extend(kept.get(&next).into_iter().flatten().cloned());
            }
        }
        if reached.contains(&of) {
            found.insert((of, with));
        } else {
            kept.entry(of).or_default().push(with);
        }
    }
    found
}

/// Whether a view, or one inside it, reads any data.
fn reads<'m>(model: &'m Model, view: &'m View, seen: &mut BTreeSet<&'m str>) -> bool {
    if !seen.insert(&view.name) {
        return false;
    }
    let mut read = BTreeSet::new();
    data::paths(&view.root, &mut read);
    let mut inside = BTreeSet::new();
    for element in &view.root {
        element.visit(&mut |e| {
            if let Element::View { name } = e {
                inside.insert(name.clone());
            }
        });
    }
    !read.is_empty()
        || inside.iter().any(|named| {
            model
                .views
                .iter()
                .find(|v| v.name == *named)
                .is_some_and(|v| reads(model, v, seen))
        })
}

/// Where the values of some pieces are looked for.
struct Scope<'v> {
    /// The variable that has them.
    variable: String,
    /// What is read of them.
    group: Group,
    /// An example of them.
    example: Option<&'v Value>,
    /// Whether the variable is the value.
    single: bool,
}

/// Writes one view.
struct Writer<'v> {
    /// The view.
    view: &'v View,
    /// The views of the plugin, and whether each one reads data.
    known: &'v BTreeMap<&'v str, bool>,
    /// The types of data that cannot be made from one of a view inside, with that one.
    rounds: &'v BTreeSet<(String, String)>,
    /// What it takes from other packages, whole lines.
    imports: BTreeSet<&'static str>,
    /// What it takes from the packages of Kampus, by package.
    ours: BTreeMap<String, BTreeSet<String>>,
    /// Where values are looked for, the nearest one last.
    scopes: Vec<Scope<'v>>,
    /// Whether it says a text of the plugin.
    speaks: bool,
}

impl<'v> Writer<'v> {
    /// The file.
    fn write(mut self, head: &str) -> Component {
        let pieces = self.pieces(&self.view.root);
        let root = match pieces.len() {
            0 => None,
            1 => Some(Jsx::one(pieces)),
            _ => {
                self.imports.insert("Stack");
                Some(Jsx::tag("Stack", "spacing={2}", pieces))
            }
        };
        let component = name::pascal(&self.view.name);
        if self.speaks {
            self.takes("@kampus/web/host", "requestI18n");
        }
        let mut text = format!("{head}/** {} */\n\n", sentence(&self.view.summary));
        for element in &self.imports {
            text.push_str(&match *element {
                "NextLink" => "import NextLink from \"next/link\";\n".to_owned(),
                "Fragment" => "import { Fragment } from \"react\";\n".to_owned(),
                _ => format!("import {element} from \"@mui/material/{element}\";\n"),
            });
        }
        if !self.imports.is_empty() {
            text.push('\n');
        }
        let (near, far): (Vec<_>, Vec<_>) = self
            .ours
            .iter()
            .partition(|(package, _)| package.starts_with('.'));
        for (package, names) in far.into_iter().chain(near) {
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            text.push_str(&format!(
                "import {{ {} }} from \"{package}\";\n",
                names.join(", ")
            ));
        }
        if !self.ours.is_empty() {
            text.push('\n');
        }
        let group = self.scopes.pop().map_or_default(|s| s.group);
        let reads = self.known.get(self.view.name.as_str()) == Some(&true);
        let given = if group.is_empty() && reads {
            text.push_str(&format!(
                "/** What `{component}` shows: what the views inside it do. */\nexport type {component}Data = object;\n\n"
            ));
            format!("{{ data }}: {{ readonly data: {component}Data }}")
        } else if group.is_empty() {
            String::new()
        } else {
            for child in group.all_with() {
                if child != format!("{component}Data") {
                    let view = child.trim_end_matches("Data");
                    text.push_str(&format!("import type {{ {child} }} from \"./{view}\";\n"));
                }
            }
            if !group.all_with().is_empty() {
                text.push('\n');
            }
            text.push_str(&interface(&component, &group));
            format!("{{ data }}: {{ readonly data: {component}Data }}")
        };
        text.push_str(&format!("/** {} */\n", sentence(&self.view.summary)));
        let mark = if self.speaks { "async " } else { "" };
        text.push_str(&format!("export {mark}function {component}({given}) {{\n"));
        if self.speaks {
            text.push_str("  const { t } = await requestI18n();\n");
        }
        match root {
            None => text.push_str("  return null;\n"),
            Some(root) => {
                text.push_str("  return (\n");
                root.write(4, &mut text);
                text.push_str("  );\n");
            }
        }
        text.push_str("}\n");
        Component {
            text,
            has_own: !group.fields.is_empty(),
            with: group.with,
        }
    }

    /// Takes something from a package of Kampus.
    fn takes(&mut self, package: &str, named: &str) {
        self.ours
            .entry(package.to_owned())
            .or_default()
            .insert(named.to_owned());
    }

    /// Some pieces, with a space between those that follow each other on a line.
    fn pieces(&mut self, elements: &'v [Element]) -> Vec<Jsx> {
        let mut pieces = Vec::new();
        for (at, element) in elements.iter().enumerate() {
            if at > 0 && is_words(element) && is_words(&elements[at - 1]) {
                pieces.push(Jsx::Leaf("{\" \"}".to_owned()));
            }
            pieces.extend(self.piece(element));
        }
        pieces
    }

    /// An element of the design system around some pieces.
    fn around(&mut self, element: &'static str, attributes: &str, children: &'v [Element]) -> Vec<Jsx> {
        self.imports.insert(element);
        let inside = self.pieces(children);
        vec![Jsx::tag(element, attributes, inside)]
    }

    /// A piece.
    fn piece(&mut self, element: &'v Element) -> Vec<Jsx> {
        match element {
            Element::Stack { children } => self.around("Stack", "spacing={1}", children),
            Element::Row { children } => self.around(
                "Stack",
                "direction=\"row\" spacing={1} sx={{ alignItems: \"center\" }}",
                children,
            ),
            Element::Heading { level, children } => self.around(
                "Typography",
                &format!("variant=\"h{level}\" component=\"h{level}\""),
                children,
            ),
            Element::Text { quiet, children } => {
                let look = if *quiet {
                    "variant=\"body2\" color=\"text.secondary\""
                } else {
                    "variant=\"body1\""
                };
                self.around("Typography", look, children)
            }
            Element::List { children } => self.around("List", "", children),
            Element::Item { children } => self.around("ListItem", "sx={{ gap: 1 }}", children),
            Element::Table { rows } => self.table(rows),
            Element::Cells { head: _, cells } => self.cells(cells),
            Element::Literal { text } => vec![Jsx::Leaf(format!("{{{text:?}}}"))],
            Element::Message { key, values } => {
                let text = self.message(key, values);
                vec![Jsx::Leaf(format!("{{{text}}}"))]
            }
            Element::Value { path, html } => {
                let (value, _) = self.value(path, Kind::Text);
                if *html {
                    self.takes("@kampus/web/host/client", "RichText");
                    vec![Jsx::Leaf(format!("<RichText html={{{value}}} />"))]
                } else {
                    vec![Jsx::Leaf(format!("{{{value}}}"))]
                }
            }
            Element::Link { to, children } => self.link(to, children),
            Element::Button {
                action,
                main,
                children,
            } => self.button(action.as_deref(), *main, children),
            Element::Badge { children } => {
                self.takes("@kampus/ui", "StatusBadge");
                let label = self.text(children);
                vec![Jsx::Leaf(format!("<StatusBadge label={{{label}}} />"))]
            }
            Element::Icon { name } => {
                self.takes("@kampus/ui", "Icon");
                vec![Jsx::Leaf(format!("<Icon name=\"{name}\" size=\"small\" />"))]
            }
            Element::Notice { tone, children } => {
                self.around("Alert", &format!("severity=\"{tone}\""), children)
            }
            Element::Each { path, children } => self.each(path, children),
            Element::Without { path, children } => self.without(path, children),
            Element::View { name } => self.view(name),
            Element::Pending { what } => vec![pending(what)],
        }
    }

    /// A table: its head and its rows.
    fn table(&mut self, rows: &'v [Element]) -> Vec<Jsx> {
        self.imports.extend(["Table", "TableContainer"]);
        let (head, body): (Vec<&Element>, Vec<&Element>) = rows
            .iter()
            .partition(|r| matches!(r, Element::Cells { head: true, .. }));
        let mut parts = Vec::new();
        for (part, rows) in [("TableHead", head), ("TableBody", body)] {
            if !rows.is_empty() {
                self.imports.insert(part);
                let rows = rows.into_iter().flat_map(|r| self.piece(r)).collect();
                parts.push(Jsx::tag(part, "", rows));
            }
        }
        vec![Jsx::tag(
            "TableContainer",
            "",
            vec![Jsx::tag("Table", "size=\"small\"", parts)],
        )]
    }

    /// A row of a table.
    fn cells(&mut self, cells: &'v [Element]) -> Vec<Jsx> {
        self.imports.extend(["TableCell", "TableRow"]);
        let cells = cells
            .iter()
            .map(|cell| {
                let inside = match cell {
                    Element::Stack { children } => self.pieces(children),
                    other => self.piece(other),
                };
                Jsx::tag("TableCell", "", inside)
            })
            .collect();
        vec![Jsx::tag("TableRow", "", cells)]
    }

    /// A text of the plugin, as an expression.
    fn message(&mut self, key: &str, values: &[(String, String)]) -> String {
        self.speaks = true;
        if values.is_empty() {
            return format!("t(\"{key}\")");
        }
        let values: Vec<String> = values
            .iter()
            .map(|(named, path)| {
                let kind = if named == "n" { Kind::Number } else { Kind::Text };
                format!("{named}: {}", self.value(path, kind).0)
            })
            .collect();
        format!("t(\"{key}\", {{ {} }})", values.join(", "))
    }

    /// Some pieces as the text of an attribute: what is not a text is left out.
    fn text(&mut self, children: &'v [Element]) -> String {
        let mut parts: Vec<(String, bool)> = Vec::new();
        for child in children {
            match child {
                Element::Literal { text } => parts.push((text.clone(), false)),
                Element::Message { key, values } => parts.push((self.message(key, values), true)),
                Element::Value { path, .. } => {
                    let (value, kind) = self.value(path, Kind::Text);
                    let value = if kind == Kind::Text {
                        value
                    } else {
                        format!("String({value})")
                    };
                    parts.push((value, true));
                }
                other => {
                    let inside = self.text(other.inside());
                    if inside != "\"\"" {
                        parts.push((inside, true));
                    }
                }
            }
        }
        match parts.as_slice() {
            [] => "\"\"".to_owned(),
            [(code, true)] => code.clone(),
            [(text, false)] => format!("{text:?}"),
            parts => {
                let inside: Vec<String> = parts
                    .iter()
                    .map(|(part, is_code)| {
                        if *is_code {
                            format!("${{{part}}}")
                        } else {
                            part.replace('`', "'")
                        }
                    })
                    .collect();
                format!("`{}`", inside.join(""))
            }
        }
    }

    /// A link. The address of a page of the plugin is a value of its data, since its pages have others now.
    fn link(&mut self, to: &'v [Element], children: &'v [Element]) -> Vec<Jsx> {
        self.imports.extend(["Link", "NextLink"]);
        let page = to.iter().find_map(|piece| match piece {
            Element::Literal { text } => text.split(".php").next().filter(|p| p.len() < text.len()),
            _ => None,
        });
        let address = match page {
            Some(page) => {
                let page = page.rsplit('/').next().unwrap_or(page);
                self.value(&format!("{}_href", name::snake(page)), Kind::Text).0
            }
            None => self.text(to),
        };
        let inside = self.pieces(children);
        vec![Jsx::tag(
            "Link",
            &format!("component={{NextLink}} href={{{address}}}"),
            inside,
        )]
    }

    /// A button, which waits for what it does.
    fn button(&mut self, action: Option<&str>, main: bool, children: &'v [Element]) -> Vec<Jsx> {
        self.takes("@kampus/ui", "Button");
        let look = if main {
            "variant=\"filled\" disabled"
        } else {
            "disabled"
        };
        let mut inside = self.pieces(children);
        let what = match action {
            Some(action) => {
                format!("what the button \"{action}\" does, in a component of the browser with `useAction`")
            }
            None => "what this button does, in a component of the browser with `useAction`".to_owned(),
        };
        inside.insert(0, pending(&what));
        vec![Jsx::tag("Button", look, inside)]
    }

    /// The pieces of each element of a list, or those that show when something holds.
    fn each(&mut self, path: &'v str, children: &'v [Element]) -> Vec<Jsx> {
        let section = self.section(path, children);
        let example = self.example(path);
        match section {
            Section::Holds => {
                let (value, _) = self.value(path, Kind::Flag);
                let inside = Jsx::one(self.pieces(children));
                vec![Jsx::Around {
                    open: format!("{{{value} ? ("),
                    inside: vec![inside],
                    close: ") : null}".to_owned(),
                }]
            }
            Section::Group => {
                let optional = Group {
                    optional: true,
                    ..Group::default()
                };
                let (value, _) = self.value(path, Kind::Group(optional));
                self.scopes.push(Scope {
                    variable: value.clone(),
                    group: Group::default(),
                    example,
                    single: false,
                });
                let inside = Jsx::one(self.pieces(children));
                let mut group = self.scopes.pop().map_or_default(|s| s.group);
                group.optional = true;
                self.value(path, Kind::Group(group));
                vec![Jsx::Around {
                    open: format!("{{{value} ? ("),
                    inside: vec![inside],
                    close: ") : null}".to_owned(),
                }]
            }
            Section::Values | Section::Groups => {
                self.list(path, children, example, section == Section::Values)
            }
        }
    }

    /// The pieces of each element of a list.
    fn list(
        &mut self,
        path: &str,
        children: &'v [Element],
        example: Option<&'v Value>,
        single: bool,
    ) -> Vec<Jsx> {
        let deep = self
            .scopes
            .iter()
            .filter(|s| s.variable.starts_with("item"))
            .count();
        let variable = if deep == 0 {
            "item".to_owned()
        } else {
            format!("item{}", deep + 1)
        };
        let first = example.and_then(|e| e.get(0));
        self.scopes.push(Scope {
            variable: variable.clone(),
            group: Group::default(),
            example: first,
            single,
        });
        let inside = Jsx::one(self.pieces(children));
        let named = !single && first.is_some_and(|f| f.get("id").is_some());
        if named {
            self.value("id", Kind::Text);
        }
        let group = self.scopes.pop().map_or_default(|s| s.group);
        let kind = if single {
            first.map_or(Kind::Text, data::of_example)
        } else {
            Kind::Group(group)
        };
        let (value, _) = self.value(path, Kind::List(Box::new(kind)));
        let (given, key) = if named {
            (variable.clone(), format!("key={{{variable}.id}}"))
        } else {
            (
                format!("{variable}, at{}", deep_mark(deep)),
                format!("key={{at{}}}", deep_mark(deep)),
            )
        };
        let inside = if inside.is_element() {
            inside.with(&key)
        } else {
            self.imports.insert("Fragment");
            Jsx::tag("Fragment", &key, vec![inside])
        };
        vec![Jsx::Around {
            open: format!("{{{value}.map(({given}) => ("),
            inside: vec![inside],
            close: "))}".to_owned(),
        }]
    }

    /// The pieces that show when a value is empty.
    fn without(&mut self, path: &'v str, children: &'v [Element]) -> Vec<Jsx> {
        let mut of = Section::Holds;
        for element in &self.view.root {
            element.visit(&mut |e| {
                if let Element::Each { path: same, children } = e
                    && same == path
                {
                    of = self.section(path, children);
                }
            });
        }
        let is_list = matches!(of, Section::Values | Section::Groups)
            || self.example(path).is_some_and(Value::is_array);
        let holds = if is_list {
            let (value, _) = self.value(path, Kind::List(Box::new(Kind::Text)));
            format!("{value}.length === 0")
        } else {
            let (value, _) = self.value(path, Kind::Flag);
            format!("!{value}")
        };
        let inside = Jsx::one(self.pieces(children));
        vec![Jsx::Around {
            open: format!("{{{holds} ? ("),
            inside: vec![inside],
            close: ") : null}".to_owned(),
        }]
    }

    /// Another view of the plugin, with the data of where it is.
    fn view(&mut self, named: &str) -> Vec<Jsx> {
        let Some(reads) = self.known.get(named) else {
            return vec![pending(&format!(
                "the view {named}, which the plugin does not have"
            ))];
        };
        let component = name::pascal(named);
        if named != self.view.name {
            self.takes(&format!("./{component}"), &component);
        }
        if !reads {
            return vec![Jsx::Leaf(format!("<{component} />"))];
        }
        let near = self.scopes.iter().rposition(|s| !s.single).unwrap_or(0);
        let variables: Vec<String> = self.scopes[..=near]
            .iter()
            .filter(|s| !s.single)
            .map(|s| s.variable.clone())
            .collect();
        let itself = near == 0 && named == self.view.name;
        let data = format!("{component}Data");
        let pair = (format!("{}Data", name::pascal(&self.view.name)), data.clone());
        let is_round = near == 0 && self.rounds.contains(&pair);
        if is_round {
            self.takes(&format!("./{component}"), &format!("type {data}"));
        } else if !itself {
            self.scopes[near].group.with.insert(data.clone());
        }
        let mut given = match variables.as_slice() {
            [only] => only.clone(),
            several => {
                let spread: Vec<String> = several.iter().map(|v| format!("...{v}")).collect();
                format!("{{ {} }}", spread.join(", "))
            }
        };
        if is_round {
            given.push_str(&format!(" as {data}"));
        }
        vec![Jsx::Leaf(format!("<{component} data={{{given}}} />"))]
    }

    /// What a section stands for here.
    fn section(&self, path: &str, children: &[Element]) -> Section {
        let outer = self
            .scopes
            .iter()
            .flat_map(|s| s.group.fields.keys().map(String::as_str))
            .collect();
        data::section(path, children, self.example(path), &outer)
    }

    /// The scope that has a path: the nearest one known to have it, or else the nearest one.
    fn scope(&self, path: &str) -> usize {
        let head = data::head(path);
        self.scopes
            .iter()
            .rposition(|s| {
                s.group.fields.contains_key(head) || s.example.is_some_and(|e| e.get(head).is_some())
            })
            .or_else(|| self.scopes.iter().rposition(|s| !s.single))
            .unwrap_or(0)
    }

    /// The example of a path.
    fn example(&self, path: &str) -> Option<&'v Value> {
        let mut example = self.scopes[self.scope(path)].example?;
        for part in path.split('.') {
            example = example.get(part)?;
        }
        Some(example)
    }

    /// The expression of a value, and its type: that of its example, or the one its use says.
    fn value(&mut self, path: &str, otherwise: Kind) -> (String, Kind) {
        if path == "." {
            let last = self.scopes.last();
            let variable = last.map_or("data", |s| s.variable.as_str()).to_owned();
            let kind = last.and_then(|s| s.example).map_or(Kind::Text, data::of_example);
            return (variable, kind);
        }
        let names_a_row = path
            .rsplit('.')
            .next()
            .is_some_and(|last| last == "id" || last.ends_with("_id"));
        let kind = match (self.example(path), otherwise) {
            (_, Kind::Text | Kind::Number) if names_a_row => Kind::Text,
            (Some(example), Kind::Flag | Kind::Text | Kind::Number) => data::of_example(example),
            (_, otherwise) => otherwise,
        };
        let at = self.scope(path);
        let scope = &mut self.scopes[at];
        let parts: Vec<&str> = path.split('.').collect();
        scope.group.note(&parts, kind.clone());
        (format!("{}.{path}", scope.variable), kind)
    }
}

/// The number after the names of an element of a list inside others.
fn deep_mark(deep: usize) -> String {
    if deep == 0 {
        String::new()
    } else {
        (deep + 1).to_string()
    }
}

/// What a person has to finish, where it goes.
fn pending(what: &str) -> Jsx {
    Jsx::Leaf(format!("{{/* Left to do: {}. */}}", what.replace("*/", "")))
}

/// Whether a piece is words in a line.
fn is_words(element: &Element) -> bool {
    matches!(
        element,
        Element::Literal { .. }
            | Element::Message { .. }
            | Element::Value { html: false, .. }
            | Element::Link { .. }
    )
}

/// The type of the data of a view.
fn interface(component: &str, group: &Group) -> String {
    let extends = if group.with.is_empty() {
        String::new()
    } else {
        format!(
            " extends {}",
            group.with.iter().cloned().collect::<Vec<_>>().join(", ")
        )
    };
    let mut text =
        format!("/** What `{component}` shows. */\nexport interface {component}Data{extends} {{\n");
    for (named, kind) in &group.fields {
        text.push_str(&format!("  {};\n", data::field(named, kind)));
    }
    text.push_str("}\n\n");
    text
}
