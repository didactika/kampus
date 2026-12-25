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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a type keeps in tables of its own, and goes with its course modules: a plugin says which tables they are and
//! what their columns name, and has from here what its hooks do. Its rows are copied, started again, taken out and
//! brought in with a course module, each with an identifier of its own in the new place and with what it named there.
//!
//! What teachers prepare goes with every copy; what people do goes only when it is taken out with the people, a part at a
//! time, and is what goes away when a course module starts again. A row that needs something that did not come is left
//! out, with those that need it, and one that may be without it forgets it.
//!
//! ```ignore
//! hooks: CourseModuleHooks {
//!     created: Some(|change| KEPT.created(change)),
//!     updated: Some(|change| KEPT.updated(change)),
//!     copied: Some(|copy| KEPT.copied(copy)),
//!     reset: Some(|reset| KEPT.reset(reset)),
//!     export: Some(|export| KEPT.export(export)),
//!     import: Some(|import| KEPT.import(import)),
//!     people: Some(PeopleHooks {
//!         export: |export| KEPT.export_people(export),
//!         import: |import| KEPT.import_people(import),
//!     }),
//!     ..CourseModuleHooks::NONE
//! }
//! ```

mod hooks;
mod people;
mod renew;
mod store;

pub use renew::{Origin, Place, Rows, renew};

/// The tables of a plugin whose rows go with a course module, each after those it refers to as far as they allow it. A
/// table of people always comes after those of people it refers to.
#[derive(Debug, Clone, Copy)]
pub struct KeptRows {
    /// The name of the plugin, which names its schema.
    pub plugin: &'static str,
    /// The tables.
    pub tables: &'static [KeptTable],
    /// The table with one row for each course module, when there is one.
    pub instance: Option<Instance>,
}

/// A table whose rows go with a course module. Its primary key is `id`, an identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptTable {
    /// Its name.
    pub name: &'static str,
    /// The column that says which course module a row goes with: one that names it, or a row that goes with it.
    pub by: &'static str,
    /// Whether its rows are what people did, and not what teachers prepared.
    pub people: bool,
    /// Its columns, but `id`. One that is not here goes nowhere: a new row has what the database gives it.
    pub columns: &'static [KeptColumn],
}

/// A column of a kept table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptColumn {
    /// Its name.
    pub name: &'static str,
    /// Whether every row has it.
    pub required: bool,
    /// What it holds.
    pub holds: Holds,
}

impl KeptColumn {
    /// A column that is the same wherever it goes.
    #[must_use]
    pub const fn value(name: &'static str) -> Self {
        Self::of(name, Holds::Value)
    }

    /// A column every row has.
    #[must_use]
    pub const fn of(name: &'static str, holds: Holds) -> Self {
        Self {
            name,
            required: true,
            holds,
        }
    }

    /// The column, for one a row may be without.
    #[must_use]
    pub const fn optional(self) -> Self {
        Self {
            required: false,
            ..self
        }
    }
}

/// What a column holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// Something that is the same wherever it goes.
    Value,
    /// An exact number, which is taken out as a text so that it stays exact.
    Decimal,
    /// The course of the course module.
    Course,
    /// A row of another of the tables, or of the same.
    Row(&'static str),
    /// Something with an identity of its own, by its kind in [`Identities`](crate::Identities): a person, a group or a
    /// course module.
    Known(&'static str),
    /// A file of an area of the plugin, which the row owns: a copy has one of its own, and one that is brought in is
    /// attached to the row. The plugin names its table in the owner of the area, and a file goes with its row.
    File(&'static str),
    /// A text with format of whoever teaches, kept by [`Activities::keep_content_in`](kampus_activities::Activities) in
    /// the place this names and the row: `question` is that of `question:<id>`. Its files go with it.
    Content(&'static str),
    /// Whoever wrote the row, when it is something teachers prepared: whoever brings it in where they are not.
    Author,
    /// Something only its campus has, such as a scope or a role: it stays in a copy and does not go to another place.
    Campus,
}

/// The rows of a kept table that say their author took part in the course module: a type whose work is one of its tables
/// answers with it who did, in [`TakingPartDeclaration`](kampus_module::TakingPartDeclaration).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TookPart {
    /// The table.
    pub table: &'static str,
    /// The column with the author; a row without one is of nobody.
    pub account: &'static str,
    /// The column with when they did; a row without it is not done yet.
    pub at: &'static str,
    /// A column and the value its rows have, when not all of them count.
    pub only: Option<(&'static str, &'static str)>,
}

/// The table with one row for each course module, made with it.
#[derive(Debug, Clone, Copy)]
pub struct Instance {
    /// The table.
    pub table: &'static str,
    /// The columns that say what the course module does, and follow it when it changes.
    pub follows: &'static [(&'static str, Follows)],
    /// The columns a new row starts with and the database gives no value, each as PostgreSQL reads it.
    pub starts: &'static [(&'static str, &'static str)],
}

/// What a column of the row of a course module follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Follows {
    /// Its title, up to some characters.
    Title(usize),
    /// One of its settings, by its key.
    Setting(&'static str),
    /// One of its settings that is an instant, by its key: nothing while it has none.
    Instant(&'static str),
    /// The instant it last changed.
    Change,
}
