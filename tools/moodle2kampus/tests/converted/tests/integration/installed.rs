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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Every converted plugin that is kept installs in a campus with all it declares, and leaves nothing when it is taken
//! out.

use kampus_module::Module;

use crate::installs::installs;

/// The register of loans.
static LOANS: Module = kampus_local_loans::MODULE;

/// The checklist.
static CHECKLIST: Module = kampus_activity_checklist::MODULE;

/// The notice.
static NOTICE: Module = kampus_widget_notice::MODULE;

/// The traps.
static TRAPS: Module = kampus_local_traps::MODULE;

/// The cabinet of keys, finished.
static KEYS: Module = kampus_local_keys::MODULE;

#[tokio::test]
async fn each_plugin_installs_and_leaves_nothing_behind() {
    for plugin in [&LOANS, &CHECKLIST, &NOTICE, &TRAPS, &KEYS] {
        installs(plugin).await;
    }
}
