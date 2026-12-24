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
// @package   kampus-records
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! The grade records of a course module along its life: a type declares the grades it gives, and their records are added
//! with the course module, follow its title and its highest grade, go with its copy without any grade, start again with
//! it, and are taken out and brought in with it. Each is the work of a hook of activities, in its transaction.

use kampus_access::PrincipalId;
use kampus_activities::{Activities, ModuleId};
use kampus_common::{Error, Result, Timestamp};
use kampus_courses::CourseId;
use kampus_module::strings::{FALLBACK, Strings};
use kampus_module::{
    ActivityFuture, CourseModuleHooks, GradeItemDeclaration, Identities, ModuleChange, ModuleCopy,
    ModuleExport, ModuleImport, ModuleReset, PeopleExport, PeopleHooks, PeoplePart,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::{RECORD_COLUMNS, record};
use crate::{Record, RecordFields, RecordId, Records, events, sql};

/// The most characters of the title of a record.
const TITLE: usize = 200;

/// What records does with the grades of a course module at each moment of its life.
pub const HOOKS: CourseModuleHooks = CourseModuleHooks {
    created: Some(declared),
    updated: Some(declared),
    copied: Some(copied),
    reset: Some(reset),
    export: Some(export),
    import: Some(import),
    people: Some(PeopleHooks {
        export: export_grades,
        import: import_grades,
    }),
    ..CourseModuleHooks::NONE
};

/// Adds the records of the grades a course module gives, or brings them up to date with it.
fn declared(mut change: ModuleChange<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let activities = change.services.service::<Activities>()?;
        let Some((provider, declared)) = activities.type_provider(change.type_code) else {
            return Ok(());
        };
        if declared.grades.is_empty() {
            return Ok(());
        }
        let records = change.services.service::<Records>()?;
        let names = Strings::of(&[provider]);
        for item in declared.grades {
            records.keep_item_in(&names, item, &mut change).await?;
        }
        Ok(())
    })
}

/// Gives a copy the records of the original, with what teachers set on them and no grade.
fn copied(copy: ModuleCopy<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let records = copy.copy.services.service::<Records>()?;
        let (source, target) = (copy.source, copy.copy.module);
        let ModuleChange {
            scope,
            course,
            type_code,
            title,
            settings,
            actor,
            conn,
            services,
            ..
        } = copy.copy;
        declared(ModuleChange {
            module: target,
            scope,
            course,
            type_code,
            title,
            settings,
            actor,
            conn: &mut *conn,
            services,
        })
        .await?;
        records.carry_items_in(conn, source, target).await
    })
}

/// Takes away the grades people got on a course module.
fn reset(reset: ModuleReset<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        reset
            .services
            .service::<Records>()?
            .clear_module_in(reset.conn, ModuleId::from_uuid(reset.module), reset.actor)
            .await
    })
}

/// Takes the records of a course module out.
fn export(export: ModuleExport<'_>) -> ActivityFuture<'_, Value> {
    Box::pin(async move {
        let records = export.services.service::<Records>()?;
        let items = records
            .exported_items_in(export.conn, export.module)
            .await?;
        Ok(json!(items))
    })
}

/// Brings the records of a course module in.
fn import(import: ModuleImport<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let items: Vec<ExportedItem> = serde_json::from_value(import.data.clone())
            .map_err(|_| Error::validation("activities.export_unreadable", Vec::new()))?;
        import
            .into
            .services
            .service::<Records>()?
            .import_items_in(import.into.conn, import.into.module, &items)
            .await
    })
}

/// Takes a part of the grades people have on a course module out.
fn export_grades(export: PeopleExport<'_>) -> ActivityFuture<'_, PeoplePart> {
    Box::pin(async move {
        let after = export
            .after
            .and_then(|after| serde_json::from_value(after.clone()).ok())
            .unwrap_or((i32::MIN, Uuid::nil()));
        export
            .services
            .service::<Records>()?
            .exported_grades_in(export.conn, export.module, after)
            .await
    })
}

/// Brings a part of the grades of the people who are here in.
fn import_grades(import: ModuleImport<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let grades: Vec<ExportedGrade> = serde_json::from_value(import.data.clone())
            .map_err(|_| Error::validation("activities.export_unreadable", Vec::new()))?;
        let module = ModuleId::from_uuid(import.into.module);
        import
            .into
            .services
            .service::<Records>()?
            .import_grades_in(import.into.conn, module, &grades, import.identities)
            .await
    })
}

/// How many grades go in a part.
const PART: i64 = 1_000;

/// What a teacher sets on the record of a grade beyond what the course module says of it.
#[derive(Debug, Serialize, Deserialize)]
struct ExportedItem {
    /// The number of the grade in the type.
    number: i32,
    /// The grade that passes.
    pass: Option<Decimal>,
    /// Its weight.
    weight: Decimal,
    /// Whether it counts on top.
    extra_credit: bool,
    /// What grades are multiplied by.
    multiplier: Decimal,
    /// What is added to grades.
    offset: Decimal,
    /// Hidden until then.
    hidden_until: Option<Timestamp>,
}

/// The grade of a person.
#[derive(Debug, Serialize, Deserialize)]
struct ExportedGrade {
    /// The number of the grade in the type.
    number: i32,
    /// The person.
    account: Uuid,
    /// The grade as given.
    raw: Option<Decimal>,
    /// The grade that counts.
    counts: Option<Decimal>,
    /// The grade as text.
    text: Option<String>,
    /// What was told to the person with it.
    feedback: Option<String>,
    /// Whether a teacher set what counts.
    overridden: bool,
    /// Whether it is left out of the totals.
    excluded: bool,
}

/// A setting of a course module as a number.
fn number(change: &ModuleChange<'_>, key: &str) -> Option<Decimal> {
    match change.settings.get(key)? {
        Value::Number(n) => n.to_string().parse().ok(),
        _ => None,
    }
}

/// The title of the record of a grade: that of the course module, with the name of the grade when its type gives several.
fn title_of(names: &Strings, language: &str, item: &GradeItemDeclaration, module: &str) -> String {
    let name = item.name.and_then(|key| names.text(language, key));
    let title = name.map_or_else(|| module.to_owned(), |name| format!("{module} ({name})"));
    title.chars().take(TITLE).collect()
}

impl Records {
    /// Keeps the record of one of the grades of a course module as its settings say: with its title, its highest grade
    /// and the grade that passes. A course module that is no longer graded loses the record, unless someone has a grade.
    async fn keep_item_in(
        &self,
        names: &Strings,
        item: &GradeItemDeclaration,
        change: &mut ModuleChange<'_>,
    ) -> Result<()> {
        let module = ModuleId::from_uuid(change.module);
        let existing = self.item_in(&mut *change.conn, module, item.number).await?;
        let max = number(change, item.max).unwrap_or_default();
        if max <= Decimal::ZERO {
            return match existing {
                Some(record) => self.drop_item_in(&mut *change.conn, &record, change.actor).await,
                None => Ok(()),
            };
        }
        let course = self
            .courses
            .course_in(&mut *change.conn, CourseId::from_uuid(change.course))
            .await?;
        let language = course.language_code.as_deref().unwrap_or(FALLBACK);
        let title = title_of(names, language, item, change.title);
        let mut fields = RecordFields::new(&title, max);
        fields.pass_grade = match item.pass {
            Some(key) => number(change, key).filter(|pass| *pass > Decimal::ZERO),
            None => existing.and_then(|r| r.pass_grade).filter(|pass| *pass <= max),
        };
        self.declare_activity_record_in(&mut *change.conn, module, item.number, fields)
            .await
            .map(drop)
    }

    /// The record of one of the grades of a course module.
    pub(super) async fn item_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
        number: i32,
    ) -> Result<Option<Record>> {
        let row = sqlx::query(sql(format!(
            "select {RECORD_COLUMNS} from {} where course_module_id = $1 and item_number = $2",
            self.table("record")
        )))
        .bind(module.as_uuid())
        .bind(number)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.as_ref().map(record))
    }

    /// Removes the record of a grade a course module no longer gives.
    async fn drop_item_in(
        &self,
        conn: &mut PgConnection,
        record: &Record,
        actor: Option<Uuid>,
    ) -> Result<()> {
        if self.graded_in(&mut *conn, record.id).await? {
            return Err(Error::conflict("records.record_has_grades"));
        }
        let readers = self.read_by_formulas_in(&mut *conn, record.id).await?;
        if readers > 0 {
            return Err(
                Error::conflict("records.record_used_by_formula").with_param("formulas", readers.to_string())
            );
        }
        let course = self.courses.course_in(&mut *conn, record.course).await?;
        self.publish_in(
            &mut *conn,
            events::RECORD_DELETED,
            &course,
            record.id,
            None,
            actor,
        )
        .await?;
        sqlx::query(sql(format!("delete from {} where id = $1", self.table("record"))))
            .bind(record.id.as_uuid())
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        self.queue_course_in(conn, course.id).await
    }

    /// Sets on the records of a course module what teachers set on those of another, by the number of each.
    async fn carry_items_in(&self, conn: &mut PgConnection, source: Uuid, target: Uuid) -> Result<()> {
        sqlx::query(sql(format!(
            "update {t} r set weight = s.weight, extra_credit = s.extra_credit, multiplier = s.multiplier,
             offset_value = s.offset_value, hidden_until = s.hidden_until,
             pass_grade = coalesce(r.pass_grade, case when s.pass_grade <= r.\"max\" then s.pass_grade end)
             from {t} s where r.course_module_id = $2 and s.course_module_id = $1 and s.item_number = r.item_number",
            t = self.table("record")
        )))
        .bind(source)
        .bind(target)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Takes away every grade on a course module, with what was written of each, and has the totals of those who had one
    /// computed again. The records stay as teachers set them.
    ///
    /// # Errors
    ///
    /// `conflict` (`records.locked`) when a record of the course module, or a grade on it, is locked.
    async fn clear_module_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
        actor: Option<Uuid>,
    ) -> Result<()> {
        let rows: Vec<(Uuid, Uuid, bool)> = sqlx::query_as(sql(format!(
            "select r.id, r.course_id, r.locked_at is not null or exists (
                 select 1 from {} g where g.record_id = r.id and g.locked_at is not null)
             from {} r where r.course_module_id = $1 order by r.id for update of r",
            self.table("grade"),
            self.table("record")
        )))
        .bind(module.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let Some((_, course, _)) = rows.first() else {
            return Ok(());
        };
        if rows.iter().any(|(_, _, locked)| *locked) {
            return Err(Error::conflict("records.locked"));
        }
        let course = self
            .courses
            .course_in(&mut *conn, CourseId::from_uuid(*course))
            .await?;
        let records: Vec<Uuid> = rows.iter().map(|(id, _, _)| *id).collect();
        let had: Vec<(Uuid, Uuid)> = sqlx::query_as(sql(format!(
            "delete from {} where record_id = any($1) returning record_id, account_id",
            self.table("grade")
        )))
        .bind(&records)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "delete from {} where record_id = any($1)",
            self.table("entry")
        )))
        .bind(&records)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let changed: Vec<(RecordId, PrincipalId)> = had
            .into_iter()
            .map(|(record, account)| (RecordId::from_uuid(record), PrincipalId::from_uuid(account)))
            .collect();
        self.publish_grades_in(&mut *conn, events::GRADE_CHANGED, &course, &changed, actor)
            .await?;
        self.queue_course_in(conn, course.id).await
    }

    /// What teachers set on the records of a course module.
    async fn exported_items_in(&self, conn: &mut PgConnection, module: Uuid) -> Result<Vec<ExportedItem>> {
        let rows = sqlx::query(sql(format!(
            "select {RECORD_COLUMNS} from {} where course_module_id = $1 order by item_number",
            self.table("record")
        )))
        .bind(module)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(record)
            .map(|found| ExportedItem {
                number: found.item_number.unwrap_or_default(),
                pass: found.pass_grade,
                weight: found.weight,
                extra_credit: found.extra_credit,
                multiplier: found.multiplier,
                offset: found.offset,
                hidden_until: found.hidden_until,
            })
            .collect())
    }

    /// A part of the grades on a course module as they are taken out, after that of a person on one of its records, each
    /// with the last feedback written with it.
    async fn exported_grades_in(
        &self,
        conn: &mut PgConnection,
        module: Uuid,
        (number, account): (i32, Uuid),
    ) -> Result<PeoplePart> {
        let rows = sqlx::query(sql(format!(
            "select r.item_number, g.account_id, g.raw, g.\"final\", g.\"text\", g.overridden, g.excluded, e.feedback from {} g
             join {} r on r.id = g.record_id
             left join lateral (select feedback from {} e where e.record_id = g.record_id
                 and e.account_id = g.account_id order by e.\"at\" desc, e.id desc limit 1) e on true
             where r.course_module_id = $1 and (r.item_number, g.account_id) > ($2, $3)
             order by r.item_number, g.account_id limit $4",
            self.table("grade"),
            self.table("record"),
            self.table("entry")
        )))
        .bind(module)
        .bind(number)
        .bind(account)
        .bind(PART)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let grades: Vec<ExportedGrade> = rows
            .iter()
            .map(|r| ExportedGrade {
                number: r.get("item_number"),
                account: r.get("account_id"),
                raw: r.get("raw"),
                counts: r.get("final"),
                text: r.get("text"),
                feedback: r.get("feedback"),
                overridden: r.get("overridden"),
                excluded: r.get("excluded"),
            })
            .collect();
        let whole = i64::try_from(grades.len()).is_ok_and(|n| n == PART);
        let next = grades.last().filter(|_| whole);
        Ok(PeoplePart {
            next: next.map(|last| json!((last.number, last.account))),
            data: json!(grades),
        })
    }

    /// Sets what came with a course module on its records.
    async fn import_items_in(
        &self,
        conn: &mut PgConnection,
        module: Uuid,
        items: &[ExportedItem],
    ) -> Result<()> {
        let module = ModuleId::from_uuid(module);
        let mut course = None;
        for item in items {
            let Some(record) = self.item_in(&mut *conn, module, item.number).await? else {
                continue;
            };
            course = Some(record.course);
            sqlx::query(sql(format!(
                "update {} set weight = $2, extra_credit = $3, multiplier = $4, offset_value = $5, hidden_until = $6,
                 pass_grade = coalesce(pass_grade, case when $7 <= \"max\" then $7 end) where id = $1",
                self.table("record")
            )))
            .bind(record.id.as_uuid())
            .bind(item.weight)
            .bind(item.extra_credit)
            .bind(item.multiplier)
            .bind(item.offset)
            .bind(item.hidden_until.map(|t| t.as_offset_date_time()))
            .bind(item.pass)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        match course {
            Some(course) => self.queue_course_in(conn, course).await,
            None => Ok(()),
        }
    }

    /// Writes grades that came after a course module, those of the people who are here and on the records it has, in two
    /// statements.
    async fn import_grades_in(
        &self,
        conn: &mut PgConnection,
        module: ModuleId,
        grades: &[ExportedGrade],
        identities: &Identities,
    ) -> Result<()> {
        let records: Vec<(i32, Uuid, Uuid)> = sqlx::query_as(sql(format!(
            "select item_number, id, course_id from {} where course_module_id = $1",
            self.table("record")
        )))
        .bind(module.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let of = |number| records.iter().find(|(n, ..)| *n == number).map(|(_, id, _)| *id);
        let rows: Vec<Value> = grades
            .iter()
            .filter_map(|grade| {
                let account = identities.get(Identities::ACCOUNT, grade.account)?;
                Some(json!({
                    "id": Uuid::now_v7(), "record_id": of(grade.number)?, "account_id": account, "raw": grade.raw, "counts": grade.counts,
                    "text": grade.text, "feedback": grade.feedback, "overridden": grade.overridden,
                    "excluded": grade.excluded,
                }))
            })
            .collect();
        if rows.is_empty() {
            return Ok(());
        }
        let rows = json!(rows);
        sqlx::query(sql(format!(
            "insert into {} (record_id, account_id, raw, \"final\", \"text\", overridden, excluded)
             select r.record_id, r.account_id, r.raw, r.counts, r.\"text\", r.overridden, r.excluded
             from jsonb_to_recordset($1) as r(record_id uuid, account_id uuid, raw numeric, counts numeric, \"text\" text,
                 overridden boolean, excluded boolean) order by r.record_id, r.account_id
             on conflict do nothing",
            self.table("grade")
        )))
        .bind(&rows)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (id, record_id, account_id, raw, \"text\", feedback, source)
             select r.id, r.record_id, r.account_id, r.raw, r.\"text\", r.feedback, 'import'
             from jsonb_to_recordset($1) as r(id uuid, record_id uuid, account_id uuid, raw numeric, \"text\" text,
                 feedback text)",
            self.table("entry")
        )))
        .bind(&rows)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        match records.first() {
            Some((_, _, course)) => self.queue_course_in(conn, CourseId::from_uuid(*course)).await,
            None => Ok(()),
        }
    }
}
