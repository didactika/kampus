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

//! What the plugin does when something happens in the campus. An event may come twice, so a listener does nothing the
//! second time.

use kampus_module::{EventRun, JobFuture, ListenerDeclaration};

use crate::Loans;

/// The listeners of this plugin.
pub const LISTENERS: &[ListenerDeclaration] = &[ListenerDeclaration {
    event: "enrol.enrolment_removed",
    name: "enrolment_deleted",
    run: enrolment_deleted,
}];

/// Whoever leaves a course gives back what they borrowed there.
fn enrolment_deleted(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Loans>()?
            .enrolment_deleted(run.event)
            .await
    })
}
