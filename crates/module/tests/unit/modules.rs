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
// @package   kampus-module
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The modules of a running campus: those of the build stay, and those installed come and go for every copy.

use kampus_module::{Module, Modules};

/// A module of the build.
const BELLS: Module = Module {
    name: "bells",
    ..Module::EMPTY
};

/// A module installed on the campus.
const CLOCK: Module = Module {
    name: "local_clock",
    ..Module::EMPTY
};

/// The names there are now, in order.
fn names(modules: &Modules) -> Vec<&'static str> {
    modules.iter().map(|m| m.name).collect()
}

#[test]
fn what_is_installed_comes_after_the_build_and_goes_for_every_copy() {
    let modules = Modules::from(&[&BELLS]);
    let copy = modules.clone();
    assert_eq!(names(&copy), ["bells"]);
    modules.install(vec![&CLOCK]);
    assert_eq!(names(&copy), ["bells", "local_clock"]);
    assert_eq!(copy.find("local_clock").map(|m| m.name), Some("local_clock"));
    modules.install(Vec::new());
    assert_eq!(names(&copy), ["bells"]);
    assert_eq!(copy.built().len(), 1);
}
