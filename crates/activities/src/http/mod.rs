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

//! The HTTP routes of activities: the types, the course modules of a section and of one course module,
//! their files, the recycle bin, the external references of course modules, and the access conditions of
//! course modules and sections.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_access::{PrincipalId, ScopeId};
use kampus_common::{Error, PageRequest, Result};
use kampus_courses::{CourseId, Place, SectionId};
use kampus_db::references::ExternalReference;
use kampus_files::FileId;
use kampus_identity::Identity;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id, if_match, with_etag};
use kampus_module::{Operation, ServiceContext};
use serde::Deserialize;

use crate::permissions::{CONDITIONS_MANAGE, EXCEPTION_MANAGE, MODULE_MANAGE, VISITS_VIEW};
use crate::{Activities, Conditions, ExceptionId, ModuleFields, ModuleId, Restricted, Target, Values};

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[MODULES, EXCEPTIONS, VISITS];

/// The operations of course modules, their files, conditions, recycle bin and identifiers.
const MODULES: &[Operation] = &[
    Operation::get("/types", "The types of activity and material this build provides")
        .returns::<Vec<crate::ActivityType>>(),
    Operation::get(
        "/courses/{id}/course-modules",
        "The course modules of a course, section by section, as the caller may see them",
    )
    .returns::<Vec<crate::Module>>(),
    Operation::get(
        "/sections/{id}/course-modules",
        "The course modules of a section, as the caller may see them",
    )
    .returns::<Vec<crate::Module>>(),
    Operation::post(
        "/sections/{id}/course-modules",
        "Add a course module of a type to a section",
    )
    .body::<NewModule>()
    .creates::<crate::Module>(),
    Operation::get(
        "/course-modules/{id}",
        "A course module available to the caller, with its version as ETag",
    )
    .returns::<crate::Module>(),
    Operation::put("/course-modules/{id}", "Replace a course module")
        .body::<crate::ModuleFields>()
        .returns::<crate::Module>(),
    Operation::delete(
        "/course-modules/{id}",
        "Put a course module in the recycle bin (query `remove_conditions` takes away the conditions that depend on it)",
    )
    .no_content(),
    Operation::post(
        "/course-modules/{id}/move",
        "Move a course module to another section and/or place",
    )
    .body::<Destination>()
    .returns::<crate::Module>(),
    Operation::post("/course-modules/{id}/copy", "Copy a course module to a section")
        .body::<Destination>()
        .creates::<crate::Module>(),
    Operation::delete("/course-modules/{id}/bin", "Remove for good a course module waiting in the recycle bin").no_content(),
    Operation::post(
        "/course-modules/{id}/restore",
        "Restore a course module from the recycle bin",
    )
    .returns::<crate::Module>(),
    Operation::post(
        "/course-modules/{id}/reset",
        "Take away what people did in a course module, with their grades and their progress; what teachers prepared stays",
    )
    .returns::<crate::Module>(),
    Operation::get(
        "/courses/{id}/overview",
        "What the caller has to do in each course module of a course and, for whoever looks at the work of others, how many handed something in",
    )
    .returns::<Vec<crate::Overview>>(),
    Operation::get("/course-modules/{id}/file", "The file of a material").returns::<MaterialFile>(),
    Operation::put(
        "/course-modules/{id}/file",
        "Make an uploaded file the file of a material",
    )
    .body::<FileBody>()
    .returns::<MaterialFile>(),
    Operation::get(
        "/course-modules/{id}/conditions",
        "The access conditions of a course module",
    )
    .returns::<Option<crate::Conditions>>(),
    Operation::put(
        "/course-modules/{id}/conditions",
        "Replace the access conditions of a course module; null removes them",
    )
    .body::<Option<crate::Conditions>>()
    .returns::<Option<crate::Conditions>>(),
    Operation::get(
        "/course-modules/{id}/requirements",
        "What the caller must meet to open a course module they see, with whether they meet each part now",
    )
    .returns::<Vec<crate::Requirement>>(),
    Operation::get("/sections/{id}/conditions", "The access conditions of a section")
        .returns::<Option<crate::Conditions>>(),
    Operation::put(
        "/sections/{id}/conditions",
        "Replace the access conditions of a section; null removes them",
    )
    .body::<Option<crate::Conditions>>()
    .returns::<Option<crate::Conditions>>(),
    Operation::get("/courses/{id}/bin", "The recycle bin of a course").returns::<Vec<crate::BinItem>>(),
    Operation::get(
        "/course-modules/{id}/references",
        "The identifiers systems give a course module",
    )
    .returns::<Vec<kampus_db::references::ExternalReference>>(),
    Operation::put(
        "/course-modules/{id}/references/{system}",
        "Give a course module the identifier a system uses for it",
    )
    .body::<ExternalId>()
    .returns::<Vec<kampus_db::references::ExternalReference>>(),
    Operation::delete(
        "/course-modules/{id}/references/{system}",
        "Remove the identifier a system gave a course module",
    )
    .no_content(),
    Operation::get(
        "/campuses/{campus}/course-modules/by-reference/{system}/{external_id}",
        "The course module a system knows by an identifier in a campus",
    )
    .returns::<crate::Module>(),
    Operation::put(
        "/sections/{id}/course-modules/by-reference/{system}/{external_id}",
        "Update the course module a system knows by an identifier; 201 when it was created in the section",
    )
    .body::<NewModule>()
    .returns::<crate::Module>(),
];

/// The operations of exceptions to the settings of a course module.
const EXCEPTIONS: &[Operation] = &[
    Operation::get(
        "/course-modules/{id}/exceptions",
        "The exceptions of a course module",
    )
    .returns::<Vec<crate::Exception>>(),
    Operation::put(
        "/course-modules/{id}/exceptions/accounts/{account}",
        "Give a person an exception to the settings of a course module",
    )
    .body::<ExceptionBody>()
    .returns::<crate::Exception>(),
    Operation::put(
        "/course-modules/{id}/exceptions/groups/{group}",
        "Give a group an exception to the settings of a course module",
    )
    .body::<ExceptionBody>()
    .returns::<crate::Exception>(),
    Operation::get(
        "/course-modules/{id}/effective-values/{account}",
        "The settings of a course module as they apply to a person",
    )
    .returns::<crate::Values>(),
    Operation::delete("/exceptions/{id}", "Remove an exception").no_content(),
];

/// The operations of visits.
const VISITS: &[Operation] = &[
    Operation::post(
        "/courses/{id}/visits",
        "Note that the caller opened a course; a guest leaves none",
    )
    .no_content(),
    Operation::get(
        "/courses/{id}/last-visits",
        "When each of some people was last in a course: query `account`, once for each, up to a hundred",
    )
    .returns::<crate::LastVisits>(),
    Operation::get(
        "/courses/{id}/online",
        "Who is in a course now, among the people of its list the caller may see (query `limit`)",
    )
    .returns::<crate::Online>(),
];

/// The most people whose last visit is asked for at once.
const MOST_PEOPLE: usize = 100;

/// The file of a material.
#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
struct MaterialFile {
    /// The file.
    file: kampus_files::FileId,
}

/// The routes of activities.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        activities: context.service::<Activities>().ok(),
        identity: context.service::<Identity>().ok(),
        context: context.clone(),
    };
    let personal = Router::new()
        .route("/courses/{id}/visits", post(visit))
        .route_layer(axum::middleware::from_fn(kampus_access::http::person_only));
    Router::new()
        .route("/types", get(types))
        .route("/courses/{id}/course-modules", get(of_course))
        .route("/sections/{id}/course-modules", get(list).post(create))
        .route("/course-modules/{id}", get(read).put(update).delete(remove))
        .route("/course-modules/{id}/move", post(move_to))
        .route("/course-modules/{id}/copy", post(copy))
        .route("/course-modules/{id}/restore", post(restore))
        .route("/course-modules/{id}/reset", post(reset))
        .route("/courses/{id}/overview", get(overview))
        .route("/course-modules/{id}/bin", axum::routing::delete(empty_from_bin))
        .route("/course-modules/{id}/file", get(file).put(set_file))
        .route(
            "/course-modules/{id}/conditions",
            get(module_conditions).put(set_module_conditions),
        )
        .route("/course-modules/{id}/requirements", get(requirements))
        .route(
            "/sections/{id}/conditions",
            get(section_conditions).put(set_section_conditions),
        )
        .route("/courses/{id}/bin", get(bin))
        .route("/course-modules/{id}/exceptions", get(exceptions))
        .route(
            "/course-modules/{id}/exceptions/accounts/{account}",
            put(set_person_exception),
        )
        .route(
            "/course-modules/{id}/exceptions/groups/{group}",
            put(set_group_exception),
        )
        .route(
            "/course-modules/{id}/effective-values/{account}",
            get(effective_values),
        )
        .route("/exceptions/{id}", axum::routing::delete(remove_exception))
        .route("/course-modules/{id}/references", get(references))
        .route(
            "/course-modules/{id}/references/{system}",
            put(set_reference).delete(remove_reference),
        )
        .route(
            "/campuses/{campus}/course-modules/by-reference/{system}/{external_id}",
            get(by_reference),
        )
        .route(
            "/sections/{id}/course-modules/by-reference/{system}/{external_id}",
            put(upsert),
        )
        .route("/courses/{id}/last-visits", get(last_visits))
        .route("/courses/{id}/online", get(online))
        .merge(personal)
        .with_state(shared)
}

/// What the handlers share.
#[derive(Debug, Clone)]
struct Shared {
    /// The service.
    activities: Option<Activities>,
    /// Identity, for the permissions API tokens carry.
    identity: Option<Identity>,
    /// The services, for the kinds of access condition.
    context: ServiceContext,
}

impl Shared {
    /// The service.
    fn activities(&self) -> Result<&Activities> {
        self.activities
            .as_ref()
            .ok_or_else(|| Error::internal("activities.service_missing"))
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
            .ok_or_else(|| Error::internal("activities.identity_missing"))?;
        caller.acting(identity, permission, scope).await
    }
}

/// A course module to add.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct NewModule {
    /// Its type.
    #[serde(rename = "type")]
    type_code: String,
    /// Where among the course modules of the section.
    #[serde(default)]
    place: Place<ModuleId>,
    /// Its fields.
    #[serde(flatten)]
    fields: ModuleFields,
}

/// Where a course module goes.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Destination {
    /// The section.
    section: SectionId,
    /// Where among its course modules.
    #[serde(default)]
    place: Place<ModuleId>,
}

/// The file to make the file of a material.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct FileBody {
    /// A file uploaded into `activities.material`.
    file: FileId,
}

/// The identifier a system gives a course module.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ExternalId {
    /// The identifier.
    external_id: String,
}

/// The types of activity and material.
async fn types(State(shared): State<Shared>) -> ApiResult<Response> {
    Ok(Json(shared.activities()?.types().await?).into_response())
}

/// The course modules of a section the caller sees.
async fn list(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(section): Path<String>,
) -> ApiResult<Response> {
    let modules = shared
        .activities()?
        .available_modules(&caller.actor, id(&section)?, &shared.context)
        .await?;
    Ok(Json(modules).into_response())
}

/// The course modules of a course the caller enters.
async fn of_course(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<Response> {
    let modules = shared
        .activities()?
        .available_course_modules(&caller.actor, id(&course)?, &shared.context)
        .await?;
    Ok(Json(modules).into_response())
}

/// Adds a course module to a section.
async fn create(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(section): Path<String>,
    Body(body): Body<NewModule>,
) -> ApiResult<Response> {
    let section: SectionId = id(&section)?;
    let activities = shared.activities()?;
    let scope = activities.section_scope(section).await?;
    let actor = shared.acting(&caller, MODULE_MANAGE, scope).await?;
    let created = activities
        .create_module(
            actor,
            section,
            &body.type_code,
            body.fields,
            body.place,
            &shared.context,
        )
        .await?;
    let version = created.version;
    Ok(with_etag((StatusCode::CREATED, Json(created)), version))
}

/// A course module the caller sees.
async fn read(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let found = shared
        .activities()?
        .available_module(&caller.actor, id(&module)?, &shared.context)
        .await?;
    let version = found.version;
    Ok(with_etag(Json(found), version))
}

/// Replaces a course module, on the version it was read at.
async fn update(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    headers: HeaderMap,
    Body(fields): Body<ModuleFields>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let expected = Some(if_match(&headers)?);
    let actor = shared
        .acting(&caller, MODULE_MANAGE, activities.scope_of(module).await?)
        .await?;
    let updated = activities
        .update_module(actor, module, fields, expected, &shared.context)
        .await?;
    let version = updated.version;
    Ok(with_etag(Json(updated), version))
}

/// Deletes a course module to the recycle bin.
async fn remove(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(options): Query<RemoveOptions>,
) -> ApiResult<StatusCode> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let actor = shared
        .acting(&caller, MODULE_MANAGE, activities.scope_of(module).await?)
        .await?;
    activities
        .delete_module_checked(actor, module, options.remove_conditions, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// How a course module is deleted.
#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
struct RemoveOptions {
    /// Removes the access conditions that depend on it instead of refusing.
    #[serde(default)]
    remove_conditions: bool,
}

/// Removes for good a course module waiting in the recycle bin.
async fn empty_from_bin(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<StatusCode> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let actor = shared
        .acting(&caller, MODULE_MANAGE, activities.scope_of(module).await?)
        .await?;
    activities.empty_from_bin(actor, module, &shared.context).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The access conditions of a course module.
async fn module_conditions(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let found = shared
        .activities()?
        .conditions(&caller.actor, Restricted::Module(id(&module)?), &shared.context)
        .await?;
    Ok(Json(found).into_response())
}

/// Replaces or removes the access conditions of a course module.
async fn set_module_conditions(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(body): Body<Option<Conditions>>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let actor = shared
        .acting(&caller, CONDITIONS_MANAGE, activities.scope_of(module).await?)
        .await?;
    let set = activities
        .set_conditions(actor, Restricted::Module(module), body, &shared.context)
        .await?;
    Ok(Json(set).into_response())
}

/// What the caller must meet to open a course module.
async fn requirements(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let found = shared
        .activities()?
        .requirements(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(found).into_response())
}

/// The access conditions of a section.
async fn section_conditions(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(section): Path<String>,
) -> ApiResult<Response> {
    let found = shared
        .activities()?
        .conditions(&caller.actor, Restricted::Section(id(&section)?), &shared.context)
        .await?;
    Ok(Json(found).into_response())
}

/// Replaces or removes the access conditions of a section.
async fn set_section_conditions(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(section): Path<String>,
    Body(body): Body<Option<Conditions>>,
) -> ApiResult<Response> {
    let section: SectionId = id(&section)?;
    let activities = shared.activities()?;
    let actor = shared
        .acting(
            &caller,
            CONDITIONS_MANAGE,
            activities.section_scope(section).await?,
        )
        .await?;
    let set = activities
        .set_conditions(actor, Restricted::Section(section), body, &shared.context)
        .await?;
    Ok(Json(set).into_response())
}

/// Moves a course module.
async fn move_to(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(to): Body<Destination>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let actor = shared
        .acting(&caller, MODULE_MANAGE, activities.scope_of(module).await?)
        .await?;
    let moved = activities
        .move_module(actor, module, to.section, to.place)
        .await?;
    let version = moved.version;
    Ok(with_etag(Json(moved), version))
}

/// Copies a course module.
async fn copy(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(to): Body<Destination>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let scope = activities.section_scope(to.section).await?;
    let actor = shared.acting(&caller, MODULE_MANAGE, scope).await?;
    let copied = activities
        .copy_module(actor, module, to.section, to.place, &shared.context)
        .await?;
    Ok((StatusCode::CREATED, Json(copied)).into_response())
}

/// Brings a course module back from the recycle bin.
async fn restore(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let actor = shared
        .acting(&caller, MODULE_MANAGE, activities.scope_of(module).await?)
        .await?;
    Ok(Json(activities.restore_module(actor, module).await?).into_response())
}

/// Takes away what people did in a course module.
async fn reset(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let actor = shared
        .acting(&caller, MODULE_MANAGE, activities.scope_of(module).await?)
        .await?;
    Ok(Json(activities.reset_module(actor, module, &shared.context).await?).into_response())
}

/// What the caller has to do in each course module of a course.
async fn overview(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<Response> {
    let found = shared
        .activities()?
        .overview(&caller.actor, id(&course)?, &shared.context)
        .await?;
    Ok(Json(found).into_response())
}

/// The file of a material.
async fn file(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    if !activities
        .available_module(&caller.actor, module, &shared.context)
        .await?
        .available
    {
        return Err(Error::permission_denied("activities.module_unavailable").into());
    }
    let found = activities
        .module_file(&caller.actor, module)
        .await?
        .ok_or_else(|| Error::not_found("activities.file_not_found"))?;
    Ok(Json(MaterialFile { file: found }).into_response())
}

/// Makes an uploaded file the file of a material.
async fn set_file(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(body): Body<FileBody>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let actor = shared
        .acting(&caller, MODULE_MANAGE, activities.scope_of(module).await?)
        .await?;
    let file = activities.set_module_file(actor, module, body.file).await?;
    Ok(Json(MaterialFile { file }).into_response())
}

/// The recycle bin of a course.
async fn bin(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<Response> {
    let course: CourseId = id(&course)?;
    let items = shared.activities()?.bin(&caller.actor, course).await?;
    Ok(Json(items).into_response())
}

/// The identifiers systems give a course module.
async fn references(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let found = shared
        .activities()?
        .module_external_references(&caller.actor, id(&module)?)
        .await?;
    Ok(Json(found).into_response())
}

/// Gives a course module the identifier a system uses for it.
async fn set_reference(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((module, system)): Path<(String, String)>,
    Body(body): Body<ExternalId>,
) -> ApiResult<Response> {
    let reference = ExternalReference::new(&system, &body.external_id)?;
    let found = shared
        .activities()?
        .set_module_reference(&caller.actor, id(&module)?, &reference)
        .await?;
    Ok(Json(found).into_response())
}

/// Removes the identifier a system gave a course module.
async fn remove_reference(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((module, system)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    shared
        .activities()?
        .remove_module_reference(&caller.actor, id(&module)?, &system)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The course module a system knows by an identifier in a campus.
async fn by_reference(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((campus, system, external_id)): Path<(String, String, String)>,
) -> ApiResult<Response> {
    let campus: ScopeId = id(&campus)?;
    let reference = ExternalReference::new(&system, &external_id)?;
    let activities = shared.activities()?;
    let found = activities
        .module_by_reference(campus, &reference)
        .await?
        .ok_or_else(|| Error::not_found("references.not_found"))?;
    activities
        .module_external_references(&caller.actor, found)
        .await?;
    Ok(Json(activities.module(&caller.actor, found).await?).into_response())
}

/// Updates the course module a system knows by an identifier, or adds it to the section.
async fn upsert(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((section, system, external_id)): Path<(String, String, String)>,
    Body(body): Body<NewModule>,
) -> ApiResult<Response> {
    let section: SectionId = id(&section)?;
    let reference = ExternalReference::new(&system, &external_id)?;
    let activities = shared.activities()?;
    let scope = activities.section_scope(section).await?;
    let actor = shared.acting(&caller, MODULE_MANAGE, scope).await?;
    let (module, created) = activities
        .upsert_module_by_reference(
            actor,
            section,
            &body.type_code,
            &reference,
            body.fields,
            &shared.context,
        )
        .await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(module)).into_response())
}

/// Notes that the caller opened a course.
async fn visit(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
) -> ApiResult<StatusCode> {
    let course: CourseId = id(&course)?;
    shared.activities()?.visit_course(&caller.actor, course).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// When each of some people was last in a course.
async fn last_visits(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
    Query(pairs): Query<Vec<(String, String)>>,
) -> ApiResult<Response> {
    let course: CourseId = id(&course)?;
    let people = pairs
        .iter()
        .filter(|(name, _)| name == "account")
        .take(MOST_PEOPLE)
        .map(|(_, account)| id::<PrincipalId>(account))
        .collect::<Result<Vec<_>, _>>()?;
    let activities = shared.activities()?;
    let scope = activities.course_scope(course).await?;
    let actor = shared.acting(&caller, VISITS_VIEW, scope).await?;
    Ok(Json(activities.last_visits(actor, course, &people).await?).into_response())
}

/// How many people are told.
#[derive(Debug, Deserialize)]
struct Told {
    /// How many.
    limit: Option<u32>,
}

/// Who is in a course now.
async fn online(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
    Query(told): Query<Told>,
) -> ApiResult<Response> {
    let course: CourseId = id(&course)?;
    let page = PageRequest::new(told.limit, None)?;
    let found = shared
        .activities()?
        .online(caller.signed_in()?, course, &page, &shared.context)
        .await?;
    Ok(Json(found).into_response())
}

/// An exception to grant.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ExceptionBody {
    /// What it changes.
    #[serde(flatten)]
    values: Values,
    /// Why it is granted.
    #[serde(default)]
    reason: Option<String>,
}

/// The exceptions of a course module.
async fn exceptions(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let scope = activities.scope_of(module).await?;
    let actor = shared.acting(&caller, EXCEPTION_MANAGE, scope).await?;
    Ok(Json(activities.exceptions(actor, module).await?).into_response())
}

/// Grants an exception to a person.
async fn set_person_exception(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((module, account)): Path<(String, String)>,
    Body(body): Body<ExceptionBody>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let scope = activities.scope_of(module).await?;
    let actor = shared.acting(&caller, EXCEPTION_MANAGE, scope).await?;
    let target = Target::Person(id(&account)?);
    let granted = activities
        .set_exception(actor, module, target, body.values, body.reason.as_deref())
        .await?;
    Ok(Json(granted).into_response())
}

/// Grants an exception to a group.
async fn set_group_exception(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((module, group)): Path<(String, String)>,
    Body(body): Body<ExceptionBody>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let scope = activities.scope_of(module).await?;
    let actor = shared.acting(&caller, EXCEPTION_MANAGE, scope).await?;
    let target = Target::Group(id(&group)?);
    let granted = activities
        .set_exception(actor, module, target, body.values, body.reason.as_deref())
        .await?;
    Ok(Json(granted).into_response())
}

/// Removes an exception.
async fn remove_exception(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(exception): Path<String>,
) -> ApiResult<StatusCode> {
    let exception: ExceptionId = id(&exception)?;
    let activities = shared.activities()?;
    let scope = activities.exception_scope(exception).await?;
    let actor = shared.acting(&caller, EXCEPTION_MANAGE, scope).await?;
    activities.remove_exception(actor, exception).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What applies to a person on a course module; a person asks for their own, a manager for anyone's.
async fn effective_values(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((module, account)): Path<(String, String)>,
) -> ApiResult<Response> {
    let module: ModuleId = id(&module)?;
    let activities = shared.activities()?;
    let values = activities
        .effective_values_for(&caller.actor, module, id(&account)?)
        .await?;
    Ok(Json(values).into_response())
}
