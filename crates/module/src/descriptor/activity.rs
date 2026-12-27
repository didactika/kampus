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
// @package   kampus-module
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a module offers to activities: the types of activity and material it provides, each with the
//! settings its course modules keep, and what happens to what it keeps of its own at each moment of the life of a
//! course module. The activities module registers the types, places course modules of them in sections, and runs that
//! work in the transaction of its own change, so nothing is ever left half done.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::future::Future;
use std::pin::Pin;

use kampus_common::{Result, Timestamp};
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceContext, ValueKind};

/// The version of the contract of activities this build speaks.
pub const ACTIVITY_CONTRACT: u32 = 1;

/// Whether a type is something people do or something they read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityKind {
    /// Something people do: it can have dates, attempts, submissions and grades.
    Activity,
    /// Something people read or open: a page, a file, a link.
    Material,
}

impl ActivityKind {
    /// The kind as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Activity => "activity",
            Self::Material => "material",
        }
    }
}

/// A setting of a type of activity, kept for each course module of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivitySetting {
    /// Its key, unique in the type.
    pub key: &'static str,
    /// The kind of value it takes, with its default.
    pub kind: ValueKind,
}

/// What a type of activity supports, which the core reads to offer what goes with it and nothing else.
pub mod feature {
    /// Its course modules may be copied.
    pub const COPY: &str = "copy";
    /// Its course modules have the file of a material.
    pub const FILES: &str = "files";
    /// Its dates and limits may be moved for a person or a group.
    pub const EXCEPTIONS: &str = "exceptions";
    /// People hand something in, which progress may require.
    pub const SUBMISSIONS: &str = "submissions";
    /// It gives grades, kept in the records its declaration names, which progress may require.
    pub const GRADING: &str = "grading";
    /// People may work in groups, separate or visible.
    pub const GROUPS: &str = "groups";
    /// It is shown in the content of the course and has no page of its own.
    pub const INLINE: &str = "inline";

    /// Every feature.
    pub const ALL: &[&str] = &[COPY, FILES, EXCEPTIONS, SUBMISSIONS, GRADING, GROUPS, INLINE];
}

/// What a hook of a course module returns.
pub type ActivityFuture<'c, T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'c>>;

/// A course module that was just added or changed, or is about to be removed for good, in the transaction that does it.
pub struct ModuleChange<'c> {
    /// The course module.
    pub module: Uuid,
    /// Its scope, in which its files are counted.
    pub scope: Uuid,
    /// Its course.
    pub course: Uuid,
    /// Its type.
    pub type_code: &'c str,
    /// Its title.
    pub title: &'c str,
    /// What its type keeps for it, as it stays after the change.
    pub settings: &'c BTreeMap<String, Value>,
    /// What its type kept for it before the change; none for one that is not changed, as when it is added.
    pub before: Option<&'c BTreeMap<String, Value>>,
    /// Who does it; none for the platform itself.
    pub actor: Option<Uuid>,
    /// The transaction.
    pub conn: &'c mut PgConnection,
    /// The services of the process.
    pub services: &'c ServiceContext,
}

/// A course module that was just copied, settings included, in the transaction that does it: what teachers prepared
/// goes with the copy, what people did stays with the original.
pub struct ModuleCopy<'c> {
    /// The course module that was copied.
    pub source: Uuid,
    /// The course of the one that was copied.
    pub source_course: Uuid,
    /// The copy, with its course, its title and its settings.
    pub copy: ModuleChange<'c>,
}

/// A course module that starts again, in the transaction that does it: what people did goes, what teachers prepared
/// stays.
pub struct ModuleReset<'c> {
    /// The course module.
    pub module: Uuid,
    /// Its course.
    pub course: Uuid,
    /// Its type.
    pub type_code: &'c str,
    /// Who does it.
    pub actor: Option<Uuid>,
    /// The transaction.
    pub conn: &'c mut PgConnection,
    /// The services of the process.
    pub services: &'c ServiceContext,
}

/// A course module whose data is taken out in a form of its own, for a copy of a course that another campus reads: what
/// teachers prepared. What people did goes apart, by [`PeopleHooks`].
pub struct ModuleExport<'c> {
    /// The course module.
    pub module: Uuid,
    /// Its type.
    pub type_code: &'c str,
    /// The files its data names, which go with it: whoever exports adds each.
    pub files: &'c mut Vec<Uuid>,
    /// The transaction, which only reads.
    pub conn: &'c mut PgConnection,
    /// The services of the process.
    pub services: &'c ServiceContext,
}

/// What people did in a course module, taken out a part at a time: with twenty thousand people in a course it is never
/// whole in memory.
pub struct PeopleExport<'c> {
    /// The course module.
    pub module: Uuid,
    /// Its type.
    pub type_code: &'c str,
    /// Where the part before ended, as it said; none for the first one.
    pub after: Option<&'c Value>,
    /// The files its data names, which go with it: whoever exports adds each.
    pub files: &'c mut Vec<Uuid>,
    /// The transaction, which only reads.
    pub conn: &'c mut PgConnection,
    /// The services of the process.
    pub services: &'c ServiceContext,
}

/// A part of what people did in a course module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeoplePart {
    /// The data.
    pub data: Value,
    /// Where it ended, when there may be more.
    pub next: Option<Value>,
}

/// How what people did in a course module is taken out and brought in, a part at a time and in the same order.
#[derive(Clone, Copy)]
pub struct PeopleHooks {
    /// To take a part out.
    pub export: for<'c> fn(PeopleExport<'c>) -> ActivityFuture<'c, PeoplePart>,
    /// To bring a part in, once what teachers prepared is there.
    pub import: for<'c> fn(ModuleImport<'c>) -> ActivityFuture<'c, ()>,
}

/// Data taken out of a course module that is brought into another: what teachers prepared, in the transaction that adds
/// it, or a part of what people did, in one of its own.
pub struct ModuleImport<'c> {
    /// The course module it is brought into, with its course, its title and its settings.
    pub into: ModuleChange<'c>,
    /// The data, as the export of the same module gave it.
    pub data: &'c Value,
    /// The format the data was written in, never newer than the one declared.
    pub format: u32,
    /// Who and what the identifiers of the data are here. A person, a group or a file that is not in it did not come.
    pub identities: &'c mut Identities,
}

/// What is said of a change when it is written down: which course module, and that there is more.
macro_rules! debug_of_change {
    ($($name:ident: $field:ident),*) => {$(
        impl fmt::Debug for $name<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($name))
                    .field(stringify!($field), &self.$field)
                    .finish_non_exhaustive()
            }
        }
    )*};
}

debug_of_change!(ModuleChange: module, ModuleCopy: source, ModuleReset: module, ModuleExport: module, PeopleExport: module, ModuleImport: into);

/// What the identifiers of an export are in the place it is brought to, by kind of thing.
#[derive(Debug, Clone, Default)]
pub struct Identities(HashMap<(&'static str, Uuid), Uuid>);

impl Identities {
    /// People, by account.
    pub const ACCOUNT: &'static str = "account";
    /// Groups of a course.
    pub const GROUP: &'static str = "group";
    /// Files.
    pub const FILE: &'static str = "file";
    /// Course modules.
    pub const MODULE: &'static str = "module";
    /// Rows a module keeps of its own, for those of a later part that name them.
    pub const ROW: &'static str = "row";

    /// Notes what something of the export is here.
    pub fn insert(&mut self, kind: &'static str, exported: Uuid, here: Uuid) {
        self.0.insert((kind, exported), here);
    }

    /// What something of the export is here; none when it did not come.
    #[must_use]
    pub fn get(&self, kind: &'static str, exported: Uuid) -> Option<Uuid> {
        self.0.get(&(kind, exported)).copied()
    }
}

/// What a module does with what it keeps about course modules at each moment of their life, in the transaction of the
/// change: if any of it fails, nothing happened. A type declares it for its own course modules; a module of the core
/// that keeps something about any of them, such as their grades, for all.
///
/// The rows that reference the course module with `CASCADE` need nothing to go with it: `deleted` is for what a
/// foreign key does not reach.
#[derive(Clone, Copy)]
pub struct CourseModuleHooks {
    /// After one was added.
    pub created: Option<for<'c> fn(ModuleChange<'c>) -> ActivityFuture<'c, ()>>,
    /// After its title or its settings changed.
    pub updated: Option<for<'c> fn(ModuleChange<'c>) -> ActivityFuture<'c, ()>>,
    /// After one was copied.
    pub copied: Option<for<'c> fn(ModuleCopy<'c>) -> ActivityFuture<'c, ()>>,
    /// To take away what people did in one.
    pub reset: Option<for<'c> fn(ModuleReset<'c>) -> ActivityFuture<'c, ()>>,
    /// Before one is removed for good.
    pub deleted: Option<for<'c> fn(ModuleChange<'c>) -> ActivityFuture<'c, ()>>,
    /// The version of the form its data is taken out in; it grows when an older build could not read it.
    pub format: u32,
    /// To take out what teachers prepared.
    pub export: Option<for<'c> fn(ModuleExport<'c>) -> ActivityFuture<'c, Value>>,
    /// To bring data into one just added; `created` ran before.
    pub import: Option<for<'c> fn(ModuleImport<'c>) -> ActivityFuture<'c, ()>>,
    /// To take out and bring in what people did, for a module that keeps it.
    pub people: Option<PeopleHooks>,
}

impl CourseModuleHooks {
    /// A module that keeps nothing about course modules.
    pub const NONE: Self = Self {
        created: None,
        updated: None,
        copied: None,
        reset: None,
        deleted: None,
        format: 1,
        export: None,
        import: None,
        people: None,
    };
}

impl fmt::Debug for CourseModuleHooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CourseModuleHooks")
            .field("created", &self.created.is_some())
            .field("updated", &self.updated.is_some())
            .field("copied", &self.copied.is_some())
            .field("reset", &self.reset.is_some())
            .field("deleted", &self.deleted.is_some())
            .field("format", &self.format)
            .field("export", &self.export.is_some())
            .field("import", &self.import.is_some())
            .field("people", &self.people.is_some())
            .finish()
    }
}

impl fmt::Debug for PeopleHooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PeopleHooks").finish_non_exhaustive()
    }
}

/// A grade a type gives in each of its course modules, whose record is kept with the course module: added with it,
/// named after it, and taken away when it stops being graded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GradeItemDeclaration {
    /// Its number in the type; the first is 0 and carries the title of the course module.
    pub number: i32,
    /// The key of the text of the plugin that is added to the title, for a type with several.
    pub name: Option<&'static str>,
    /// The setting with the highest grade; a course module where it is 0 is not graded.
    pub max: &'static str,
    /// The setting with the grade that passes, when the type has one; 0 is none.
    pub pass: Option<&'static str>,
}

/// Where a person stands in an activity of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OwnWork {
    /// They did nothing yet.
    Nothing,
    /// They started and did not hand it in.
    Started,
    /// They handed it in, or answered.
    HandedIn,
    /// It was given back to them to go on.
    Returned,
    /// It was graded.
    Graded,
}

/// Whose work somebody may look at in a course module.
#[derive(Debug, Clone)]
pub struct Reviewed {
    /// The course module.
    pub module: Uuid,
    /// The people, when only those of some groups; everyone without it.
    pub people: Option<Vec<Uuid>>,
}

/// A question about course modules of one type, all at once: what is told of each in the list of the activities of a
/// course. It is answered with a fixed number of queries however many there are and however many take part.
#[derive(Debug, Clone, Copy)]
pub struct SummaryAsk<'c> {
    /// The course modules.
    pub modules: &'c [Uuid],
    /// The person who asks, for their own work; none for whoever has none, such as a visitor.
    pub account: Option<Uuid>,
    /// The course modules where they look at the work of others.
    pub reviewed: &'c [Reviewed],
    /// The services of the process.
    pub services: &'c ServiceContext,
}

/// What is told of a course module in the list of the activities of a course.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActivitySummary {
    /// Where the person stands.
    pub mine: Option<OwnWork>,
    /// Since when they stand there.
    pub at: Option<Timestamp>,
    /// How many people handed something in, for whoever looks at the work of others.
    pub handed_in: Option<i64>,
    /// How many of them wait to be graded; none where nothing is graded by a person.
    pub to_grade: Option<i64>,
}

/// How a type tells about its course modules in the list of the activities of a course.
#[derive(Clone, Copy)]
pub struct SummaryDeclaration {
    /// The permission to look at the work of others.
    pub review: &'static str,
    /// What is told of each; one left out has nothing to tell.
    pub read: for<'c> fn(SummaryAsk<'c>) -> ActivityFuture<'c, HashMap<Uuid, ActivitySummary>>,
}

impl fmt::Debug for SummaryDeclaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SummaryDeclaration")
            .field("review", &self.review)
            .finish_non_exhaustive()
    }
}

/// A question about who took part in one course module, whoever they are: what the reader may see of it is decided by
/// whoever asks.
#[derive(Debug, Clone, Copy)]
pub struct TakingPartAsk<'c> {
    /// The course module.
    pub module: Uuid,
    /// The services of the process.
    pub services: &'c ServiceContext,
}

/// Everybody who took part in a course module, with when they last did.
pub type WhoTookPart = HashMap<Uuid, Timestamp>;

/// How a type tells who took part in one of its course modules, which only it knows: whoever handed in, answered or
/// wrote, and not whoever only opened it. Of a type without it, what is told is who opened it.
#[derive(Clone, Copy)]
pub struct TakingPartDeclaration {
    /// The permission to look at the work of others.
    pub review: &'static str,
    /// The permission to take part, whose holders in the course are expected to.
    pub take_part: &'static str,
    /// Everybody who took part, with when they last did; nothing when in this one they were promised that nobody is told.
    pub read: for<'c> fn(TakingPartAsk<'c>) -> ActivityFuture<'c, Option<WhoTookPart>>,
}

impl fmt::Debug for TakingPartDeclaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TakingPartDeclaration")
            .field("review", &self.review)
            .field("take_part", &self.take_part)
            .finish_non_exhaustive()
    }
}

/// A type of activity or material a module provides. A declaration names what the type has and takes the rest from
/// [`ActivityTypeDeclaration::EMPTY`], so the contract grows without breaking any.
#[derive(Debug, Clone, Copy)]
pub struct ActivityTypeDeclaration {
    /// The version of the contract it was written for.
    pub contract: u32,
    /// `<module>.<type>`, unique in the build.
    pub code: &'static str,
    /// Whether it is an activity or a material.
    pub kind: ActivityKind,
    /// What it is, for the people who add it.
    pub summary: &'static str,
    /// Its icon: a name of the set of the client, or `<plugin>.<icon>` for one the plugin brings.
    pub icon: &'static str,
    /// What it supports, among those of [`feature`].
    pub features: &'static [&'static str],
    /// The settings each of its course modules keeps. Those named `opens_at`, `due_at`, `cutoff_at`, `closes_at`,
    /// `time_limit_seconds` and `attempts` are its dates and limits, which the calendar, the exceptions and the page of
    /// the activity read by those names.
    pub settings: &'static [ActivitySetting],
    /// The keys of the settings few people change, which the editor offers closed under *More options*.
    pub more: &'static [&'static str],
    /// The grades each of its course modules gives.
    pub grades: &'static [GradeItemDeclaration],
    /// What it does with what it keeps of its own at each moment of their life.
    pub hooks: CourseModuleHooks,
    /// What it tells of them in the list of the activities of a course.
    pub summarise: Option<SummaryDeclaration>,
    /// Who took part in each, for the report of participation and for whoever writes to those who did not.
    pub taking_part: Option<TakingPartDeclaration>,
}

impl ActivityTypeDeclaration {
    /// A type that declares nothing yet.
    pub const EMPTY: Self = Self {
        contract: ACTIVITY_CONTRACT,
        code: "",
        kind: ActivityKind::Material,
        summary: "",
        icon: "",
        features: &[],
        settings: &[],
        more: &[],
        grades: &[],
        hooks: CourseModuleHooks::NONE,
        summarise: None,
        taking_part: None,
    };

    /// Whether it supports a feature.
    #[must_use]
    pub fn has(&self, feature: &str) -> bool {
        self.features.contains(&feature)
    }
}
