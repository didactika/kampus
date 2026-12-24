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

//! The service of the plugin, one file per area.

mod jobs;
mod library;
mod listeners;
mod manager;
mod observer;
mod operations;
mod period;

use kampus_common::Result;
use kampus_module::ServiceContext;

use crate::Loans;

/// Adds the service of the plugin to those of the process.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let service = Loans::new(
        context.service()?,
        context.service()?,
        context.service()?,
        context.service()?,
        context.service()?,
        context.service()?,
    );
    Ok(context.with(service))
}
