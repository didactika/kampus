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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a forum answers: the forum as somebody finds it, its discussions, and their messages.

use kampus_common::{Cursor, Timestamp};
use kampus_files::FileId;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Who starts discussions and who reads what.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Anybody starts them.
    #[default]
    Discussions,
    /// Only whoever leads starts them; they are answered when the forum says so.
    Announcements,
    /// There is one, about what the forum says.
    Single,
    /// Whoever leads asks, and each person reads the answers of the others once they gave theirs.
    Questions,
}

impl Kind {
    /// The kind a setting names.
    #[must_use]
    pub fn read(name: &str) -> Self {
        match name {
            "announcements" => Self::Announcements,
            "single" => Self::Single,
            "questions" => Self::Questions,
            _ => Self::Discussions,
        }
    }
}

/// How much of a forum somebody is told of, from less to more.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Told {
    /// Only what is written in the discussions they follow.
    #[default]
    Mine,
    /// Each discussion that starts too.
    Started,
    /// Every message.
    Everything,
}

impl Told {
    /// What a word says.
    #[must_use]
    pub fn read(name: &str) -> Self {
        match name {
            "everything" => Self::Everything,
            "started" => Self::Started,
            _ => Self::Mine,
        }
    }

    /// Its word.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mine => "mine",
            Self::Started => "started",
            Self::Everything => "everything",
        }
    }
}

/// What the caller follows of a forum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Following {
    /// How much of it they are told of.
    pub told: Told,
    /// Whether everybody is told of each discussion that starts, so they cannot choose less.
    pub always: bool,
    /// Whether they are told once a day, of all their forums, and not as it happens.
    pub daily: bool,
}

/// Something with a name, a person or a group; without one when it is no longer there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Named {
    /// Its identifier.
    pub id: Uuid,
    /// Its name.
    pub name: Option<String>,
}

/// How many messages each person may write in a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Limit {
    /// How many messages.
    pub messages: i64,
    /// In how many hours.
    pub hours: i64,
    /// How many the caller may still write now.
    pub left: i64,
}

/// What the caller may do in a forum, whatever the discussion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, schemars::JsonSchema)]
#[allow(clippy::struct_excessive_bools, reason = "each is a thing they may do")]
pub struct Rights {
    /// Lead it: read every answer and be held to no limit.
    pub lead: bool,
    /// Answer to one person alone.
    pub answer_privately: bool,
    /// Change and delete the messages of others.
    pub manage: bool,
    /// Put a discussion before the others.
    pub pin: bool,
    /// Close a discussion.
    pub close: bool,
}

/// A forum as the caller finds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Forum {
    /// Who starts discussions and who reads what.
    pub kind: Kind,
    /// Whether they may start a discussion now.
    pub may_start: bool,
    /// Why they may not, by the code of what refuses it.
    pub why_not: Option<String>,
    /// Whether they may start one for everybody; without it, only for a group.
    pub for_everybody: bool,
    /// The groups they may start one for.
    pub groups: Vec<Named>,
    /// What they may do.
    pub rights: Rights,
    /// How many files a message takes, and how large, in megabytes.
    pub max_files: i64,
    /// The size of the largest file, in megabytes.
    pub max_file_mb: i64,
    /// For how many minutes they may change what they wrote.
    pub edit_minutes: i64,
    /// How many messages they may write, where there is a limit.
    pub limit: Option<Limit>,
    /// In how many discussions there is something they have not read.
    pub unread: i64,
    /// What they follow of it.
    pub following: Following,
    /// The discussion of a forum that is one, or one for each group the caller reads.
    pub main: Vec<Main>,
}

/// The one discussion of a forum, or that of a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Main {
    /// The discussion.
    pub discussion: Uuid,
    /// The group it is of.
    pub group: Option<Named>,
}

/// Why nobody writes in a discussion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Closed {
    /// Somebody closed it.
    ByHand,
    /// Nobody wrote in it for as long as the forum says.
    Idle,
}

/// The last message of a discussion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Last {
    /// Whoever wrote it.
    pub author: Option<Named>,
    /// When.
    pub at: Timestamp,
}

/// A discussion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[allow(clippy::struct_excessive_bools, reason = "each is a thing of its own")]
pub struct Discussion {
    /// Its identifier.
    pub id: Uuid,
    /// Its title; none for the one of a forum that is one, or when whoever started it is no longer kept.
    pub title: Option<String>,
    /// The group it is of; everybody's without it.
    pub group: Option<Named>,
    /// Whoever started it.
    pub author: Option<Named>,
    /// When it was started.
    pub created_at: Timestamp,
    /// Whether it goes before the others.
    pub pinned: bool,
    /// Whether it is closed, and why.
    pub closed: Option<Closed>,
    /// How many answers the caller reads in it; none while those of others wait for theirs.
    pub answers: Option<i64>,
    /// How many messages the caller has not read, up to a hundred.
    pub unread: i64,
    /// Whether the caller is told of what is written in it.
    pub follows: bool,
    /// The last message; none while the answers of others wait for the one of the caller.
    pub last: Option<Last>,
    /// Whether the answers of others wait for the one of the caller.
    pub answer_first: bool,
    /// Whether the caller may answer now.
    pub may_answer: bool,
    /// Why they may not, by the code of what refuses it.
    pub why_not: Option<String>,
}

/// A page of discussions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Discussions {
    /// The discussions, those that go first and then by their last message.
    pub items: Vec<Discussion>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many there are in all.
    pub total: i64,
}

/// A file of a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct MessageFile {
    /// The file.
    pub id: FileId,
    /// Its name.
    pub name: String,
    /// What it is.
    pub media_type: String,
    /// Its size in bytes.
    pub size: i64,
}

/// A message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[allow(clippy::struct_excessive_bools, reason = "each is a thing of its own")]
pub struct Message {
    /// Its identifier.
    pub id: Uuid,
    /// The answer it hangs from, below which it is read; none when it hangs from none.
    pub under: Option<Uuid>,
    /// The message it answers.
    pub parent: Option<Uuid>,
    /// Whoever wrote the message it answers.
    pub answers_to: Option<Named>,
    /// Whoever wrote it.
    pub author: Option<Named>,
    /// Whether the caller did.
    pub mine: bool,
    /// Its text; empty when it was deleted.
    pub body: String,
    /// Its files.
    pub files: Vec<MessageFile>,
    /// When it was written.
    pub created_at: Timestamp,
    /// When it was last changed.
    pub edited_at: Option<Timestamp>,
    /// Whoever changed it last, when it was not its author.
    pub edited_by: Option<Named>,
    /// Whether it was deleted and stays for its answers.
    pub deleted: bool,
    /// Whether only its author, whoever it is for and whoever answers in private read it.
    pub private: bool,
    /// Whoever it is for, when it is private.
    pub private_to: Option<Named>,
    /// Whether the caller has not read it.
    pub unread: bool,
    /// Whether the caller may change it now.
    pub may_edit: bool,
    /// Whether the caller may delete it now.
    pub may_delete: bool,
    /// Its version, to change it.
    pub version: i32,
}

/// A page of the messages of a discussion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Messages {
    /// The discussion they are of.
    pub discussion: Discussion,
    /// The first message, which starts it, on the first page and on any other: none in a forum that is one discussion.
    pub first: Option<Message>,
    /// The answers, each followed by those that hang from it, the oldest first.
    pub items: Vec<Message>,
    /// How many answers the caller reads before those of the page.
    pub before: i64,
    /// Where the page before ends, when there is one.
    pub previous: Option<Cursor>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
}

/// A message as it was before a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Version {
    /// The title of the discussion, for the message that starts it.
    pub title: Option<String>,
    /// Its text.
    pub body: String,
    /// The names of its files.
    pub files: Vec<String>,
    /// Whoever left it so.
    pub author: Option<Named>,
    /// When.
    pub written_at: Timestamp,
}

/// A page of what a message was before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Versions {
    /// What it was, the latest first.
    pub items: Vec<Version>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
}

/// A message a search found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Found {
    /// The message.
    pub message: Uuid,
    /// The discussion it is of.
    pub discussion: Uuid,
    /// The title of the discussion.
    pub title: Option<String>,
    /// Whoever wrote it.
    pub author: Option<Named>,
    /// When.
    pub created_at: Timestamp,
    /// The words around those searched.
    pub around: String,
}
