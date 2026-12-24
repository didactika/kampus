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

//! The modules of a running campus: those it was built with, which never change while it runs, and those installed on
//! it, which come and go. Whoever reads what modules declare keeps one of these and reads it each time.

use std::sync::{Arc, PoisonError, RwLock};

use crate::Module;

/// The modules of a running campus. Every copy sees the same ones.
#[derive(Debug, Clone, Default)]
pub struct Modules {
    /// Those of the build.
    built: &'static [&'static Module],
    /// Those installed on the campus.
    installed: Arc<RwLock<Vec<&'static Module>>>,
}

impl Modules {
    /// The modules of a build, with nothing installed yet.
    #[must_use]
    pub fn new(built: &'static [&'static Module]) -> Self {
        Self {
            built,
            installed: Arc::default(),
        }
    }

    /// The modules of the build.
    #[must_use]
    pub const fn built(&self) -> &'static [&'static Module] {
        self.built
    }

    /// The modules installed now.
    #[must_use]
    pub fn installed(&self) -> Vec<&'static Module> {
        self.installed
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Every module there is now: those of the build in their order, and then the installed ones.
    pub fn iter(&self) -> impl Iterator<Item = &'static Module> + use<> {
        self.built.iter().copied().chain(self.installed())
    }

    /// The module with a name.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&'static Module> {
        self.iter().find(|module| module.name == name)
    }

    /// Changes which modules are installed, for every copy.
    pub fn install(&self, installed: Vec<&'static Module>) {
        *self.installed.write().unwrap_or_else(PoisonError::into_inner) = installed;
    }
}

impl From<&'static [&'static Module]> for Modules {
    fn from(built: &'static [&'static Module]) -> Self {
        Self::new(built)
    }
}

impl<const N: usize> From<&'static [&'static Module; N]> for Modules {
    fn from(built: &'static [&'static Module; N]) -> Self {
        Self::new(built)
    }
}
