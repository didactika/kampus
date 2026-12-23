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

//! The texts modules bring in each language, read once for those the server says itself, such as the mail of a
//! notification. A language without a text reads its base language, and then English.

use std::collections::BTreeMap;

use crate::Module;

/// The language read when the one asked for has no text.
pub const FALLBACK: &str = "en";

/// The texts of some modules, by language and key.
#[derive(Debug, Clone, Default)]
pub struct Strings(BTreeMap<String, BTreeMap<String, String>>);

impl Strings {
    /// The texts of the files of some modules; a file that is not an object of texts is left out with a warning.
    #[must_use]
    pub fn of(modules: &[&Module]) -> Self {
        let mut all = Self::default();
        for module in modules {
            all.read(module.strings);
        }
        all
    }

    /// The texts of some files, each with its language.
    #[must_use]
    pub fn from_files(files: &[(&str, &str)]) -> Self {
        let mut all = Self::default();
        all.read(files);
        all
    }

    /// Adds the texts of some files.
    fn read(&mut self, files: &[(&str, &str)]) {
        for (language, file) in files {
            match serde_json::from_str::<BTreeMap<String, String>>(file) {
                Ok(texts) => self.0.entry((*language).to_owned()).or_default().extend(texts),
                Err(error) => tracing::warn!(language, %error, "a file of texts was not read"),
            }
        }
    }

    /// The text of a key in a language, in its base language (`es` for `es-MX`) or in English.
    #[must_use]
    pub fn text(&self, language: &str, key: &str) -> Option<&str> {
        let base = language.split(['-', '_']).next().unwrap_or(FALLBACK);
        [language, base, FALLBACK]
            .iter()
            .find_map(|l| self.0.get(*l).and_then(|texts| texts.get(key)))
            .map(String::as_str)
    }
}
