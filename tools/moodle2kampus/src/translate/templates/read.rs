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

//! A template read as a tree of tags, sections and values. A section that opens a tag and leaves it to another one to
//! close is told as such: a tree has no place for it.

/// A piece of the value of an attribute, or of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Piece {
    /// Fixed text.
    Text(String),
    /// A value.
    Value(String),
    /// A helper with what is inside it, as it is written.
    Helper(String, String),
}

/// A node of a template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Node {
    /// Fixed text.
    Text(String),
    /// A value, and whether it is HTML.
    Value(String, bool),
    /// The nodes for each element, or for when the value is empty.
    Section {
        /// The value.
        path: String,
        /// Whether they are for when it is empty.
        inverted: bool,
        /// The nodes.
        children: Vec<Node>,
    },
    /// Another template.
    Partial(String),
    /// A helper, with what is inside it as it is written.
    Helper(String, String),
    /// An element of HTML.
    Tag {
        /// Its name.
        name: String,
        /// Its attributes.
        attributes: Vec<(String, Vec<Piece>)>,
        /// The nodes inside.
        children: Vec<Node>,
    },
}

/// A template read.
#[derive(Debug, Default)]
pub(super) struct Template {
    /// Its nodes.
    pub(super) nodes: Vec<Node>,
    /// Its first comment.
    pub(super) comment: String,
    /// Whether a tag and a section cross.
    pub(super) crossed: bool,
}

/// The helpers of the platform.
const HELPERS: &[&str] = &["str", "cleanstr", "pix", "js", "quote", "shortentext", "userdate"];

/// The elements that hold nothing.
const EMPTY: &[&str] = &[
    "br", "hr", "img", "input", "link", "meta", "source", "wbr", "col", "area",
];

/// Something open: a tag or a section, with the nodes before it.
struct Open {
    /// The node, without its children.
    node: Node,
    /// The nodes of whoever holds it, so far.
    before: Vec<Node>,
}

impl Open {
    /// Whether it is closed by a name.
    fn is(&self, section: bool, named: &str) -> bool {
        match &self.node {
            Node::Section { path, .. } => section && path == named,
            Node::Tag { name, .. } => !section && name == named,
            _ => false,
        }
    }
}

/// Reads a template.
pub(super) struct Reader<'t> {
    /// What is left of it.
    rest: &'t str,
    /// What is open.
    open: Vec<Open>,
    /// The nodes where the reader is.
    nodes: Vec<Node>,
    /// What it reads.
    template: Template,
}

impl<'t> Reader<'t> {
    /// Reads the whole of it.
    pub(super) fn read(text: &'t str) -> Template {
        let mut reader = Reader {
            rest: text,
            open: Vec::new(),
            nodes: Vec::new(),
            template: Template::default(),
        };
        while !reader.rest.is_empty() {
            reader.step();
        }
        while !reader.open.is_empty() {
            reader.template.crossed = true;
            reader.close_last();
        }
        reader.template.nodes = reader.nodes;
        reader.template
    }

    /// Reads the next thing.
    fn step(&mut self) {
        if self.rest.starts_with("{{") {
            self.mustache();
        } else if let Some(after) = self.rest.strip_prefix("<!--") {
            self.rest = after.split_once("-->").map_or("", |(_, rest)| rest);
        } else if self.rest.starts_with("</") {
            let (inside, rest) = self.rest[2..].split_once('>').unwrap_or((&self.rest[2..], ""));
            self.rest = rest;
            self.close(false, &inside.trim().to_ascii_lowercase());
        } else if self.rest.starts_with('<') && self.rest[1..].starts_with(|c: char| c.is_ascii_alphabetic())
        {
            self.tag();
        } else {
            let skip = usize::from(self.rest.starts_with('<'));
            let end = [self.rest[skip..].find("{{"), self.rest[skip..].find('<')]
                .into_iter()
                .flatten()
                .min()
                .map_or(self.rest.len(), |end| end + skip);
            let end = if end == 0 { self.rest.len() } else { end };
            self.nodes.push(Node::Text(self.rest[..end].to_owned()));
            self.rest = &self.rest[end..];
        }
    }

    /// Reads a tag of the template language.
    fn mustache(&mut self) {
        match marked(self.rest) {
            Mark::Comment(text, rest) => {
                if self.template.comment.is_empty() {
                    text.clone_into(&mut self.template.comment);
                }
                self.rest = rest;
            }
            Mark::Value(path, html, rest) => {
                self.nodes.push(Node::Value(path.to_owned(), html));
                self.rest = rest;
            }
            Mark::Open(path, inverted, rest) => {
                if !inverted && HELPERS.contains(&path) {
                    let (inside, rest) = until(rest, path);
                    self.nodes.push(Node::Helper(path.to_owned(), inside.to_owned()));
                    self.rest = rest;
                } else {
                    self.rest = rest;
                    self.start(Node::Section {
                        path: path.to_owned(),
                        inverted,
                        children: Vec::new(),
                    });
                }
            }
            Mark::Close(path, rest) => {
                self.rest = rest;
                self.close(true, path);
            }
            Mark::Partial(name, rest) => {
                self.nodes.push(Node::Partial(name.to_owned()));
                self.rest = rest;
            }
        }
    }

    /// Reads a tag of HTML with its attributes.
    fn tag(&mut self) {
        let text = &self.rest[1..];
        let end = text
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(text.len());
        let name = text[..end].to_ascii_lowercase();
        let mut rest = &text[end..];
        let mut attributes: Vec<(String, Vec<Piece>)> = Vec::new();
        let mut closed = false;
        loop {
            rest = rest.trim_start();
            if rest.is_empty() {
                break;
            }
            if let Some(after) = rest.strip_prefix('>') {
                rest = after;
                break;
            }
            if let Some(after) = rest.strip_prefix('/') {
                closed = after.starts_with('>');
                rest = after;
                continue;
            }
            if rest.starts_with("{{") {
                rest = match marked(rest) {
                    Mark::Open(path, false, after) if HELPERS.contains(&path) => until(after, path).1,
                    Mark::Comment(_, after)
                    | Mark::Value(_, _, after)
                    | Mark::Open(_, _, after)
                    | Mark::Close(_, after)
                    | Mark::Partial(_, after) => after,
                };
                continue;
            }
            let end = rest
                .find(|c: char| c.is_whitespace() || c == '=' || c == '>' || c == '/' || c == '{')
                .unwrap_or(rest.len());
            if end == 0 {
                rest = rest
                    .get(rest.chars().next().map_or(1, char::len_utf8)..)
                    .unwrap_or("");
                continue;
            }
            let attribute = rest[..end].to_ascii_lowercase();
            rest = rest[end..].trim_start();
            let mut value = Vec::new();
            if let Some(after) = rest.strip_prefix('=') {
                let after = after.trim_start();
                let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''));
                let (inside, left) = match quote {
                    Some(quote) => quoted(&after[1..], quote),
                    None => after.split_at(
                        after
                            .find(|c: char| c.is_whitespace() || c == '>')
                            .unwrap_or(after.len()),
                    ),
                };
                value = pieces(inside);
                rest = left;
            }
            attributes.push((attribute, value));
        }
        self.rest = rest;
        if matches!(name.as_str(), "script" | "style") {
            let end = format!("</{name}>");
            self.rest = self.rest.split_once(end.as_str()).map_or("", |(_, rest)| rest);
            return;
        }
        let empty = closed || EMPTY.contains(&name.as_str());
        let node = Node::Tag {
            name,
            attributes,
            children: Vec::new(),
        };
        if empty {
            self.nodes.push(node);
        } else {
            self.start(node);
        }
    }

    /// Opens a node.
    fn start(&mut self, node: Node) {
        let before = std::mem::take(&mut self.nodes);
        self.open.push(Open { node, before });
    }

    /// Closes the last node that is open.
    fn close_last(&mut self) {
        let Some(open) = self.open.pop() else { return };
        let inside = std::mem::replace(&mut self.nodes, open.before);
        let mut node = open.node;
        if let Node::Section { children, .. } | Node::Tag { children, .. } = &mut node {
            *children = inside;
        }
        self.nodes.push(node);
    }

    /// Closes the nearest node of a name, and what is open inside it.
    fn close(&mut self, section: bool, named: &str) {
        let Some(position) = self.open.iter().rposition(|o| o.is(section, named)) else {
            self.template.crossed = true;
            return;
        };
        let inside = &self.open[position + 1..];
        let optional = |o: &Open| matches!(&o.node, Node::Tag { name, .. } if matches!(name.as_str(), "li" | "p" | "td" | "th" | "tr" | "option" | "dt" | "dd"));
        if !inside.iter().all(optional) {
            self.template.crossed = true;
        }
        while self.open.len() > position {
            self.close_last();
        }
    }
}

/// A tag of the template language, with what comes after it.
enum Mark<'t> {
    /// A comment.
    Comment(&'t str, &'t str),
    /// A value, and whether it is HTML.
    Value(&'t str, bool, &'t str),
    /// The beginning of a section, and whether it is for when the value is empty.
    Open(&'t str, bool, &'t str),
    /// The end of a section.
    Close(&'t str, &'t str),
    /// Another template.
    Partial(&'t str, &'t str),
}

/// Reads the tag a text starts with.
fn marked(text: &str) -> Mark<'_> {
    let inside = &text[2..];
    if let Some(raw) = inside.strip_prefix('{') {
        let (path, rest) = raw.split_once("}}}").unwrap_or((raw, ""));
        return Mark::Value(path.trim(), true, rest);
    }
    let (tag, rest) = inside.split_once("}}").unwrap_or((inside, ""));
    let mut letters = tag.chars();
    let first = letters.next();
    let named = letters.as_str().trim();
    match first {
        Some('!') => Mark::Comment(named, rest),
        Some('#' | '$' | '<') => Mark::Open(named, false, rest),
        Some('^') => Mark::Open(named, true, rest),
        Some('/') => Mark::Close(named, rest),
        Some('>') => Mark::Partial(named, rest),
        Some('&') => Mark::Value(named, true, rest),
        _ => Mark::Value(tag.trim(), false, rest),
    }
}

/// What is inside a section, and what comes after it.
fn until<'t>(text: &'t str, named: &str) -> (&'t str, &'t str) {
    let mut from = 0;
    while let Some(start) = text[from..].find("{{/") {
        let start = from + start;
        let (name, rest) = text[start + 3..].split_once("}}").unwrap_or(("", ""));
        if name.trim() == named {
            return (&text[..start], rest);
        }
        from = start + 3;
    }
    (text, "")
}

/// What is between quotes, those inside the tags of the template left out, and what comes after.
fn quoted(text: &str, quote: char) -> (&str, &str) {
    let mut depth = 0_usize;
    let mut before = '\0';
    for (at, c) in text.char_indices() {
        match c {
            '{' if before == '{' => depth += 1,
            '}' if before == '}' => depth = depth.saturating_sub(1),
            _ if c == quote && depth == 0 && !inside_helper(&text[..at]) => {
                return (&text[..at], &text[at + quote.len_utf8()..]);
            }
            _ => {}
        }
        before = c;
    }
    (text, "")
}

/// Whether a text ends inside a helper.
fn inside_helper(text: &str) -> bool {
    HELPERS.iter().any(|h| {
        let opened = text.matches(&format!("{{{{#{h}}}}}")).count();
        opened > text.matches(&format!("{{{{/{h}}}}}")).count()
    })
}

/// The pieces of a text with values.
pub(super) fn pieces(text: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let Some(start) = rest.find("{{") else {
            found.push(Piece::Text(rest.to_owned()));
            break;
        };
        if start > 0 {
            found.push(Piece::Text(rest[..start].to_owned()));
        }
        rest = match marked(&rest[start..]) {
            Mark::Value(path, _, after) => {
                found.push(Piece::Value(path.to_owned()));
                after
            }
            Mark::Open(path, false, after) if HELPERS.contains(&path) => {
                let (inside, after) = until(after, path);
                found.push(Piece::Helper(path.to_owned(), inside.to_owned()));
                after
            }
            Mark::Comment(_, after)
            | Mark::Open(_, _, after)
            | Mark::Close(_, after)
            | Mark::Partial(_, after) => after,
        };
    }
    found
}
