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
// @package   kampus-events
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The HTTP routes of events: the audit log of a scope, and the deliveries of the installation with those that failed run
//! again.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use kampus_common::{Error, Page, PageRequest, Result, Timestamp};
use kampus_module::http::{ApiResult, Authorized, id};
use kampus_module::{Operation, ServiceContext};
use serde::{Deserialize, Serialize};

use crate::permissions::{AUDIT_VIEW, DELIVERY_MANAGE};
use crate::{AuditEntry, AuditFilter, AuditedType, Delivery, DeliveryState, Events};

/// The operations of the routes.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/scopes/{scope}/audit",
        "What happened in a scope and below it, newest first, a page at a time (query `person` who did it or whom it is about, `actor`, `object`, `code`, `from`, `until`, `limit`, `after`)",
    )
    .returns::<Page<AuditEntry>>(),
    Operation::get("/scopes/{scope}/audited-types", "The types of events the audit log keeps")
        .returns::<Vec<AuditedType>>(),
    Operation::get(
        "/deliveries",
        "The deliveries of the installation in a state (query `state`, `dead` when not given), the newest event first, a page at a time (query `limit`, `after`)",
    )
    .returns::<Page<Delivery>>(),
    Operation::post("/deliveries/retry", "Run every dead delivery again").answers::<Retried>(202),
    Operation::post(
        "/deliveries/{listener}/{event}/retry",
        "Run the dead delivery of an event to a listener again",
    )
    .answers::<Retried>(202),
]];

/// The routes of events.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        events: context.service::<Events>().ok(),
    };
    Router::new()
        .route("/scopes/{scope}/audit", get(audit))
        .route("/scopes/{scope}/audited-types", get(audited_types))
        .route("/deliveries", get(deliveries))
        .route("/deliveries/retry", post(retry_all))
        .route("/deliveries/{listener}/{event}/retry", post(retry_one))
        .with_state(shared)
}

/// What the handlers share.
#[derive(Debug, Clone)]
struct Shared {
    /// The service.
    events: Option<Events>,
}

impl Shared {
    /// The service.
    fn events(&self) -> Result<&Events> {
        self.events
            .as_ref()
            .ok_or_else(|| Error::internal("events.service_missing"))
    }
}

/// What the audit log is asked for.
#[derive(Debug, Deserialize)]
struct AuditQuery {
    /// Who did it or whom it is about.
    person: Option<uuid::Uuid>,
    /// Who did it.
    actor: Option<uuid::Uuid>,
    /// What it was about.
    object: Option<uuid::Uuid>,
    /// The type of the event.
    code: Option<String>,
    /// Since when, included.
    from: Option<Timestamp>,
    /// Until when, left out.
    until: Option<Timestamp>,
    /// How many.
    limit: Option<u32>,
    /// Where the page starts.
    after: Option<String>,
}

/// Which deliveries are listed.
#[derive(Debug, Deserialize)]
struct DeliveryQuery {
    /// Their state; those that failed when not given.
    state: Option<DeliveryState>,
    /// How many.
    limit: Option<u32>,
    /// Where the page starts.
    after: Option<String>,
}

/// What is run again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
struct Retried {
    /// How many deliveries.
    deliveries: u64,
}

/// The audit log of a scope.
async fn audit(
    State(shared): State<Shared>,
    Extension(reader): Extension<Authorized>,
    Path(scope): Path<String>,
    Query(query): Query<AuditQuery>,
) -> ApiResult<Response> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let filter = AuditFilter {
        person: query.person,
        actor: query.actor,
        object: query.object,
        code: query.code.filter(|c| !c.is_empty()),
        from: query.from,
        until: query.until,
    };
    let found = shared
        .events()?
        .audit_for(&*reader.0, id(&scope)?, &filter, &page)
        .await?;
    Ok(Json(found).into_response())
}

/// The types of events the audit log keeps, for whoever reads it in a scope.
async fn audited_types(
    State(shared): State<Shared>,
    Extension(reader): Extension<Authorized>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    reader.0.require(AUDIT_VIEW, id(&scope)?).await?;
    Ok(Json(shared.events()?.audited_types().await?).into_response())
}

/// The deliveries of the installation in a state.
async fn deliveries(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
    Query(query): Query<DeliveryQuery>,
) -> ApiResult<Response> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    operator.0.require_everywhere(DELIVERY_MANAGE).await?;
    let state = query.state.unwrap_or(DeliveryState::Dead);
    Ok(Json(shared.events()?.deliveries(state, &page).await?).into_response())
}

/// Runs every dead delivery again.
async fn retry_all(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
) -> ApiResult<Response> {
    let deliveries = shared.events()?.retry_for(&*operator.0, None).await?;
    Ok((StatusCode::ACCEPTED, Json(Retried { deliveries })).into_response())
}

/// Runs a dead delivery again.
async fn retry_one(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
    Path((listener, event)): Path<(String, String)>,
) -> ApiResult<Response> {
    let one = Some((id(&listener)?, id(&event)?));
    let deliveries = shared.events()?.retry_for(&*operator.0, one).await?;
    Ok((StatusCode::ACCEPTED, Json(Retried { deliveries })).into_response())
}
