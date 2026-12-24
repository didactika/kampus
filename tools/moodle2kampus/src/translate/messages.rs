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

//! From message providers to kinds of notification.

use super::declared::{entries, flags};
use super::{Context, texts::Texts};
use crate::model::{Note, Notification, name};
use crate::php::Value;

/// The file of the message providers.
const FILE: &str = "db/messages.php";

/// Reads the message providers.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts) -> Vec<Notification> {
    let Some(file) = context.parsed.php.get(FILE) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries(file, "messageproviders") {
        let old = format!("messageprovider:{}", entry.key);
        let code = name::snake(&entry.key);
        let summary = texts
            .english(&old)
            .unwrap_or_else(|| name::sentence(&code.replace('_', " ")));
        texts.name(&old, &format!("{code}.notification"), &summary);
        let mut channels = Vec::new();
        let mut required = false;
        let defaults = entry.value.get("defaults").map_or_default(|v| v.items().to_vec());
        for (output, value) in &defaults {
            let channel = match output.as_str() {
                "popup" => "inbox",
                "email" => "email",
                "airnotifier" => "push",
                _ => continue,
            };
            let flags = flags(value);
            let on = flags.is_empty()
                || flags.iter().any(|f| {
                    matches!(f.as_str(), "MESSAGE_DEFAULT_ENABLED" | "MESSAGE_FORCED")
                        || f.starts_with("MESSAGE_DEFAULT_LOGG")
                });
            required |= flags.iter().any(|f| f == "MESSAGE_FORCED");
            if on && !channels.contains(&channel) {
                channels.push(channel);
            }
        }
        if defaults.is_empty() {
            channels = vec!["inbox", "email"];
        }
        if let Some(capability) = entry.value.get("capability").and_then(Value::text) {
            context.notes.push(Note::check(
                FILE,
                entry.line,
                format!(
                    "{} was offered to whoever holds {capability}; a notification goes to whom the plugin sends it.",
                    entry.key
                ),
            ));
        }
        found.push(Notification {
            source: entry.key.clone(),
            name: code,
            summary,
            channels,
            required,
        });
    }
    found
}
