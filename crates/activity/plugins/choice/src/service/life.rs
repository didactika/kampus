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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What goes with the course module of a choice: its options follow its settings, and what people chose starts again and is
//! taken out with them.

use kampus_activity::rows::{Holds, KeptColumn, KeptRows, KeptTable};
use kampus_activity::{ActivityFuture, Identities, ModuleChange};
use kampus_common::{Error, FieldError, Result};
use kampus_db::Database;
use uuid::Uuid;

use super::rules::{Rules, options};
use super::{sql, table};
use crate::settings::activities::{NAMED, RESULTS};

/// What people chose, which stays out of a copy. The options are settings, which go with the course module by themselves
/// and keep their identifiers.
pub(crate) const KEPT: KeptRows = KeptRows {
    plugin: crate::module::NAME,
    tables: &[KeptTable {
        name: "answer",
        by: "course_module_id",
        people: true,
        columns: &[
            KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
            KeptColumn::value("option_id"),
            KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)),
            KeptColumn::of("by_id", Holds::Known(Identities::ACCOUNT)).optional(),
            KeptColumn::value("answered_at"),
        ],
    }],
    instance: None,
};

/// Keeps the options of a new choice, whether it is written, copied or brought in.
pub(crate) fn created(change: ModuleChange<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(keep(change))
}

/// Keeps the options of a choice that changed, and what was told to whoever answered it.
pub(crate) fn updated(change: ModuleChange<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let mut change = change;
        promised(&mut change).await?;
        keep(change).await
    })
}

/// Refuses that names begin to be told once somebody answered: they were told that the others would not see them. Whoever
/// is answering now holds the row of an option, so none of them is missed.
async fn promised(change: &mut ModuleChange<'_>) -> Result<()> {
    let Some(before) = change.before.map(Rules::written) else {
        return Ok(());
    };
    if before.tells_names() || !Rules::written(change.settings).tells_names() {
        return Ok(());
    }
    let db = change.services.service::<Database>()?;
    sqlx::query(sql(format!(
        "select id from {} where course_module_id = $1 order by id for update",
        table(&db, "option")
    )))
    .bind(change.module)
    .execute(&mut *change.conn)
    .await
    .map_err(kampus_db::classify)?;
    let answered: bool = sqlx::query_scalar(sql(format!(
        "select exists (select 1 from {} where course_module_id = $1)",
        table(&db, "answer")
    )))
    .bind(change.module)
    .fetch_one(&mut *change.conn)
    .await
    .map_err(kampus_db::classify)?;
    if !answered {
        return Ok(());
    }
    let field = if before.named { RESULTS } else { NAMED };
    Err(Error::validation(
        "activity_choice.names_promised",
        vec![FieldError::new(format!("settings.{field}"), "promised")],
    ))
}

/// Leaves the options as the settings say. One that somebody chose is not taken away under them: whoever answers holds
/// its row, so neither misses the other.
async fn keep(change: ModuleChange<'_>) -> Result<()> {
    let db = change.services.service::<Database>()?;
    let (kept, answers) = (table(&db, "option"), table(&db, "answer"));
    let written = options(change.settings);
    if written.iter().any(|option| option.text.trim().is_empty()) {
        return Err(Error::validation(
            "activity_choice.option_empty",
            vec![FieldError::new("settings.options", "required")],
        ));
    }
    let ids: Vec<Uuid> = written.iter().map(|option| option.id).collect();
    let texts: Vec<&str> = written.iter().map(|option| option.text.as_str()).collect();
    let places: Vec<Option<i32>> = written
        .iter()
        .map(|option| option.places.and_then(|places| i32::try_from(places).ok()))
        .collect();
    let gone: Vec<Uuid> = sqlx::query_scalar(sql(format!(
        "select id from {kept} where course_module_id = $1 and id <> all($2) order by id for update"
    )))
    .bind(change.module)
    .bind(&ids)
    .fetch_all(&mut *change.conn)
    .await
    .map_err(kampus_db::classify)?;
    if !gone.is_empty() {
        let chosen: bool = sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {answers} where course_module_id = $1 and option_id = any($2))"
        )))
        .bind(change.module)
        .bind(&gone)
        .fetch_one(&mut *change.conn)
        .await
        .map_err(kampus_db::classify)?;
        if chosen {
            return Err(Error::conflict("activity_choice.option_chosen"));
        }
        sqlx::query(sql(format!(
            "delete from {kept} where course_module_id = $1 and id = any($2)"
        )))
        .bind(change.module)
        .bind(&gone)
        .execute(&mut *change.conn)
        .await
        .map_err(kampus_db::classify)?;
    }
    sqlx::query(sql(format!(
        "insert into {kept} as o (course_module_id, id, text, places)
         select $1, w.id, w.text, w.places from unnest($2::uuid[], $3::text[], $4::integer[]) as w (id, text, places)
         order by w.id
         on conflict (course_module_id, id) do update set text = excluded.text, places = excluded.places
            where (o.text, o.places) is distinct from (excluded.text, excluded.places)"
    )))
    .bind(change.module)
    .bind(&ids)
    .bind(&texts)
    .bind(&places)
    .execute(change.conn)
    .await
    .map(drop)
    .map_err(kampus_db::classify)
}
