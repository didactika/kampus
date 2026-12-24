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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! The progress of a course module along its life: a copy asks for the same as the original, a course module that starts
//! again has nobody's progress, and what it asks for is taken out and brought in with it, who did it by parts.
//! Each is the work of a hook of activities, in its transaction.

use kampus_access::PrincipalId;
use kampus_activities::ModuleId;
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::CourseId;
use kampus_module::{
    ActivityFuture, CourseModuleHooks, Identities, ModuleCopy, ModuleExport, ModuleImport, ModuleReset,
    PeopleExport, PeopleHooks, PeoplePart,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{Progress, sql};

/// What progress does with what a course module asks for at each moment of its life.
pub const HOOKS: CourseModuleHooks = CourseModuleHooks {
    copied: Some(copied),
    reset: Some(reset),
    export: Some(export),
    import: Some(import),
    people: Some(PeopleHooks {
        export: export_people,
        import: import_people,
    }),
    ..CourseModuleHooks::NONE
};

/// The tables with what people did in a course module.
const OF_PEOPLE: &[&str] = &[
    "signal",
    "type_signal",
    "activity_exception",
    "activity_history",
    "activity_state",
];

/// Gives a copy the rules of the original.
fn copied(copy: ModuleCopy<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        copy.copy
            .services
            .service::<Progress>()?
            .carry_rules_in(copy.copy.conn, copy.source, copy.copy.module)
            .await
    })
}

/// Takes away the progress of people on a course module.
fn reset(reset: ModuleReset<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        reset
            .services
            .service::<Progress>()?
            .clear_module_in(reset.conn, reset.module, CourseId::from_uuid(reset.course))
            .await
    })
}

/// Takes the rules of a course module out.
fn export(export: ModuleExport<'_>) -> ActivityFuture<'_, Value> {
    Box::pin(async move {
        let progress = export.services.service::<Progress>()?;
        let taken = progress.exported_in(export.conn, export.module).await?;
        Ok(json!(taken))
    })
}

/// Brings the rules of a course module in.
fn import(import: ModuleImport<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let taken: Exported = serde_json::from_value(import.data.clone())
            .map_err(|_| Error::validation("activities.export_unreadable", Vec::new()))?;
        import
            .into
            .services
            .service::<Progress>()?
            .import_in(import.into.conn, import.into.module, &taken)
            .await
    })
}

/// How many people go in a part.
const PART: i64 = 1_000;

/// Takes a part of what people did on a course module out, a person whole in it.
fn export_people(export: PeopleExport<'_>) -> ActivityFuture<'_, PeoplePart> {
    Box::pin(async move {
        let after = export
            .after
            .and_then(|after| serde_json::from_value(after.clone()).ok())
            .unwrap_or_default();
        export
            .services
            .service::<Progress>()?
            .exported_people_in(export.conn, export.module, after)
            .await
    })
}

/// Brings a part of what people did in, that of those who are here.
fn import_people(import: ModuleImport<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let taken: Done = serde_json::from_value(import.data.clone())
            .map_err(|_| Error::validation("activities.export_unreadable", Vec::new()))?;
        import
            .into
            .services
            .service::<Progress>()?
            .import_people_in(import.into.conn, import.into.module, &taken, import.identities)
            .await
    })
}

/// What a course module asks for.
#[derive(Debug, Serialize, Deserialize)]
struct Exported {
    /// The rules.
    rules: Vec<Rule>,
}

/// What some people did on a course module.
#[derive(Debug, Serialize, Deserialize)]
struct Done {
    /// What they did.
    signals: Vec<Signal>,
    /// What the type said of them on its own rules.
    of_type: Vec<TypeSignal>,
    /// What teachers decided of them.
    decided: Vec<Decision>,
}

/// A rule of a course module.
#[derive(Debug, Serialize, Deserialize)]
struct Rule {
    /// Its kind.
    kind: String,
    /// The rule of the type, for one of its own.
    type_rule_code: Option<String>,
}

/// Something a person did.
#[derive(Debug, Serialize, Deserialize)]
struct Signal {
    /// The person.
    account: Uuid,
    /// What they did.
    kind: String,
    /// When.
    at: Timestamp,
}

/// What a type said of a person on a rule of its own.
#[derive(Debug, Serialize, Deserialize)]
struct TypeSignal {
    /// The person.
    account: Uuid,
    /// The rule.
    code: String,
    /// Whether they meet it.
    met: bool,
}

/// What a teacher decided of a person.
#[derive(Debug, Serialize, Deserialize)]
struct Decision {
    /// The person.
    account: Uuid,
    /// The state.
    state: String,
    /// Why.
    reason: String,
}

impl Progress {
    /// Gives a course module the rules of another.
    async fn carry_rules_in(&self, conn: &mut PgConnection, source: Uuid, target: Uuid) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {t} (id, course_module_id, kind, type_rule_code)
             select gen_random_uuid(), $2, kind, type_rule_code from {t} where course_module_id = $1",
            t = self.table("rule")
        )))
        .bind(source)
        .bind(target)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Takes away everyone's progress on a course module, and has theirs in the course evaluated again.
    async fn clear_module_in(&self, conn: &mut PgConnection, module: Uuid, course: CourseId) -> Result<()> {
        let mut people: Vec<PrincipalId> = Vec::new();
        for table in OF_PEOPLE {
            let had: Vec<Uuid> = sqlx::query_scalar(sql(format!(
                "with gone as (delete from {} where course_module_id = $1 returning account_id)
                 select distinct account_id from gone",
                self.table(table)
            )))
            .bind(module)
            .fetch_all(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            people.extend(had.into_iter().map(PrincipalId::from_uuid));
        }
        self.queue_course_in(conn, course, &people).await
    }

    /// What a course module asks for.
    async fn exported_in(&self, conn: &mut PgConnection, module: Uuid) -> Result<Exported> {
        let rules: Vec<(String, Option<String>)> = sqlx::query_as(sql(format!(
            "select kind, type_rule_code from {} where course_module_id = $1 order by kind, type_rule_code",
            self.table("rule")
        )))
        .bind(module)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(Exported {
            rules: rules
                .into_iter()
                .map(|(kind, type_rule_code)| Rule { kind, type_rule_code })
                .collect(),
        })
    }

    /// What people did on a course module, a part of them after a person.
    async fn exported_people_in(
        &self,
        conn: &mut PgConnection,
        module: Uuid,
        after: Uuid,
    ) -> Result<PeoplePart> {
        let people: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where course_module_id = $1 and account_id > $2
             union select account_id from {} where course_module_id = $1 and account_id > $2
             union select account_id from {} where course_module_id = $1 and account_id > $2
             order by account_id limit $3",
            self.table("signal"),
            self.table("type_signal"),
            self.table("activity_exception")
        )))
        .bind(module)
        .bind(after)
        .bind(PART)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let signals: Vec<(Uuid, String, time::OffsetDateTime)> = sqlx::query_as(sql(format!(
            "select account_id, kind, \"at\" from {} where course_module_id = $1 and account_id = any($2)
             order by account_id, kind",
            self.table("signal")
        )))
        .bind(module)
        .bind(&people)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let of_type: Vec<(Uuid, String, bool)> = sqlx::query_as(sql(format!(
            "select account_id, code, met from {} where course_module_id = $1 and account_id = any($2)
             order by account_id, code",
            self.table("type_signal")
        )))
        .bind(module)
        .bind(&people)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let decided: Vec<(Uuid, String, String)> = sqlx::query_as(sql(format!(
            "select account_id, state, reason from {} where course_module_id = $1 and account_id = any($2)
             order by account_id",
            self.table("activity_exception")
        )))
        .bind(module)
        .bind(&people)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let done = Done {
            signals: signals
                .into_iter()
                .map(|(account, kind, at)| Signal {
                    account,
                    kind,
                    at: Timestamp::from_offset_date_time(at),
                })
                .collect(),
            of_type: of_type
                .into_iter()
                .map(|(account, code, met)| TypeSignal { account, code, met })
                .collect(),
            decided: decided
                .into_iter()
                .map(|(account, state, reason)| Decision {
                    account,
                    state,
                    reason,
                })
                .collect(),
        };
        let whole = i64::try_from(people.len()).is_ok_and(|n| n == PART);
        Ok(PeoplePart {
            data: json!(done),
            next: people.last().filter(|_| whole).map(|last| json!(last)),
        })
    }

    /// Gives a course module the rules that came with it.
    async fn import_in(&self, conn: &mut PgConnection, module: Uuid, taken: &Exported) -> Result<()> {
        let rules: Vec<Value> = taken
            .rules
            .iter()
            .map(|r| json!({ "id": Uuid::now_v7(), "kind": r.kind, "type_rule_code": r.type_rule_code }))
            .collect();
        self.bring_in(
            conn,
            module,
            ("rule", "id uuid, kind text, type_rule_code text"),
            rules,
        )
        .await
    }

    /// Gives a course module what the people who are here did, whose state a job evaluates.
    async fn import_people_in(
        &self,
        conn: &mut PgConnection,
        module: Uuid,
        taken: &Done,
        identities: &Identities,
    ) -> Result<()> {
        let here = |account: Uuid| identities.get(Identities::ACCOUNT, account);
        let signals: Vec<Value> = taken
            .signals
            .iter()
            .filter_map(|s| Some(json!({ "account_id": here(s.account)?, "kind": s.kind, "at": s.at })))
            .collect();
        let of_type: Vec<Value> = taken
            .of_type
            .iter()
            .filter_map(|s| Some(json!({ "account_id": here(s.account)?, "code": s.code, "met": s.met })))
            .collect();
        let decided: Vec<Value> = taken
            .decided
            .iter()
            .filter_map(|d| {
                Some(json!({ "account_id": here(d.account)?, "state": d.state, "reason": d.reason }))
            })
            .collect();
        if signals.is_empty() && of_type.is_empty() && decided.is_empty() {
            return Ok(());
        }
        for (place, rows) in [
            (
                ("signal", "account_id uuid, kind text, \"at\" timestamptz"),
                signals,
            ),
            (
                ("type_signal", "account_id uuid, code text, met boolean"),
                of_type,
            ),
            (
                ("activity_exception", "account_id uuid, state text, reason text"),
                decided,
            ),
        ] {
            self.bring_in(&mut *conn, module, place, rows).await?;
        }
        self.queue_in(conn, ModuleId::from_uuid(module)).await
    }

    /// Writes rows of a course module in a table, given its columns and their kinds, in one statement.
    async fn bring_in(
        &self,
        conn: &mut PgConnection,
        module: Uuid,
        (table, typed): (&str, &str),
        rows: Vec<Value>,
    ) -> Result<()> {
        if rows.is_empty() {
            return Ok(());
        }
        let names: Vec<&str> = typed
            .split(", ")
            .filter_map(|column| column.split(' ').next())
            .collect();
        let names = names.join(", ");
        sqlx::query(sql(format!(
            "insert into {} (course_module_id, {names}) select $1, {names} from jsonb_to_recordset($2) as r({typed})
             on conflict do nothing",
            self.table(table)
        )))
        .bind(module)
        .bind(json!(rows))
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
