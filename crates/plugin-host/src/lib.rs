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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The runtime of the plugins installed on a running campus: WebAssembly components that implement the world of their
//! type and reach the campus only through the interfaces of `wit/kampus.wit`, with the capabilities they declare and
//! the campus grants.
//!
//! This crate reads the manifest of a plugin, checks its component and runs it, each call with an instance of its own
//! and within limits on computation, memory, time and what it may answer. What the interfaces do is given by a
//! [`Platform`]: the one of the campus is in `kampus-plugins`, and [`harness::Harness`] keeps everything in memory, for
//! the tests of plugins.

pub mod engine;
pub mod harness;
pub mod manifest;
pub mod outbound;
pub mod package;
pub mod platform;
pub mod schema;
pub mod storage;

pub use engine::limits::Limits;
pub use engine::{Call, CallError, Failure, FailureKind, Host, Plugin};
pub use manifest::Manifest;
pub use manifest::capability::Capability;
pub use package::Package;
pub use platform::Platform;

/// The types of the interfaces, as `wit/kampus.wit` writes them.
pub use engine::bindings::kampus::plugin as wit;

/// The version of the contract with plugins that this host offers.
pub const SDK_VERSION: &str = "1.0.0";
