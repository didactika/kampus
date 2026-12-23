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

//! The reference the handbook is generated from is what the modules of the build declare.

use kampus_server::commands::reference::reference;
use kampus_server::wiring::adapters::registrations;
use kampus_server::wiring::registry::MODULES;

#[test]
fn the_handbook_reference_is_what_the_build_declares() {
    let snapshot =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/03-design/reference.json");
    let built = format!(
        "{}\n",
        serde_json::to_string_pretty(&reference(MODULES, &registrations())).unwrap()
    );
    if std::env::var("KAMPUS_UPDATE_REFERENCE").is_ok_and(|v| v == "1") {
        std::fs::write(&snapshot, &built).unwrap();
    }
    let known = std::fs::read_to_string(&snapshot).unwrap_or_default();
    assert!(
        known == built,
        "docs/03-design/reference.json is not what the build declares: run the server unit tests with KAMPUS_UPDATE_REFERENCE=1"
    );
}
