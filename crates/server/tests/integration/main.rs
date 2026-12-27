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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Integration tests: against PostgreSQL and the services of Docker Compose. One file per topic of `kampus-server`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a failing test stops on the first error"
)]

mod access;
mod accounts;
mod activities;
mod api;
mod calendar;
mod campus_reports;
mod catalogue;
mod completion;
mod conditions;
mod course_reports;
mod courses;
mod customise;
mod doors;
mod enrol;
mod entrance;
mod erasure;
mod files;
mod furnished;
#[path = "../../../plugin-host/tests/integration/guest.rs"]
mod guest;
mod http;
mod install;
mod jobs;
mod mail;
mod messaging;
mod my_courses;
mod operations;
mod people;
mod plugin_samples;
mod plugin_views;
mod plugins;
mod privacy;
mod progress;
mod records;
mod reports;
mod services;
mod settings;
mod site;
mod templates;
mod tokens;
mod viewing;
mod widgets;
mod writing;
