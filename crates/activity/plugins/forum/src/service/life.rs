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

//! What goes with the course module of a forum: its kind stays once somebody wrote in it, and what people wrote starts
//! again and is taken out with them.

use kampus_activity::rows::{Holds, KeptColumn, KeptRows, KeptTable};
use kampus_activity::{ActivityFuture, Identities, ModuleChange};
use kampus_common::{Error, Result};
use kampus_db::Database;
use serde_json::Value;

use super::{sql, table};
use crate::Kind;
use crate::settings::activities::KIND;
use crate::settings::files::FILES;

/// Somebody a row may be without.
const fn somebody(name: &'static str) -> KeptColumn {
    KeptColumn::of(name, Holds::Known(Identities::ACCOUNT)).optional()
}

/// A value a row may be without.
const fn maybe(name: &'static str) -> KeptColumn {
    KeptColumn::value(name).optional()
}

/// The course module a row is of.
const OF_MODULE: KeptColumn = KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE));

/// The discussion a row is of.
const OF_DISCUSSION: KeptColumn = KeptColumn::of("discussion_id", Holds::Row("discussion"));

/// The message a row is of.
const OF_MESSAGE: KeptColumn = KeptColumn::of("message_id", Holds::Row("message"));

/// The person a row is of.
const OF_PERSON: KeptColumn = KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT));

/// What people wrote and read, which stays out of a copy.
pub(crate) const KEPT: KeptRows = KeptRows {
    plugin: crate::module::NAME,
    tables: &[
        KeptTable {
            name: "discussion",
            by: "course_module_id",
            people: true,
            columns: &[
                OF_MODULE,
                KeptColumn::value("main"),
                KeptColumn::value("of_group"),
                KeptColumn::of("group_id", Holds::Known(Identities::GROUP)).optional(),
                maybe("title"),
                somebody("account_id"),
                KeptColumn::value("created_at"),
                KeptColumn::value("last_number"),
                KeptColumn::value("messages"),
                KeptColumn::value("private_messages"),
                KeptColumn::value("last_at"),
                somebody("last_by"),
                KeptColumn::value("pinned"),
                maybe("closed_at"),
            ],
        },
        KeptTable {
            name: "message",
            by: "discussion_id",
            people: true,
            columns: &[
                OF_DISCUSSION,
                KeptColumn::value("number"),
                KeptColumn::value("thread"),
                KeptColumn::of("parent_id", Holds::Row("message")).optional(),
                somebody("account_id"),
                KeptColumn::value("body"),
                KeptColumn::value("words"),
                KeptColumn::value("created_at"),
                maybe("edited_at"),
                somebody("edited_by"),
                maybe("deleted_at"),
                KeptColumn::value("private"),
                somebody("to_account_id"),
                KeptColumn::value("version"),
            ],
        },
        KeptTable {
            name: "message_version",
            by: "message_id",
            people: true,
            columns: &[
                OF_MESSAGE,
                KeptColumn::value("version"),
                maybe("title"),
                KeptColumn::value("body"),
                KeptColumn::value("files"),
                somebody("account_id"),
                KeptColumn::value("written_at"),
            ],
        },
        KeptTable {
            name: "message_file",
            by: "message_id",
            people: true,
            columns: &[
                OF_MESSAGE,
                KeptColumn::of("file_id", Holds::File(FILES)),
                KeptColumn::value("position"),
            ],
        },
        KeptTable {
            name: "reading",
            by: "discussion_id",
            people: true,
            columns: &[OF_DISCUSSION, OF_PERSON, KeptColumn::value("number")],
        },
        KeptTable {
            name: "participant",
            by: "course_module_id",
            people: true,
            columns: &[
                OF_MODULE,
                OF_PERSON,
                KeptColumn::value("discussions"),
                KeptColumn::value("answers"),
                KeptColumn::value("last_at"),
            ],
        },
        KeptTable {
            name: "following",
            by: "course_module_id",
            people: true,
            columns: &[OF_MODULE, OF_PERSON, KeptColumn::value("told")],
        },
        KeptTable {
            name: "discussion_following",
            by: "discussion_id",
            people: true,
            columns: &[OF_DISCUSSION, OF_PERSON, KeptColumn::value("follows")],
        },
    ],
    instance: None,
};

/// The kind some settings say.
fn kind(settings: &std::collections::BTreeMap<String, Value>) -> Kind {
    Kind::read(settings.get(KIND).and_then(Value::as_str).unwrap_or_default())
}

/// Refuses to make a forum with something written in it one discussion, or the other way round: what was written would be
/// nowhere.
pub(crate) fn updated(change: ModuleChange<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(check(change))
}

/// As [`updated`].
async fn check(change: ModuleChange<'_>) -> Result<()> {
    let Some(before) = change.before.map(kind) else {
        return Ok(());
    };
    let now = kind(change.settings);
    if (before == Kind::Single) == (now == Kind::Single) {
        return Ok(());
    }
    let db = change.services.service::<Database>()?;
    let discussions = table(&db, "discussion");
    let written: bool = sqlx::query_scalar(sql(format!(
        "select exists (select 1 from {discussions} where course_module_id = $1 and last_number > 0)"
    )))
    .bind(change.module)
    .fetch_one(&mut *change.conn)
    .await
    .map_err(kampus_db::classify)?;
    if written {
        return Err(Error::conflict("activity_forum.kind_fixed"));
    }
    sqlx::query(sql(format!(
        "delete from {discussions} where course_module_id = $1"
    )))
    .bind(change.module)
    .execute(change.conn)
    .await
    .map(drop)
    .map_err(kampus_db::classify)
}
