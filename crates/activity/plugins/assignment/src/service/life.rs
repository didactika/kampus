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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What goes with the course module of an assignment: its settings are checked, and the work of people starts again and is
//! taken out with them.

use kampus_activity::rows::{Holds, KeptColumn, KeptRows, KeptTable};
use kampus_activity::{ActivityFuture, Identities, ModuleChange};
use kampus_common::{Error, Result};
use kampus_db::Database;
use rust_decimal::Decimal;

use super::{rules, sql, table};
use crate::settings::files::{FEEDBACK, WORK};

/// Somebody a row may be without.
const fn somebody(name: &'static str) -> KeptColumn {
    KeptColumn::of(name, Holds::Known(Identities::ACCOUNT)).optional()
}

/// A number a row may be without.
const fn number(name: &'static str) -> KeptColumn {
    KeptColumn::of(name, Holds::Decimal).optional()
}

/// A value a row may be without.
const fn maybe(name: &'static str) -> KeptColumn {
    KeptColumn::value(name).optional()
}

/// The work people hand in with what is said of it, which stays out of a copy.
pub(crate) const KEPT: KeptRows = KeptRows {
    plugin: crate::module::NAME,
    tables: &[
        KeptTable {
            name: "submission",
            by: "course_module_id",
            people: true,
            columns: &[
                KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
                KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)),
                KeptColumn::of("group_id", Holds::Known(Identities::GROUP)),
                KeptColumn::value("attempt"),
                KeptColumn::value("state"),
                maybe("text"),
                KeptColumn::value("words"),
                maybe("declared_at"),
                maybe("handed_in_at"),
                maybe("returned_at"),
                KeptColumn::value("changed_at"),
                KeptColumn::value("version"),
            ],
        },
        KeptTable {
            name: "submission_file",
            by: "submission_id",
            people: true,
            columns: &[
                KeptColumn::of("submission_id", Holds::Row("submission")),
                KeptColumn::of("file_id", Holds::File(WORK)),
                KeptColumn::value("position"),
            ],
        },
        KeptTable {
            name: "grade",
            by: "submission_id",
            people: true,
            columns: &[
                KeptColumn::of("submission_id", Holds::Row("submission")),
                number("value"),
                maybe("feedback"),
                somebody("graded_by"),
                KeptColumn::value("graded_at"),
                KeptColumn::value("version"),
            ],
        },
        KeptTable {
            name: "feedback_file",
            by: "grade_id",
            people: true,
            columns: &[
                KeptColumn::of("grade_id", Holds::Row("grade")),
                KeptColumn::of("file_id", Holds::File(FEEDBACK)),
                KeptColumn::value("position"),
            ],
        },
        KeptTable {
            name: "history",
            by: "submission_id",
            people: true,
            columns: &[
                KeptColumn::of("submission_id", Holds::Row("submission")),
                KeptColumn::value("what"),
                somebody("by_id"),
                KeptColumn::value("happened_at"),
                number("grade_before"),
                number("grade_after"),
                maybe("note"),
            ],
        },
    ],
    instance: None,
};

/// Refuses settings that do not go together, and a highest grade below one that was given.
pub(crate) fn checked(change: ModuleChange<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(check(change))
}

/// As [`checked`].
async fn check(change: ModuleChange<'_>) -> Result<()> {
    let problems = rules::problems(change.settings);
    if !problems.is_empty() {
        return Err(Error::validation(
            "activity_assignment.settings_invalid",
            problems,
        ));
    }
    let Some(max) = rules::of(change.settings).max_grade else {
        return Ok(());
    };
    let db = change.services.service::<Database>()?;
    let highest: Option<Decimal> = sqlx::query_scalar(sql(format!(
        "select max(g.value) from {} g join {} s on s.id = g.submission_id where s.course_module_id = $1",
        table(&db, "grade"),
        table(&db, "submission")
    )))
    .bind(change.module)
    .fetch_one(change.conn)
    .await
    .map_err(kampus_db::classify)?;
    match highest.filter(|highest| *highest > max) {
        Some(highest) => Err(Error::conflict("activity_assignment.grades_above")
            .with_param("grade", highest.normalize().to_string())),
        None => Ok(()),
    }
}
