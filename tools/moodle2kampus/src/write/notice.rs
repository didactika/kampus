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

//! The notice at the start of each file: what it is of, where it comes from, who holds its rights and its licence.

use super::Options;
use crate::model::Model;

/// The lines of the notice.
fn lines(model: &Model, options: &Options) -> Vec<String> {
    let identity = &model.identity;
    let mut lines = vec![
        format!("This file is part of {}, a plugin of Kampus.", identity.component),
        String::new(),
        format!(
            "Converted from {} {} with moodle2kampus{}, which changed it.",
            identity.source,
            identity.source_version,
            if options.date.is_empty() {
                String::new()
            } else {
                format!(" on {}", options.date)
            }
        ),
        String::new(),
    ];
    for holder in &identity.copyrights {
        lines.push(format!(
            "Copyright {}",
            holder.trim_start_matches("Copyright").trim()
        ));
    }
    if !identity.copyrights.is_empty() {
        lines.push(String::new());
    }
    let kind = identity.license.split('-').next().unwrap_or("");
    let whole = match kind {
        "GPL" => Some("GNU General Public License"),
        "AGPL" => Some("GNU Affero General Public License"),
        "LGPL" => Some("GNU Lesser General Public License"),
        _ => None,
    };
    if let Some(whole) = whole {
        let version = if identity.license.contains("-3") { "3" } else { "2" };
        let later = if identity.license.ends_with("or-later") {
            ", or (at your option) any later version"
        } else {
            ""
        };
        lines.extend([
            "This program is free software: you can redistribute it and/or modify it under the terms of the".to_owned(),
            format!("{whole} as published by the Free Software Foundation, version {version} of"),
            format!("the License{later}. It comes WITHOUT ANY WARRANTY; without even the implied"),
            "warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:".to_owned(),
            "<https://www.gnu.org/licenses/>.".to_owned(),
            String::new(),
        ]);
    }
    lines.push(format!("SPDX-License-Identifier: {}", identity.license));
    lines
}

/// The notice with a mark before each line, for Rust (`//`) and for TOML (`#`).
pub(super) fn marked(model: &Model, options: &Options, mark: &str) -> String {
    let mut text = String::new();
    for line in lines(model, options) {
        text.push_str(format!("{mark} {line}").trim_end());
        text.push('\n');
    }
    text.push('\n');
    text
}

/// The notice as a comment of TypeScript.
pub(super) fn block(model: &Model, options: &Options) -> String {
    let mut text = "/*\n".to_owned();
    for line in lines(model, options) {
        text.push_str(format!(" * {line}").trim_end());
        text.push('\n');
    }
    text.push_str(" */\n\n");
    text
}
