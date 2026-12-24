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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! The activity type: what a course holds, something people do or something they read. A plugin declares one type of
//! activity, whose course modules a teacher adds to the sections of a course, and shows them in its web part, inside
//! the frame the client gives every activity. The core creates, moves, copies, hides, restores and deletes them, with
//! their settings, access conditions, progress and grades. This crate is what every activity plugin builds on. The
//! plugins live in `plugins/<name>`, with their web part in `web/`.

pub mod conformance;
pub mod declaration;

pub use declaration::{ActivityKind, ActivitySetting, ActivityTypeDeclaration, ValueKind};

/// The name of the type, the prefix of every plugin of it: `activity_<name>`, package `kampus-activity-<name>`.
pub const TYPE: &str = "activity";
