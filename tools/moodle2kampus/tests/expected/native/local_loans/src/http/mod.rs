// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The routes of the plugin, under `/api/v1/local_loans`.

use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use kampus_common::{Error, Result};
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body};
use kampus_module::{Operation, ServiceContext};

use crate::Loans;
use crate::model::messages;

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[ALL];

/// The operations of this plugin.
const ALL: &[Operation] = &[
    Operation::get("/items", "The things a course lends (query `course_id`)")
        .returns::<Vec<messages::GetItemsAnswerEntry>>(),
    Operation::post("/lend", "Lends something to a person")
        .body::<messages::Lend>()
        .returns::<messages::LendAnswer>(),
];

/// The routes of this plugin.
pub fn routes(context: &ServiceContext) -> Router {
    Router::new()
        .route("/items", get(get_items))
        .route("/lend", post(lend))
        .with_state(Shared {
            service: context.service().ok(),
        })
}

/// What the routes share.
#[derive(Debug, Clone)]
struct Shared {
    /// The service.
    service: Option<Loans>,
}

impl Shared {
    /// The service.
    fn service(&self) -> Result<&Loans> {
        self.service
            .as_ref()
            .ok_or_else(|| Error::internal("local_loans.service_missing"))
    }
}

/// The things a course lends.
async fn get_items(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Query(asked): Query<messages::GetItems>,
) -> ApiResult<Response> {
    Ok(Json(shared.service()?.get_items(&caller.actor, &asked).await?).into_response())
}

/// Lends something to a person.
async fn lend(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Body(asked): Body<messages::Lend>,
) -> ApiResult<Response> {
    Ok(Json(shared.service()?.lend(&caller.actor, &asked).await?).into_response())
}
