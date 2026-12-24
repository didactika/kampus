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

//! What is known of the variables at a point of a function, and what is left of it where several ways meet: only what all
//! of them agree on.

use std::collections::{BTreeMap, BTreeSet};

use super::out::rests_on;
use super::value::{Code, Seen, Ty};

/// The fields of a record that is being put together, by the names they had.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Fields {
    /// Each field.
    pub(super) list: Vec<(String, Held)>,
}

impl Fields {
    /// A field.
    pub(super) fn get(&self, name: &str) -> Option<&Held> {
        self.list.iter().find(|(n, _)| n == name).map(|(_, h)| h)
    }

    /// Gives a value to a field.
    pub(super) fn set(&mut self, name: &str, held: Held) {
        match self.list.iter_mut().find(|(n, _)| n == name) {
            Some((_, old)) => *old = held,
            None => self.list.push((name.to_owned(), held)),
        }
    }

    /// Whether it is known which fields it has and what each one holds.
    pub(super) fn sure(&self) -> bool {
        self.list.iter().all(|(_, held)| match held {
            Held::Unsure => false,
            Held::Fields(fields) => fields.sure(),
            _ => true,
        })
    }

    /// Keeps only what another state of the same record says too.
    fn agree(&mut self, other: &Self) {
        for (name, held) in &mut self.list {
            match (&mut *held, other.get(name)) {
                (Held::Fields(mine), Some(Held::Fields(theirs))) => mine.agree(theirs),
                (mine, Some(theirs)) if mine == theirs => {}
                _ => *held = Held::Unsure,
            }
        }
        for (name, _) in &other.list {
            if self.get(name).is_none() {
                self.list.push((name.clone(), Held::Unsure));
            }
        }
    }

    /// Forgets the values written with a name that holds something else from now on.
    fn disturb(&mut self, name: &str) {
        for (_, held) in &mut self.list {
            match held {
                Held::Fields(fields) => fields.disturb(name),
                Held::Value(code) | Held::Thing(code) if rests_on(&code.text, name) => *held = Held::Unsure,
                _ => {}
            }
        }
    }
}

/// What a variable holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Held {
    /// A value.
    Value(Code),
    /// A record that is being put together, which is only written when it is used.
    Fields(Fields),
    /// An event of the plugin before it is published, by its position, with what it is made with.
    Event(usize, Fields),
    /// A notification before it is sent.
    Message(Fields),
    /// A cache of the plugin, by its constant.
    Cache(String),
    /// Somebody or something of which only its identifier is used.
    Thing(Code),
    /// The event a listener receives, with the properties all the events it may be have, each with its field in the
    /// payload; empty for the object of the event.
    Heard(Vec<(String, String)>),
    /// What a field of a record has depends on what ran before, or whether the record has it.
    Unsure,
}

/// A variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Variable {
    /// What it holds.
    pub(super) held: Held,
    /// Its number, when a statement gave it its name.
    pub(super) number: Option<usize>,
    /// The block its name is of.
    pub(super) depth: usize,
    /// The block it was given its value in.
    pub(super) home: usize,
}

impl Variable {
    /// Whether a block gave it a second name when it saw that it was there: what is given to that name is not given to it.
    pub(super) const fn is_shade(&self) -> bool {
        self.home < self.depth
    }
}

/// What every value a variable held so far has in common.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Slot {
    /// Its type.
    pub(super) ty: Ty,
    /// Whether it changes.
    pub(super) changes: bool,
    /// What is known of it.
    pub(super) seen: Seen,
}

/// What is known at a point of the function.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Known {
    /// Its variables.
    pub(super) variables: BTreeMap<String, Variable>,
    /// What was found to be there, by its path.
    pub(super) there: BTreeMap<String, Code>,
    /// The columns changed in each row that was read.
    pub(super) changed: BTreeMap<String, BTreeSet<String>>,
}

impl Known {
    /// Forgets what was found of a variable.
    pub(super) fn forget_found(&mut self, php: &str) {
        self.there.retain(|path, _| {
            path.strip_prefix(php)
                .is_none_or(|rest| !rest.is_empty() && !rest.starts_with("->"))
        });
        self.changed.remove(php);
    }

    /// Forgets a variable: nothing that reads it is certain from here on.
    pub(super) fn forget(&mut self, php: &str) {
        self.forget_found(php);
        self.variables.remove(php);
    }

    /// Keeps only what holds too where other ways that come to the same point end.
    pub(super) fn agree(&mut self, ways: &[Self]) {
        for other in ways {
            let mut gone = Vec::new();
            for (php, variable) in &mut self.variables {
                let Some(there) = other.variables.get(php) else {
                    gone.push(php.clone());
                    continue;
                };
                if there == variable || there.is_shade() {
                    continue;
                }
                match (&mut variable.held, &there.held) {
                    (Held::Value(mine), Held::Value(theirs))
                        if variable.number.is_some() && variable.number == there.number =>
                    {
                        if mine.course != theirs.course {
                            mine.course = None;
                        }
                    }
                    (Held::Fields(mine), Held::Fields(theirs))
                    | (Held::Message(mine), Held::Message(theirs)) => {
                        mine.agree(theirs);
                    }
                    (Held::Event(one, mine), Held::Event(another, theirs)) if one == another => {
                        mine.agree(theirs);
                    }
                    _ => gone.push(php.clone()),
                }
            }
            for php in gone {
                self.forget(&php);
            }
            for (php, columns) in &other.changed {
                if self.variables.contains_key(php) {
                    self.changed
                        .entry(php.clone())
                        .or_default()
                        .extend(columns.iter().cloned());
                }
            }
            self.there
                .retain(|path, code| other.there.get(path) == Some(code));
        }
    }

    /// Forgets what was written with a name that holds something else from now on.
    pub(super) fn disturb(&mut self, name: &str) {
        let mut gone = Vec::new();
        for (php, variable) in &mut self.variables {
            match &mut variable.held {
                Held::Fields(fields) | Held::Event(_, fields) | Held::Message(fields) => fields.disturb(name),
                Held::Value(code) | Held::Thing(code) => {
                    if variable.number.is_none() && rests_on(&code.text, name) {
                        gone.push(php.clone());
                    }
                    if code.course.as_ref().is_some_and(|c| rests_on(&c.text, name)) {
                        code.course = None;
                    }
                }
                Held::Cache(_) | Held::Heard(_) | Held::Unsure => {}
            }
        }
        for php in gone {
            self.forget(&php);
        }
    }
}
