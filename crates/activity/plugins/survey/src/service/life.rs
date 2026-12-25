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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What goes with the course module of a survey: its questions, and what people answered when it goes with them.

use std::collections::HashMap;

use kampus_activity::rows::{Follows, Holds, Instance, KeptColumn, KeptRows, KeptTable, TookPart};
use kampus_activity::{ActivityFuture, Identities, ModuleChange, ModuleImport, ModuleReset, TakingPartAsk};
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_db::Database;
use serde_json::Value;
use uuid::Uuid;

use super::{sql, table};
use crate::settings::activities::ANONYMOUS;

/// The place of the text of a note, before its identifier.
pub(super) const NOTE: &str = "note";

/// What a survey keeps, but what somebody has not sent.
pub(crate) const KEPT: KeptRows = KeptRows {
    plugin: crate::module::NAME,
    tables: &[
        KeptTable {
            name: "survey",
            by: "course_module_id",
            people: false,
            columns: &[
                KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
                KeptColumn::value("anonymous"),
            ],
        },
        KeptTable {
            name: "question",
            by: "course_module_id",
            people: false,
            columns: &[
                KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
                KeptColumn::value("position"),
                KeptColumn::value("kind"),
                KeptColumn::value("text"),
                KeptColumn::of("content", Holds::Content(NOTE)),
                KeptColumn::value("required"),
                KeptColumn::value("settings"),
                KeptColumn::of("depends_on_id", Holds::Row("question")).optional(),
                KeptColumn::value("depends_option_key").optional(),
            ],
        },
        KeptTable {
            name: "response",
            by: "course_module_id",
            people: true,
            columns: &[
                KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
                KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)).optional(),
                KeptColumn::value("submitted_at").optional(),
                KeptColumn::value("waiting"),
            ],
        },
        KeptTable {
            name: "answer",
            by: "response_id",
            people: true,
            columns: &[
                KeptColumn::of("response_id", Holds::Row("response")),
                KeptColumn::of("question_id", Holds::Row("question")),
                KeptColumn::value("option_key").optional(),
                KeptColumn::of("number", Holds::Decimal).optional(),
                KeptColumn::value("text").optional(),
            ],
        },
        KeptTable {
            name: "participation",
            by: "course_module_id",
            people: true,
            columns: &[
                KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
                KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)),
                KeptColumn::value("times"),
                KeptColumn::value("last_at"),
                KeptColumn::value("waiting"),
            ],
        },
    ],
    instance: Some(Instance {
        table: "survey",
        follows: &[("anonymous", Follows::Setting(ANONYMOUS))],
        starts: &[],
    }),
};

/// Whoever sent an answer.
const ANSWERED: TookPart = TookPart {
    table: "participation",
    account: "account_id",
    at: "last_at",
    only: None,
};

/// Who answered a survey with names, and when; nothing of an anonymous one, which only says how many they are.
pub(crate) fn took_part(ask: TakingPartAsk<'_>) -> ActivityFuture<'_, Option<HashMap<Uuid, Timestamp>>> {
    Box::pin(async move {
        let db = ask.services.service::<Database>()?;
        let named: Option<bool> = sqlx::query_scalar(sql(format!(
            "select not anonymous from {} where course_module_id = $1",
            tables(&db).0
        )))
        .bind(ask.module)
        .fetch_optional(db.pool())
        .await
        .map_err(kampus_db::classify)?;
        if named == Some(true) {
            KEPT.took_part(&ANSWERED, ask).await
        } else {
            Ok(None)
        }
    })
}

/// Follows the settings, but whether it is anonymous once somebody answered: what was promised to them stays.
pub(crate) fn updated(change: ModuleChange<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let module = change.module;
        let asked = change
            .settings
            .get(ANONYMOUS)
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let (survey, participation) = tables(&change.services.service::<Database>()?);
        let now: Option<bool> = sqlx::query_scalar(sql(format!(
            "select anonymous from {survey} where course_module_id = $1 for update"
        )))
        .bind(module)
        .fetch_optional(&mut *change.conn)
        .await
        .map_err(kampus_db::classify)?;
        if now.is_some_and(|now| now != asked) {
            let answered: bool = sqlx::query_scalar(sql(format!(
                "select exists (select 1 from {participation} where course_module_id = $1)"
            )))
            .bind(module)
            .fetch_one(&mut *change.conn)
            .await
            .map_err(kampus_db::classify)?;
            if answered {
                return Err(Error::validation(
                    "activity_survey.anonymity_fixed",
                    vec![FieldError::new(format!("settings.{ANONYMOUS}"), "promised")],
                ));
            }
        }
        KEPT.updated(change).await
    })
}

/// Takes away what people did, and what they had not sent.
pub(crate) fn reset(reset: ModuleReset<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let db = reset.services.service::<Database>()?;
        for statement in [
            format!(
                "update {} set reminded_at = null where course_module_id = $1",
                table(&db, "survey")
            ),
            format!("delete from {} where course_module_id = $1", table(&db, "draft")),
        ] {
            sqlx::query(sql(statement))
                .bind(reset.module)
                .execute(&mut *reset.conn)
                .await
                .map_err(kampus_db::classify)?;
        }
        KEPT.reset(reset).await
    })
}

/// Brings in what people answered. With names, a response of somebody who is not here is left out: without its person it
/// would pass for an anonymous one.
pub(crate) fn import_people(import: ModuleImport<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let ModuleImport {
            into,
            data,
            format,
            identities,
        } = import;
        let ModuleChange {
            module,
            course,
            scope,
            type_code,
            actor,
            title,
            settings,
            before,
            conn,
            services,
        } = into;
        let db = services.service::<Database>()?;
        KEPT.import_people(ModuleImport {
            into: ModuleChange {
                module,
                course,
                scope,
                type_code,
                actor,
                title,
                settings,
                before,
                conn: &mut *conn,
                services,
            },
            data,
            format,
            identities,
        })
        .await?;
        named_only(conn, &db, module).await
    })
}

/// Takes the responses of nobody away from a survey with names.
async fn named_only(conn: &mut sqlx::PgConnection, db: &Database, module: uuid::Uuid) -> Result<()> {
    sqlx::query(sql(format!(
        "delete from {} r using {} s where s.course_module_id = $1 and not s.anonymous
            and r.course_module_id = $1 and r.account_id is null",
        table(db, "response"),
        table(db, "survey")
    )))
    .bind(module)
    .execute(conn)
    .await
    .map(drop)
    .map_err(kampus_db::classify)
}

/// The tables that say whether a survey is anonymous and whether somebody answered it.
fn tables(db: &Database) -> (String, String) {
    (table(db, "survey"), table(db, "participation"))
}
