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

//! What the suite says of all the plugins, without naming any.

use std::collections::BTreeMap;

use super::Tried;

/// The plugins of a type, counted.
#[derive(Debug, Default)]
struct Count {
    /// All of them.
    plugins: usize,
    /// Those that were converted.
    converted: usize,
    /// Those that build.
    builds: usize,
    /// Those in which the linter finds nothing.
    clean: usize,
    /// Those that keep the rules of their type.
    keeps: usize,
    /// Those a campus installs and takes out.
    installs: usize,
    /// Their functions written whole, begun and waiting.
    functions: [usize; 3],
}

impl Count {
    /// Counts a plugin.
    fn add(&mut self, tried: &Tried) {
        self.plugins += 1;
        self.converted += usize::from(tried.refused.is_empty());
        self.builds += usize::from(tried.builds);
        self.clean += usize::from(tried.builds && tried.findings == 0);
        self.keeps += usize::from(tried.keeps);
        self.installs += usize::from(tried.installs);
        for (count, more) in self
            .functions
            .iter_mut()
            .zip([tried.written, tried.begun, tried.waiting])
        {
            *count += more;
        }
    }

    /// Its row of the table.
    fn row(&self, kind: &str) -> String {
        let [written, begun, waiting] = self.functions;
        format!(
            "| {kind} | {} | {} | {} | {} | {} | {} | {written} | {begun} | {waiting} |\n",
            self.plugins, self.converted, self.builds, self.clean, self.keeps, self.installs
        )
    }
}

/// The table of what is known, by type of plugin.
#[must_use]
pub fn summary(tried: &[Tried]) -> String {
    let mut kinds: BTreeMap<&str, Count> = BTreeMap::new();
    let mut all = Count::default();
    for one in tried {
        let kind = if one.kind.is_empty() {
            "not known"
        } else {
            &one.kind
        };
        kinds.entry(kind).or_default().add(one);
        all.add(one);
    }
    let mut text = "| Type | Plugins | Converted | Build | Without findings | Keep the rules | Install | Functions whole | \
                    Begun | To write |\n| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n"
        .to_owned();
    for (kind, count) in &kinds {
        text.push_str(&count.row(kind));
    }
    text + &all.row("**All**")
}
