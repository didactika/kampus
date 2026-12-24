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

//! The type of the data a view reads, worked out from the example its template gives and from how it uses each value.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::model::Element;

/// The type of a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Kind {
    /// Yes or no.
    Flag,
    /// A text.
    Text,
    /// A number.
    Number,
    /// The same thing several times.
    List(Box<Kind>),
    /// Several values.
    Group(Group),
}

/// Values by name, and the views that read the same ones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Group {
    /// The values.
    pub(super) fields: BTreeMap<String, Kind>,
    /// The names of the types of the views inside.
    pub(super) with: BTreeSet<String>,
    /// Whether it may be missing.
    pub(super) optional: bool,
}

impl Group {
    /// Notes a value under a path; what is known of it stays when it says more.
    pub(super) fn note(&mut self, path: &[&str], kind: Kind) {
        match path {
            [] => {}
            [last] => {
                let known = self.fields.get_mut(*last);
                match (known, kind) {
                    (Some(Kind::Group(old)), Kind::Group(new)) => old.merge(new),
                    (Some(Kind::List(old)), Kind::List(new)) => match (old.as_mut(), *new) {
                        (Kind::Group(old), Kind::Group(new)) => old.merge(new),
                        (old, new) if *old == Kind::Text => *old = new,
                        _ => {}
                    },
                    (Some(old), new) if rank(&new) > rank(old) => *old = new,
                    (Some(_), _) => {}
                    (None, new) => {
                        self.fields.insert((*last).to_owned(), new);
                    }
                }
            }
            [first, rest @ ..] => {
                let inside = self
                    .fields
                    .entry((*first).to_owned())
                    .or_insert_with(|| Kind::Group(Self::default()));
                if !matches!(inside, Kind::Group(_)) {
                    *inside = Kind::Group(Self::default());
                }
                if let Kind::Group(group) = inside {
                    group.note(rest, kind);
                }
            }
        }
    }

    /// Adds what is known of the same group somewhere else.
    fn merge(&mut self, other: Self) {
        for (name, kind) in other.fields {
            self.note(&[name.as_str()], kind);
        }
        self.with.extend(other.with);
        self.optional |= other.optional;
    }

    /// Whether nothing is read of it.
    pub(super) fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.with.is_empty()
    }

    /// The names of the types of the views inside, at any depth.
    pub(super) fn all_with(&self) -> BTreeSet<String> {
        let mut all = self.with.clone();
        for kind in self.fields.values() {
            let mut kind = kind;
            while let Kind::List(inside) = kind {
                kind = inside;
            }
            if let Kind::Group(group) = kind {
                all.extend(group.all_with());
            }
        }
        all
    }

    /// Its type as TypeScript writes it, on one line.
    pub(super) fn show(&self) -> String {
        let mut parts = Vec::new();
        if !self.fields.is_empty() {
            let fields: Vec<String> = self.fields.iter().map(|(name, kind)| field(name, kind)).collect();
            parts.push(format!("{{ {} }}", fields.join("; ")));
        }
        parts.extend(self.with.iter().cloned());
        if parts.is_empty() {
            "object".to_owned()
        } else {
            parts.join(" & ")
        }
    }
}

/// How much a type says.
fn rank(kind: &Kind) -> u8 {
    match kind {
        Kind::Flag => 0,
        Kind::Text => 1,
        Kind::Number => 2,
        Kind::List(_) | Kind::Group(_) => 3,
    }
}

/// A field of a type.
pub(super) fn field(name: &str, kind: &Kind) -> String {
    let missing = if matches!(kind, Kind::Group(group) if group.optional) {
        "?"
    } else {
        ""
    };
    format!("readonly {name}{missing}: {}", kind.show())
}

impl Kind {
    /// Its type as TypeScript writes it.
    fn show(&self) -> String {
        match self {
            Self::Flag => "boolean".to_owned(),
            Self::Text => "string".to_owned(),
            Self::Number => "number".to_owned(),
            Self::List(inside) => format!("readonly ({})[]", inside.show()).replace("(string)", "string"),
            Self::Group(group) => group.show(),
        }
    }
}

/// The type of an example.
pub(super) fn of_example(example: &Value) -> Kind {
    match example {
        Value::Bool(_) => Kind::Flag,
        Value::Number(_) => Kind::Number,
        Value::Array(items) => Kind::List(Box::new(items.first().map_or(Kind::Text, of_example))),
        Value::Object(_) => Kind::Group(Group::default()),
        Value::String(_) | Value::Null => Kind::Text,
    }
}

/// What a section of a template stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    /// Its pieces show when a value holds.
    Holds,
    /// Its pieces show once, with the values of a group.
    Group,
    /// Its pieces show for each element of a list, which are single values.
    Values,
    /// Its pieces show for each element of a list, which are groups.
    Groups,
}

/// What a section stands for, from the example of its value or else from its name and what its pieces read.
pub(super) fn section(
    path: &str,
    children: &[Element],
    example: Option<&Value>,
    outer: &BTreeSet<&str>,
) -> Section {
    match example {
        Some(Value::Array(items)) => {
            return if items.first().is_some_and(Value::is_object) {
                Section::Groups
            } else {
                Section::Values
            };
        }
        Some(Value::Object(_)) => return Section::Group,
        Some(_) => return Section::Holds,
        None => {}
    }
    let last = path.rsplit('.').next().unwrap_or(path);
    let asks = ["has", "show"].iter().any(|start| last.starts_with(start))
        || (["is", "can"].iter().any(|start| last.starts_with(start)) && !last.ends_with('s'));
    if asks {
        return Section::Holds;
    }
    let mut read = BTreeSet::new();
    paths(children, &mut read);
    if read.contains(".") {
        Section::Values
    } else if read.iter().any(|p| p != path && !outer.contains(head(p))) {
        Section::Groups
    } else {
        Section::Holds
    }
}

/// The first name of a path.
pub(super) fn head(path: &str) -> &str {
    path.split('.').next().unwrap_or(path)
}

/// The paths some pieces read, those inside other sections too.
pub(super) fn paths(children: &[Element], read: &mut BTreeSet<String>) {
    for child in children {
        child.visit(&mut |element| match element {
            Element::Value { path, .. } | Element::Each { path, .. } | Element::Without { path, .. } => {
                read.insert(path.clone());
            }
            Element::Message { values, .. } => read.extend(values.iter().map(|(_, path)| path.clone())),
            _ => {}
        });
    }
}
