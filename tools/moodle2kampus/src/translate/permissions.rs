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

//! From capabilities to permissions, with the roles that hold them in a new campus.

use super::declared::{entries, flags};
use super::{Context, texts::Texts};
use crate::model::{Note, Permission, name};
use crate::php::Value;

/// The file of the capabilities.
const FILE: &str = "db/access.php";

/// The template of roles for each archetype.
const ROLES: &[(&str, &[&str])] = &[
    ("manager", &["manager"]),
    ("coursecreator", &["course_creator"]),
    ("editingteacher", &["teacher"]),
    ("teacher", &["non_editing_teacher"]),
    ("student", &["learner"]),
    ("guest", &["guest"]),
    ("user", &["authenticated_user"]),
];

/// Who may do everything, whatever the archetypes say.
const ADMINISTRATORS: [&str; 2] = ["platform_administrator", "campus_administrator"];

/// Reads the capabilities.
pub(super) fn read(context: &mut Context<'_>, texts: &mut Texts) -> Vec<Permission> {
    let Some(file) = context.parsed.php.get(FILE) else {
        return Vec::new();
    };
    let mut found: Vec<Permission> = Vec::new();
    for entry in entries(file, "capabilities") {
        let short = entry
            .key
            .rsplit([':', '/'])
            .next()
            .unwrap_or(&entry.key)
            .to_owned();
        let old = format!("{}:{short}", context.analysis.plugin.name);
        if matches!(short.as_str(), "addinstance" | "myaddinstance") {
            texts.forget(&old);
            context.notes.push(
                Note::left(
                    FILE,
                    entry.line,
                    "These are not needed: whoever arranges a page or a course adds what it holds, with the \
                 permissions of the core.",
                )
                .of(entry.key.clone()),
            );
            continue;
        }
        let mut code = name::snake(&short);
        while found.iter().any(|p| p.name == code) {
            code.push_str("_2");
        }
        let summary = texts
            .english(&old)
            .unwrap_or_else(|| name::sentence(&code.replace('_', " ")));
        texts.name(&old, &format!("{code}.permission"), &summary);
        let risks = entry.value.get("riskbitmask").map_or_default(risks);
        let roles = roles(&entry.value);
        if let Some(from) = entry.text("clonepermissionsfrom") {
            context.notes.push(
                Note::check(
                    FILE,
                    entry.line,
                    "These took their values from another; they have those of their archetypes.",
                )
                .of(format!("{} from {from}", entry.key)),
            );
        }
        found.push(Permission {
            source: entry.key.clone(),
            name: code,
            summary,
            writes: entry.text("captype") != Some("read"),
            risks,
            lowest: lowest(entry.value.get("contextlevel")),
            roles,
        });
    }
    if !found.is_empty() {
        context.notes.push(Note::check(
            FILE,
            0,
            "Whoever administers the platform or a campus holds every permission by its role, and not because nothing is asked \
             of them.",
        ));
    }
    found
}

/// The permission that sets the settings of the plugin, which had none of its own.
pub(super) fn configuring() -> Permission {
    Permission {
        source: String::new(),
        name: "configure".to_owned(),
        summary: "Change the settings".to_owned(),
        writes: true,
        risks: vec!["Configuration"],
        lowest: "campus",
        roles: ADMINISTRATORS.iter().map(|role| (*role, "Allow")).collect(),
    }
}

/// What a capability may expose.
fn risks(value: &Value) -> Vec<&'static str> {
    const NAMES: &[(&str, i64, &str)] = &[
        ("RISK_MANAGETRUST", 1, "TrustEscalation"),
        ("RISK_CONFIG", 2, "Configuration"),
        ("RISK_XSS", 4, "ScriptInjection"),
        ("RISK_PERSONAL", 8, "PersonalData"),
        ("RISK_SPAM", 16, "Spam"),
        ("RISK_DATALOSS", 32, "DataLoss"),
    ];
    let named = flags(value);
    let bits = value.int().unwrap_or(0);
    NAMES
        .iter()
        .filter(|(name, bit, _)| named.iter().any(|n| n == name) || bits & bit != 0)
        .map(|(_, _, risk)| *risk)
        .collect()
}

/// The lowest kind of scope for a level of context.
fn lowest(level: Option<&Value>) -> &'static str {
    let named = level.map_or_default(Value::show);
    match named.as_str() {
        "CONTEXT_USER" | "30" => "user",
        "CONTEXT_COURSECAT" | "40" => "category",
        "CONTEXT_COURSE" | "50" => "course",
        "CONTEXT_MODULE" | "70" => "activity",
        "CONTEXT_BLOCK" | "80" => "widget",
        _ => "campus",
    }
}

/// The value each template of roles has.
fn roles(entry: &Value) -> Vec<(&'static str, &'static str)> {
    let mut found: Vec<(&str, &str)> = ADMINISTRATORS.iter().map(|role| (*role, "Allow")).collect();
    let given = entry.get("archetypes").or_else(|| entry.get("legacy"));
    for (archetype, value) in given.map_or_default(|v| v.items().to_vec()) {
        let value = match value.show().as_str() {
            "CAP_ALLOW" | "1" => "Allow",
            "CAP_PREVENT" | "-1" => "Deny",
            "CAP_PROHIBIT" | "-1000" => "Forbid",
            _ => continue,
        };
        for (_, templates) in ROLES.iter().filter(|(a, _)| *a == archetype) {
            for template in *templates {
                found.push((template, value));
            }
        }
    }
    let order = |role: &str| {
        [
            "platform_administrator",
            "campus_administrator",
            "manager",
            "course_creator",
            "teacher",
            "non_editing_teacher",
            "learner",
            "authenticated_user",
            "guest",
        ]
        .iter()
        .position(|r| *r == role)
    };
    found.sort_by_key(|(role, _)| order(role));
    found
}
