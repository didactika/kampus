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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Taking out what people did in a course module and bringing it into another, a part at a time: in a course with
//! twenty thousand people it is never whole in memory nor in one transaction. The type and each module that keeps
//! something of people give their parts one after another, and whoever keeps the copy writes each as it comes.

use kampus_access::Actor;
use kampus_common::{Error, FieldError, Result};
use kampus_module::{
    ACTIVITY_CONTRACT, ActivityFuture, CourseModuleHooks, Identities, ModuleImport, PeopleExport,
    PeopleHooks, PeoplePart, ServiceContext,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::exception::{COLUMNS, exception};
use super::lifecycle::Around;
use super::principal;
use super::transfer::{ExportedException, ExportedFile, too_new};
use crate::permissions::MODULE_MANAGE;
use crate::{Activities, Exception, ModuleId, sql};

/// How many exceptions go in a part.
const PART: i64 = 1_000;

/// What activities keeps of people in a course module: their exceptions.
pub const HOOKS: CourseModuleHooks = CourseModuleHooks {
    people: Some(PeopleHooks {
        export: exceptions,
        import: bring_exceptions,
    }),
    ..CourseModuleHooks::NONE
};

/// A part of what people did in a course module.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportedPeople {
    /// The version of the contract of activities it was written with.
    pub contract: u32,
    /// Which course module it was.
    pub module: Uuid,
    /// The type or the module that keeps it.
    pub keeper: String,
    /// The version of the format of that module.
    pub format: u32,
    /// The data.
    pub data: Value,
    /// Every file it names.
    pub files: Vec<ExportedFile>,
    /// Where the next part starts; none for the last one.
    pub next: Option<PeopleAfter>,
}

/// Where a part of what people did starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeopleAfter {
    /// The type or the module that gives it.
    pub keeper: String,
    /// Where its part before ended; none for its first one.
    pub after: Option<Value>,
}

/// Takes out a part of the exceptions of people.
fn exceptions(export: PeopleExport<'_>) -> ActivityFuture<'_, PeoplePart> {
    Box::pin(async move {
        let after = export
            .after
            .and_then(Value::as_str)
            .and_then(|id| id.parse().ok())
            .unwrap_or(Uuid::nil());
        export
            .services
            .service::<Activities>()?
            .people_exceptions_in(export.conn, ModuleId::from_uuid(export.module), after)
            .await
    })
}

/// Brings in a part of the exceptions of people.
fn bring_exceptions(import: ModuleImport<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let exceptions: Vec<ExportedException> = serde_json::from_value(import.data.clone())
            .map_err(|_| Error::validation("activities.export_unreadable", Vec::new()))?;
        let module = ModuleId::from_uuid(import.into.module);
        import
            .into
            .services
            .service::<Activities>()?
            .import_exceptions_in(import.into.conn, module, &exceptions, import.identities)
            .await
    })
}

impl Activities {
    /// Takes out a part of what people did in a course module, the first one or the one that starts where the last
    /// ended; needs `activities.module.manage` in it. Each part is read as of one moment.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `validation` (`activities.export_place_unknown`) for a place no part gave, and
    /// those of the module that keeps it.
    pub async fn export_people(
        &self,
        actor: &Actor,
        id: ModuleId,
        after: Option<&PeopleAfter>,
        services: &ServiceContext,
    ) -> Result<ExportedPeople> {
        let mut tx = self.reading().await?;
        let module = self.stored_in(&mut tx, id, false).await?;
        self.access
            .require_while_frozen_in(&mut tx, actor, MODULE_MANAGE, module.scope)
            .await?;
        let mut keepers = self
            .hooks_of(&module.type_code)
            .into_iter()
            .filter_map(|(name, hooks)| Some((name, hooks.format, hooks.people?)))
            .skip_while(|(name, ..)| after.is_some_and(|a| a.keeper != *name));
        let (keeper, format, hooks) = keepers.next().ok_or_else(|| {
            Error::validation(
                "activities.export_place_unknown",
                vec![FieldError::new("after", "one_of")],
            )
        })?;
        let mut files = Vec::new();
        let part = (hooks.export)(PeopleExport {
            module: id.as_uuid(),
            type_code: &module.type_code,
            after: after.and_then(|a| a.after.as_ref()),
            files: &mut files,
            conn: &mut tx,
            services,
        })
        .await?;
        let next = match part.next {
            Some(next) => Some((keeper, Some(next))),
            None => keepers.next().map(|(name, ..)| (name, None)),
        };
        Ok(ExportedPeople {
            contract: ACTIVITY_CONTRACT,
            module: id.as_uuid(),
            keeper: keeper.to_owned(),
            format,
            data: part.data,
            files: self.exported_files_in(&mut tx, &files).await?,
            next: next.map(|(keeper, after)| PeopleAfter {
                keeper: keeper.to_owned(),
                after,
            }),
        })
    }

    /// Brings a part of what people did into a course module that came before; needs `activities.module.manage` in it.
    /// The parts are brought in the order they were taken out, with the same `identities`, in which each notes what a
    /// later one may name. What belongs to a person or a file that did not come is left out.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `conflict` (`activities.export_too_new`) for a part a newer version wrote, and
    /// those of the module that keeps it.
    pub async fn import_people(
        &self,
        actor: &Actor,
        id: ModuleId,
        part: &ExportedPeople,
        identities: &mut Identities,
        services: &ServiceContext,
    ) -> Result<()> {
        if part.contract > ACTIVITY_CONTRACT {
            return Err(too_new("contract"));
        }
        let mut tx = self.db.begin().await?;
        let module = self.stored_in(&mut tx, id, true).await?;
        self.access
            .require_in(&mut tx, actor, MODULE_MANAGE, module.scope)
            .await?;
        let mut keepers = self.hooks_of(&module.type_code).into_iter();
        let Some((_, hooks)) = keepers.find(|(name, _)| *name == part.keeper) else {
            return Ok(());
        };
        if part.format > hooks.format {
            return Err(too_new(&part.keeper));
        }
        let Some(people) = hooks.people else { return Ok(()) };
        let around = Around {
            course: self.course_of_module_in(&mut tx, id).await?,
            before: None,
            actor: principal(actor),
            services,
        };
        (people.import)(ModuleImport {
            into: around.change(&mut tx, &module),
            data: &part.data,
            format: part.format,
            identities,
        })
        .await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// A part of the exceptions of the people of a course module, after one of them.
    async fn people_exceptions_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
        after: Uuid,
    ) -> Result<PeoplePart> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where course_module_id = $1 and account_id is not null and id > $2
             order by id limit $3",
            self.table("exception")
        )))
        .bind(module.as_uuid())
        .bind(after)
        .bind(PART)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let found: Vec<Exception> = rows.iter().map(exception).collect();
        let whole = i64::try_from(found.len()).is_ok_and(|n| n == PART);
        let next = found.last().filter(|_| whole).map(|last| json!(last.id));
        let taken: Vec<ExportedException> = found.into_iter().map(ExportedException::from).collect();
        Ok(PeoplePart {
            data: json!(taken),
            next,
        })
    }
}
