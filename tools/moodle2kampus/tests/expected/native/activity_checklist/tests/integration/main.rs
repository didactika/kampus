// This file is part of activity_checklist, a plugin of Kampus.
//
// Converted from mod_checklist 2026010100 with moodle2kampus on 2026-12-24, which changed it.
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

//! The integration tests of this crate, on a whole site with a database.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a failing test stops on the first error"
)]

#[path = "../../../../../../../../crates/activity/tests/support/mod.rs"]
mod support;

use kampus_activity_checklist::{Checklist, MODULE};
use kampus_module::Module;

/// The plugin, as a site takes it.
static PLUGIN: Module = MODULE;

#[tokio::test]
async fn a_site_takes_the_plugin() {
    let site = support::site::site().await.with_plugin(&PLUGIN).await;
    let service: Result<Checklist, _> = site.context.service();
    assert!(service.is_ok());
    site.drop().await;
}
