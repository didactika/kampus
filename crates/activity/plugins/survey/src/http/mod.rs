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

//! The routes of the survey: answering it, what the answers add up to and what each response says, and its questions with
//! the ones kept to be used again.

mod answering;
mod questions;
mod responses;

use std::sync::Arc;

use axum::Router;
use kampus_common::{Error, Result};
use kampus_module::{Operation, ServiceContext};

use crate::Surveys;

/// The operations of this plugin, in the order the contract lists them.
pub const OPERATIONS: &[&[Operation]] = &[
    answering::OPERATIONS,
    responses::OPERATIONS,
    questions::OPERATIONS,
];

/// What the routes share.
struct Shared {
    /// The service of this plugin.
    surveys: Option<Surveys>,
    /// Every service, for the conditions of an activity.
    context: ServiceContext,
}

impl Shared {
    /// The service of this plugin.
    fn surveys(&self) -> Result<&Surveys> {
        self.surveys
            .as_ref()
            .ok_or_else(|| Error::internal("activity_survey.service_missing"))
    }
}

/// The routes of this plugin, under its name.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Arc::new(Shared {
        surveys: context.service::<Surveys>().ok(),
        context: context.clone(),
    });
    Router::new()
        .merge(answering::routes())
        .merge(responses::routes())
        .merge(questions::routes())
        .with_state(shared)
}
