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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The HTTP routes of the question bank: the bank of a course or a category with its folders, and its questions.

mod banks;
mod questions;

use std::sync::Arc;

use axum::Router;
use kampus_common::{Error, Result};
use kampus_module::{Operation, ServiceContext};
use uuid::Uuid;

use crate::Questions;

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[banks::OPERATIONS, questions::OPERATIONS];

/// What the routes share.
struct Shared {
    /// The service of this module.
    questions: Option<Questions>,
}

impl Shared {
    /// The service of this module.
    fn questions(&self) -> Result<&Questions> {
        self.questions
            .as_ref()
            .ok_or_else(|| Error::internal("questions.service_missing"))
    }
}

/// The folder a path names.
fn folder_id(text: &str) -> Result<Uuid> {
    text.parse()
        .map_err(|_| Error::not_found("questions.folder_not_found"))
}

/// The routes of the question bank, under its name.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Arc::new(Shared {
        questions: context.service::<Questions>().ok(),
    });
    Router::new()
        .merge(banks::routes())
        .merge(questions::routes())
        .with_state(shared)
}
