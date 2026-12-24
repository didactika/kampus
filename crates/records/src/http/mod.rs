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
// ------------------------------------------------------------------------------

//! The HTTP routes of records: the tree of a course, its categories and records, the grades people get,
//! overrides and locks, and the reads a learner and a grader make.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_common::{Error, PageRequest, Result, Timestamp};
use kampus_courses::{CourseId, Place};
use kampus_identity::Identity;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id, if_match, with_etag};
use kampus_module::{Operation, ServiceContext};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::permissions::{GRADE, HIDE, LOCK, MANAGE, OVERRIDE};
use crate::{
    Band, CategoryFields, CategoryId, GradeWrite, RecordFields, RecordId, Records, ScaleFields, Source,
};

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[RECORDS, GRADES, SCALES];

/// The operations of the tree of categories and grade records.
const RECORDS: &[Operation] = &[
    Operation::get(
        "/courses/{id}/records",
        "The categories and grade records of a course, with the scales and letters they use and how grades are shown",
    )
    .returns::<crate::Tree>(),
    Operation::post(
        "/courses/{id}/records/categories",
        "Add a category to the records of a course",
    )
    .body::<NewCategory>()
    .creates::<crate::Category>(),
    Operation::put("/record-categories/{id}", "Replace a category of records")
        .body::<crate::CategoryFields>()
        .returns::<crate::Category>(),
    Operation::delete("/record-categories/{id}", "Delete a category of records").no_content(),
    Operation::post(
        "/record-categories/{id}/move",
        "Move a category of records, with everything in it, under another and/or to another place",
    )
    .body::<MoveCategory>()
    .returns::<crate::Category>(),
    Operation::post("/courses/{id}/records/items", "Add a grade record to a course")
        .body::<NewRecord>()
        .creates::<crate::Record>(),
    Operation::get("/records/{id}", "A grade record, with its version as ETag").returns::<crate::Record>(),
    Operation::put("/records/{id}", "Replace a grade record")
        .body::<crate::RecordFields>()
        .returns::<crate::Record>(),
    Operation::delete("/records/{id}", "Delete a grade record").no_content(),
    Operation::post(
        "/records/{id}/move",
        "Move a grade record to another category and/or place",
    )
    .body::<MoveRecord>()
    .returns::<crate::Record>(),
    Operation::put("/records/{id}/lock", "Lock a grade record against changes").returns::<crate::Record>(),
    Operation::delete("/records/{id}/lock", "Unlock a grade record").returns::<crate::Record>(),
    Operation::get(
        "/records/{id}/formula",
        "The formula of a calculated record, if any",
    )
    .returns::<Option<crate::Formula>>(),
    Operation::put("/records/{id}/formula", "Set the formula of a record")
        .body::<FormulaBody>()
        .returns::<crate::Formula>(),
    Operation::delete("/records/{id}/formula", "Remove the formula of a record").no_content(),
];

/// The operations of grades.
const GRADES: &[Operation] = &[
    Operation::put(
        "/records/{id}/grades",
        "Set grades of a record, with what changed",
    )
    .body::<Grades>()
    .returns::<Vec<crate::GradeChange>>(),
    Operation::get(
        "/records/{id}/grades/{account}",
        "The grade of a person in a record, with its history",
    )
    .returns::<crate::Detail>(),
    Operation::put(
        "/records/{id}/grades/{account}/override",
        "Override the grade of a person",
    )
    .body::<Override>()
    .returns::<crate::GradeChange>(),
    Operation::delete(
        "/records/{id}/grades/{account}/override",
        "Clear the override of a grade",
    )
    .returns::<crate::GradeChange>(),
    Operation::put("/records/{id}/grades/{account}/lock", "Lock a grade").returns::<crate::Grade>(),
    Operation::delete("/records/{id}/grades/{account}/lock", "Unlock a grade").returns::<crate::Grade>(),
    Operation::put(
        "/records/{id}/grades/{account}/hidden",
        "Hide a grade from its person until a date",
    )
    .body::<Hidden>()
    .returns::<crate::Grade>(),
    Operation::delete("/records/{id}/grades/{account}/hidden", "Show a hidden grade")
        .returns::<crate::Grade>(),
    Operation::put(
        "/records/{id}/grades/{account}/excluded",
        "Leave a grade out of the aggregations",
    )
    .returns::<crate::Grade>(),
    Operation::delete(
        "/records/{id}/grades/{account}/excluded",
        "Count a grade in the aggregations again",
    )
    .returns::<crate::Grade>(),
    Operation::get(
        "/courses/{id}/grader-report",
        "A page of the grader report of a course, by name (query `search`, `active`, `limit`, `after`)",
    )
    .returns::<crate::Report>(),
    Operation::get("/courses/{id}/exports", "The exports of grades of a course")
        .returns::<Vec<crate::Export>>(),
    Operation::post(
        "/courses/{id}/exports",
        "Ask for an export of the grades of a course",
    )
    .body::<NewExport>()
    .answers::<crate::Export>(202),
    Operation::get("/exports/{id}", "An export of grades").returns::<crate::Export>(),
    Operation::get(
        "/my-courses",
        "The total of the caller in each of some courses: query `course`, once for each, up to a hundred; one without a \
         total, or whose grades the caller may not see, is left out",
    )
    .returns::<Vec<crate::CourseTotal>>(),
    Operation::get("/courses/{id}/my-grades", "The grades of the caller in a course")
        .returns::<Vec<crate::Grade>>(),
    Operation::get(
        "/courses/{id}/grades/{account}",
        "The grades of a person in a course",
    )
    .returns::<Vec<crate::Grade>>(),
];

/// The operations of scales and letters.
const SCALES: &[Operation] = &[
    Operation::get("/scopes/{id}/scales", "The scales defined in a scope").returns::<Vec<crate::Scale>>(),
    Operation::post("/scopes/{id}/scales", "Define a scale in a scope")
        .body::<ScaleFields>()
        .creates::<crate::Scale>(),
    Operation::delete(
        "/scopes/{id}/scales/{code}",
        "Stop offering a scale a scope defines; what is graded with it keeps it",
    )
    .no_content(),
    Operation::get("/scopes/{id}/letters", "The letters defined in a scope, if any")
        .returns::<Option<crate::LetterSet>>(),
    Operation::post("/scopes/{id}/letters", "Define the letters of a scope")
        .body::<NewLetters>()
        .creates::<crate::LetterSet>(),
    Operation::delete(
        "/scopes/{id}/letters",
        "Remove the letters of a scope, so those of the scope above apply",
    )
    .no_content(),
    Operation::get("/courses/{id}/scales", "The scales a course may use").returns::<Vec<crate::Scale>>(),
    Operation::get(
        "/courses/{id}/letters",
        "The letters that apply to a course, if any",
    )
    .returns::<Option<crate::LetterSet>>(),
];

/// The routes of records.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        records: context.service::<Records>().ok(),
        identity: context.service::<Identity>().ok(),
    };
    let personal = Router::new()
        .route("/my-courses", get(my_totals))
        .route_layer(axum::middleware::from_fn(kampus_access::http::person_only));
    Router::new()
        .merge(personal)
        .route("/courses/{id}/records", get(tree))
        .route(
            "/courses/{id}/records/categories",
            axum::routing::post(add_category),
        )
        .route(
            "/record-categories/{id}",
            put(update_category).delete(delete_category),
        )
        .route("/record-categories/{id}/move", axum::routing::post(move_category))
        .route("/courses/{id}/records/items", axum::routing::post(add_record))
        .route(
            "/records/{id}",
            get(read_record).put(update_record).delete(delete_record),
        )
        .route("/records/{id}/move", axum::routing::post(move_record))
        .route("/records/{id}/lock", put(lock_record).delete(unlock_record))
        .route(
            "/records/{id}/formula",
            get(formula).put(set_formula).delete(remove_formula),
        )
        .route("/records/{id}/grades", put(set_grades))
        .route("/records/{id}/grades/{account}", get(grade))
        .route(
            "/records/{id}/grades/{account}/override",
            put(override_grade).delete(clear_override),
        )
        .route(
            "/records/{id}/grades/{account}/lock",
            put(lock_grade).delete(unlock_grade),
        )
        .route(
            "/records/{id}/grades/{account}/hidden",
            put(hide_grade).delete(show_grade),
        )
        .route(
            "/records/{id}/grades/{account}/excluded",
            put(exclude_grade).delete(include_grade),
        )
        .route("/scopes/{id}/scales", get(scales_in).post(define_scale))
        .route(
            "/scopes/{id}/scales/{code}",
            axum::routing::delete(withdraw_scale),
        )
        .route(
            "/scopes/{id}/letters",
            get(letters_in).post(define_letters).delete(remove_letters),
        )
        .route("/courses/{id}/scales", get(course_scales))
        .route("/courses/{id}/letters", get(course_letters))
        .route("/courses/{id}/grader-report", get(report))
        .route("/courses/{id}/exports", get(exports).post(request_export))
        .route("/exports/{id}", get(read_export))
        .route("/courses/{id}/my-grades", get(my_grades))
        .route("/courses/{id}/grades/{account}", get(grades_of))
        .with_state(shared)
}

/// What the handlers share.
#[derive(Debug, Clone)]
struct Shared {
    /// The service.
    records: Option<Records>,
    /// Identity, for the permissions API tokens carry.
    identity: Option<Identity>,
}

impl Shared {
    /// The service.
    fn records(&self) -> Result<&Records> {
        self.records
            .as_ref()
            .ok_or_else(|| Error::internal("records.service_missing"))
    }

    /// The actor of an operation that needs a permission in a scope.
    async fn acting<'c>(
        &self,
        caller: &'c Caller,
        permission: &str,
        scope: ScopeId,
    ) -> Result<&'c kampus_access::Actor> {
        let identity = self
            .identity
            .as_ref()
            .ok_or_else(|| Error::internal("records.identity_missing"))?;
        caller.acting(identity, permission, scope).await
    }
}

/// A category to add.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct NewCategory {
    /// The category it goes under; the root of the course when left out.
    #[serde(default)]
    parent: Option<CategoryId>,
    /// Where among its siblings.
    #[serde(default)]
    place: Place<CategoryId>,
    /// Its fields.
    #[serde(flatten)]
    fields: CategoryFields,
}

/// A grade record to add.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct NewRecord {
    /// The category it goes in; the root of the course when left out.
    #[serde(default)]
    category: Option<CategoryId>,
    /// Its fields.
    #[serde(flatten)]
    fields: RecordFields,
}

/// Where a grade record goes.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct MoveRecord {
    /// The category; the root of the course when left out.
    #[serde(default)]
    category: Option<CategoryId>,
    /// Where among the records of the category.
    #[serde(default)]
    place: Place<RecordId>,
}

/// Where a category goes.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct MoveCategory {
    /// The category it goes under; the root of the course when left out.
    #[serde(default)]
    parent: Option<CategoryId>,
    /// Where among the categories under it.
    #[serde(default)]
    place: Place<CategoryId>,
}

/// Grades to set.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Grades {
    /// The grades.
    grades: Vec<GradeWrite>,
    /// Where they come from; those a teacher sets unless an import says otherwise.
    #[serde(default)]
    source: Option<Source>,
}

/// An override.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Override {
    /// The grade that counts.
    value: Decimal,
    /// What the grader says about it.
    #[serde(default)]
    feedback: Option<String>,
}

/// A date a grade is hidden until.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Hidden {
    /// The date.
    until: Timestamp,
}

/// Which page of the grader report to read.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ReportQuery {
    /// The words the names of the people have.
    #[serde(default)]
    search: Option<String>,
    /// Only those who take part now, or only those who no longer do; both without it.
    #[serde(default)]
    active: Option<bool>,
    /// How many people a page holds.
    #[serde(default)]
    limit: Option<u32>,
    /// The cursor of the page before.
    #[serde(default)]
    after: Option<String>,
}

/// The records of a course.
async fn tree(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(shared.records()?.tree(&caller.actor, id(&course)?).await?).into_response())
}

/// Adds a category.
async fn add_category(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
    Body(body): Body<NewCategory>,
) -> ApiResult<Response> {
    let course: CourseId = id(&course)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, MANAGE, records.course_scope(course).await?)
        .await?;
    let created = records
        .define_category(actor, course, body.parent, body.fields, body.place)
        .await?;
    let version = created.version;
    Ok(with_etag((StatusCode::CREATED, Json(created)), version))
}

/// Replaces a category on the version it was read at.
async fn update_category(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
    headers: HeaderMap,
    Body(fields): Body<CategoryFields>,
) -> ApiResult<Response> {
    let category: CategoryId = id(&category)?;
    let records = shared.records()?;
    let expected = Some(if_match(&headers)?);
    let actor = shared
        .acting(&caller, MANAGE, records.category_scope(category).await?)
        .await?;
    let updated = records.update_category(actor, category, fields, expected).await?;
    let version = updated.version;
    Ok(with_etag(Json(updated), version))
}

/// Moves a category to a parent and a place.
async fn move_category(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
    Body(to): Body<MoveCategory>,
) -> ApiResult<Response> {
    let category: CategoryId = id(&category)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, MANAGE, records.category_scope(category).await?)
        .await?;
    let moved = records
        .move_category(actor, category, to.parent, to.place)
        .await?;
    let version = moved.version;
    Ok(with_etag(Json(moved), version))
}

/// Deletes an empty category.
async fn delete_category(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
) -> ApiResult<StatusCode> {
    let category: CategoryId = id(&category)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, MANAGE, records.category_scope(category).await?)
        .await?;
    records.delete_category(actor, category).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds a manual grade record.
async fn add_record(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
    Body(body): Body<NewRecord>,
) -> ApiResult<Response> {
    let course: CourseId = id(&course)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, MANAGE, records.course_scope(course).await?)
        .await?;
    let created = records
        .define_record(actor, course, body.category, body.fields)
        .await?;
    let version = created.version;
    Ok(with_etag((StatusCode::CREATED, Json(created)), version))
}

/// A grade record.
async fn read_record(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
) -> ApiResult<Response> {
    let found = shared.records()?.record(&caller.actor, id(&record)?).await?;
    let version = found.version;
    Ok(with_etag(Json(found), version))
}

/// Replaces the settings of a grade record on the version it was read at.
async fn update_record(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
    headers: HeaderMap,
    Body(fields): Body<RecordFields>,
) -> ApiResult<Response> {
    let record: RecordId = id(&record)?;
    let records = shared.records()?;
    let expected = Some(if_match(&headers)?);
    let actor = shared
        .acting(&caller, MANAGE, records.record_scope(record).await?)
        .await?;
    let updated = records.update_record(actor, record, fields, expected).await?;
    let version = updated.version;
    Ok(with_etag(Json(updated), version))
}

/// Moves a grade record to a category and a place.
async fn move_record(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
    Body(to): Body<MoveRecord>,
) -> ApiResult<Response> {
    let record: RecordId = id(&record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, MANAGE, records.record_scope(record).await?)
        .await?;
    let moved = records.move_record(actor, record, to.category, to.place).await?;
    let version = moved.version;
    Ok(with_etag(Json(moved), version))
}

/// Deletes a manual grade record.
async fn delete_record(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
) -> ApiResult<StatusCode> {
    let record: RecordId = id(&record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, MANAGE, records.record_scope(record).await?)
        .await?;
    records.delete_record(actor, record).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Locks a grade record.
async fn lock_record(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
) -> ApiResult<Response> {
    locking(&shared, &caller, &record, true).await
}

/// Unlocks a grade record.
async fn unlock_record(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
) -> ApiResult<Response> {
    locking(&shared, &caller, &record, false).await
}

/// Locks or unlocks a grade record.
async fn locking(shared: &Shared, caller: &Caller, record: &str, locked: bool) -> ApiResult<Response> {
    let record: RecordId = id(record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(caller, LOCK, records.record_scope(record).await?)
        .await?;
    Ok(Json(records.set_record_locked(actor, record, locked).await?).into_response())
}

/// Sets the grades of people on a record.
async fn set_grades(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
    Body(body): Body<Grades>,
) -> ApiResult<Response> {
    let record: RecordId = id(&record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, GRADE, records.record_scope(record).await?)
        .await?;
    let changes = records
        .set_grades(actor, record, body.grades, body.source.unwrap_or(Source::Teacher))
        .await?;
    Ok(Json(changes).into_response())
}

/// One grade with its entries.
async fn grade(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    let detail = shared
        .records()?
        .grade_detail(&caller.actor, id(&record)?, id(&account)?)
        .await?;
    Ok(Json(detail).into_response())
}

/// Overrides a grade.
async fn override_grade(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
    Body(body): Body<Override>,
) -> ApiResult<Response> {
    let record: RecordId = id(&record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, OVERRIDE, records.record_scope(record).await?)
        .await?;
    let change = records
        .override_grade(actor, record, id(&account)?, body.value, body.feedback.as_deref())
        .await?;
    Ok(Json(change).into_response())
}

/// Removes the override of a grade.
async fn clear_override(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    let record: RecordId = id(&record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, OVERRIDE, records.record_scope(record).await?)
        .await?;
    let change = records.clear_override(actor, record, id(&account)?).await?;
    Ok(Json(change).into_response())
}

/// Locks a grade.
async fn lock_grade(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    locking_grade(&shared, &caller, &record, &account, true).await
}

/// Unlocks a grade.
async fn unlock_grade(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    locking_grade(&shared, &caller, &record, &account, false).await
}

/// Locks or unlocks a grade.
async fn locking_grade(
    shared: &Shared,
    caller: &Caller,
    record: &str,
    account: &str,
    locked: bool,
) -> ApiResult<Response> {
    let record: RecordId = id(record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(caller, LOCK, records.record_scope(record).await?)
        .await?;
    let found = records
        .set_grade_locked(actor, record, id(account)?, locked)
        .await?;
    Ok(Json(found).into_response())
}

/// Hides a grade until a date.
async fn hide_grade(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
    Body(body): Body<Hidden>,
) -> ApiResult<Response> {
    hiding(&shared, &caller, &record, &account, Some(body.until)).await
}

/// Shows a hidden grade.
async fn show_grade(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    hiding(&shared, &caller, &record, &account, None).await
}

/// Hides a grade until a date, or shows it.
async fn hiding(
    shared: &Shared,
    caller: &Caller,
    record: &str,
    account: &str,
    until: Option<Timestamp>,
) -> ApiResult<Response> {
    let record: RecordId = id(record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(caller, HIDE, records.record_scope(record).await?)
        .await?;
    let found = records
        .set_grade_hidden(actor, record, id(account)?, until)
        .await?;
    Ok(Json(found).into_response())
}

/// A page of the grader report.
async fn report(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
    Query(query): Query<ReportQuery>,
) -> ApiResult<Response> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let found = shared
        .records()?
        .grader_report(
            &caller.actor,
            id(&course)?,
            query.search.as_deref(),
            query.active,
            &page,
        )
        .await?;
    Ok(Json(found).into_response())
}

/// The grades of the caller in a course.
async fn my_grades(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<Response> {
    let account = match &caller.actor {
        kampus_access::Actor::Principal(p) | kampus_access::Actor::ViewAs(p, _) => p.to_owned(),
        kampus_access::Actor::Visitor(_) => return Err(Error::permission_denied("access.denied").into()),
    };
    let found = shared
        .records()?
        .grades_for(&caller.actor, id(&course)?, account)
        .await?;
    Ok(Json(found).into_response())
}

/// The grades of a person in a course, as the caller may see them.
async fn grades_of(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((course, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    let found = shared
        .records()?
        .grades_for(&caller.actor, id(&course)?, id(&account)?)
        .await?;
    Ok(Json(found).into_response())
}

/// Leaves a grade out of the totals.
async fn exclude_grade(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    excluding(&shared, &caller, &record, &account, true).await
}

/// Counts a grade in the totals again.
async fn include_grade(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((record, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    excluding(&shared, &caller, &record, &account, false).await
}

/// Leaves a grade out of the totals, or counts it again.
async fn excluding(
    shared: &Shared,
    caller: &Caller,
    record: &str,
    account: &str,
    excluded: bool,
) -> ApiResult<Response> {
    let record: RecordId = id(record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(caller, OVERRIDE, records.record_scope(record).await?)
        .await?;
    let found = records
        .set_grade_excluded(actor, record, id(account)?, excluded)
        .await?;
    Ok(Json(found).into_response())
}

/// A letter set to define.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct NewLetters {
    /// Its bands.
    bands: Vec<Band>,
}

/// The scales available in a scope.
async fn scales_in(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(shared.records()?.scales_in(&caller.actor, id(&scope)?).await?).into_response())
}

/// Defines a scale in a scope.
async fn define_scale(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(fields): Body<ScaleFields>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = shared.acting(&caller, MANAGE, scope).await?;
    let created = shared.records()?.define_scale(actor, scope, fields).await?;
    Ok((StatusCode::CREATED, Json(created)).into_response())
}

/// Stops offering a scale a scope defines.
async fn withdraw_scale(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, code)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    let scope: ScopeId = id(&scope)?;
    let actor = shared.acting(&caller, MANAGE, scope).await?;
    shared.records()?.withdraw_scale(actor, scope, &code).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes the letters of a scope.
async fn remove_letters(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
) -> ApiResult<StatusCode> {
    let scope: ScopeId = id(&scope)?;
    let actor = shared.acting(&caller, MANAGE, scope).await?;
    shared.records()?.remove_letters(actor, scope).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The letter set that applies in a scope.
async fn letters_in(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(shared.records()?.letters_in(&caller.actor, id(&scope)?).await?).into_response())
}

/// Defines the letter set of a scope.
async fn define_letters(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(body): Body<NewLetters>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = shared.acting(&caller, MANAGE, scope).await?;
    let created = shared.records()?.define_letters(actor, scope, body.bands).await?;
    Ok((StatusCode::CREATED, Json(created)).into_response())
}

/// The scales available in a course.
async fn course_scales(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(
        shared
            .records()?
            .scales_of_course(&caller.actor, id(&course)?)
            .await?,
    )
    .into_response())
}

/// The letter set that applies in a course.
async fn course_letters(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(
        shared
            .records()?
            .letters_of_course(&caller.actor, id(&course)?)
            .await?,
    )
    .into_response())
}

/// The expression of a formula.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct FormulaBody {
    /// The expression, with the records it reads written `[[<record id>]]`.
    expression: String,
}

/// The formula of a record.
async fn formula(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(shared.records()?.formula(&caller.actor, id(&record)?).await?).into_response())
}

/// Gives a record a formula.
async fn set_formula(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
    Body(body): Body<FormulaBody>,
) -> ApiResult<Response> {
    let record: RecordId = id(&record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, MANAGE, records.record_scope(record).await?)
        .await?;
    Ok(Json(records.set_formula(actor, record, &body.expression).await?).into_response())
}

/// Removes the formula of a record.
async fn remove_formula(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(record): Path<String>,
) -> ApiResult<StatusCode> {
    let record: RecordId = id(&record)?;
    let records = shared.records()?;
    let actor = shared
        .acting(&caller, MANAGE, records.record_scope(record).await?)
        .await?;
    records.remove_formula(actor, record).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// An export to ask for.
#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
struct NewExport {
    /// Also the people who no longer take part.
    #[serde(default)]
    include_inactive: bool,
}

/// The exports the caller asked for in a course.
async fn exports(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(
        shared
            .records()?
            .grades_exports(&caller.actor, id(&course)?)
            .await?,
    )
    .into_response())
}

/// Asks for an export of the grades of a course.
async fn request_export(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
    Body(body): Body<NewExport>,
) -> ApiResult<Response> {
    let course: CourseId = id(&course)?;
    let records = shared.records()?;
    let actor = shared
        .acting(
            &caller,
            crate::permissions::EXPORT,
            records.course_scope(course).await?,
        )
        .await?;
    let asked = records
        .request_grades_export(actor, course, body.include_inactive)
        .await?;
    Ok((StatusCode::ACCEPTED, Json(asked)).into_response())
}

/// An export the caller asked for.
async fn read_export(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(export): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(
        shared
            .records()?
            .grades_export(&caller.actor, id(&export)?)
            .await?,
    )
    .into_response())
}

/// The totals of the caller in some courses.
async fn my_totals(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Query(pairs): Query<Vec<(String, String)>>,
) -> ApiResult<Response> {
    let courses = kampus_courses::support::asked::asked_courses(&pairs)?;
    let found = shared.records()?.my_totals(&caller.actor, &courses).await?;
    Ok(Json(found).into_response())
}
