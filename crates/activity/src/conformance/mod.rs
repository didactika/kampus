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
//! The rules every activity plugin keeps, which its own tests and the server's run: one type of activity, named as its
//! plugin, whose rules of progress are of that type, and nothing that a plugin of another type offers.

use std::collections::BTreeSet;

use kampus_module::Module;

/// What is wrong with an activity plugin; nothing when it keeps every rule.
#[must_use]
pub fn problems(plugin: &Module) -> Vec<String> {
    let mut problems = Vec::new();
    if !plugin.name.starts_with(&format!("{}_", crate::TYPE)) {
        problems.push(format!("{} is not named {}_<name>", plugin.name, crate::TYPE));
    }
    let [activity] = plugin.activity_types else {
        problems.push(format!(
            "{} declares one type of activity, not {}",
            plugin.name,
            plugin.activity_types.len()
        ));
        return problems;
    };
    if activity.code != plugin.name {
        problems.push(format!(
            "the type of {} has the code {}, not the name of its plugin",
            plugin.name, activity.code
        ));
    }
    if activity.summary.is_empty() {
        problems.push(format!("{} has no summary", activity.code));
    }
    if activity.icon.is_empty() {
        problems.push(format!("{} has no icon", activity.code));
    }
    let mut keys = BTreeSet::new();
    for setting in activity.settings {
        if !keys.insert(setting.key) {
            problems.push(format!("{} has two settings {}", activity.code, setting.key));
        }
    }
    for rule in plugin.progress_rules {
        if rule.activity_type != activity.code {
            problems.push(format!(
                "the rule of progress {} is of {}, not of the type of its plugin",
                rule.code, rule.activity_type
            ));
        }
    }
    if !plugin.widgets.is_empty() || !plugin.outlines.is_empty() {
        problems.push(format!(
            "{} offers widgets or outlines, which only plugins of those types do",
            plugin.name
        ));
    }
    problems
}
