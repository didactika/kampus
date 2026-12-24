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

//! The names of Kampus for those of a plugin: whole words in snake case, `_id` for what refers to a row, `_at` for an
//! instant.

/// The names with one of their own.
const KNOWN: &[(&str, &str)] = &[
    ("timecreated", "created_at"),
    ("timemodified", "updated_at"),
    ("timeupdated", "updated_at"),
    ("timestart", "starts_at"),
    ("timeend", "ends_at"),
    ("timeopen", "opens_at"),
    ("timeclose", "closes_at"),
    ("timefinish", "finished_at"),
    ("startdate", "starts_at"),
    ("enddate", "ends_at"),
    ("duedate", "due_at"),
    ("cutoffdate", "cutoff_at"),
    ("timelimit", "time_limit_seconds"),
    ("gradepass", "grade_pass"),
    ("allowsubmissionsfromdate", "opens_at"),
    ("lastaccess", "last_access_at"),
    ("lastrun", "last_run_at"),
    ("nextrun", "next_run_at"),
    ("usermodified", "modified_by"),
    ("modifierid", "modified_by"),
    ("createdby", "created_by"),
    ("usercreated", "created_by"),
    ("creatorid", "created_by"),
    ("user", "account_id"),
    ("userid", "account_id"),
    ("course", "course_id"),
    ("courseid", "course_id"),
    ("cmid", "course_module_id"),
    ("coursemodule", "course_module_id"),
    ("coursemoduleid", "course_module_id"),
    ("contextid", "scope_id"),
    ("cohortid", "system_group_id"),
    ("enrolid", "enrolment_method_id"),
    ("sortorder", "position"),
    ("idnumber", "external_code"),
    ("shortname", "short_name"),
    ("fullname", "full_name"),
    ("firstname", "first_name"),
    ("lastname", "last_name"),
    ("displayname", "display_name"),
    ("ipaddress", "ip_address"),
    ("maxattempts", "max_attempts"),
    ("intro", "introduction"),
    ("type", "kind"),
    ("order", "position"),
];

/// The words neither Rust nor the database takes as the name of a column.
const RESERVED: &[&str] = &[
    "all",
    "and",
    "any",
    "as",
    "asc",
    "async",
    "await",
    "both",
    "break",
    "case",
    "cast",
    "check",
    "column",
    "const",
    "constraint",
    "continue",
    "crate",
    "create",
    "default",
    "desc",
    "distinct",
    "do",
    "dyn",
    "else",
    "end",
    "enum",
    "extern",
    "false",
    "fetch",
    "fn",
    "for",
    "foreign",
    "from",
    "grant",
    "group",
    "having",
    "if",
    "impl",
    "in",
    "into",
    "let",
    "limit",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "not",
    "null",
    "offset",
    "on",
    "only",
    "or",
    "primary",
    "pub",
    "ref",
    "references",
    "return",
    "select",
    "self",
    "some",
    "static",
    "struct",
    "super",
    "table",
    "then",
    "to",
    "trait",
    "true",
    "try",
    "union",
    "unique",
    "unsafe",
    "use",
    "using",
    "when",
    "where",
    "while",
    "window",
    "with",
    "yield",
    "abstract",
    "become",
    "box",
    "final",
    "gen",
    "macro",
    "override",
    "priv",
    "type",
    "typeof",
    "unsized",
    "virtual",
];

/// A name in lower case, with `_` in place of what is not a letter or a digit.
#[must_use]
pub fn snake(name: &str) -> String {
    let mut text = String::with_capacity(name.len() + 4);
    let mut before_is_low = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            if c.is_ascii_uppercase() && before_is_low {
                text.push('_');
            }
            before_is_low = c.is_ascii_lowercase() || c.is_ascii_digit();
            text.push(c.to_ascii_lowercase());
        } else {
            before_is_low = false;
            if !text.ends_with('_') && !text.is_empty() {
                text.push('_');
            }
        }
    }
    let text = text.trim_end_matches('_').to_owned();
    if text.is_empty() {
        "unnamed".to_owned()
    } else if text.starts_with(|c: char| c.is_ascii_digit()) {
        format!("n{text}")
    } else {
        text
    }
}

/// A name that neither Rust nor the database keeps for itself.
#[must_use]
pub fn free(name: String) -> String {
    if RESERVED.contains(&name.as_str()) {
        name + "_value"
    } else {
        name
    }
}

/// The name of a type, such as `ItemLent` for `item_lent`.
#[must_use]
pub fn pascal(name: &str) -> String {
    snake(name)
        .split('_')
        .map(|word| {
            let mut letters = word.chars();
            letters
                .next()
                .map_or_default(|first| first.to_ascii_uppercase().to_string() + letters.as_str())
        })
        .collect()
}

/// The name of a constant.
#[must_use]
pub fn constant(name: &str) -> String {
    snake(name).to_ascii_uppercase()
}

/// A name with `-` between its words, for addresses and packages.
#[must_use]
pub fn kebab(name: &str) -> String {
    snake(name).replace('_', "-")
}

/// Whether a name is of an instant, kept as seconds.
#[must_use]
pub fn is_instant(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    column(&name).ends_with("_at")
        || (name.len() > 4 && name.starts_with("time") && !NOT_INSTANTS.contains(&name.as_str()))
        || (name.len() > 4 && name.ends_with("date") && !NOT_INSTANTS.contains(&name.as_str()))
}

/// The names that look like an instant and are not.
const NOT_INSTANTS: &[&str] = &[
    "timelimit",
    "timezone",
    "timeout",
    "timespent",
    "timetaken",
    "timeunit",
    "times",
    "timed",
    "update",
    "candidate",
    "validate",
    "timedelay",
    "timeinterval",
];

/// The name of a value that is not a reference.
#[must_use]
pub fn column(name: &str) -> String {
    let name = snake(name);
    if let Some((_, known)) = KNOWN.iter().find(|(source, _)| *source == name) {
        return (*known).to_owned();
    }
    if !NOT_INSTANTS.contains(&name.as_str()) && name.len() > 4 {
        if let Some(rest) = name.strip_prefix("time") {
            return format!("{}_at", rest.trim_start_matches('_'));
        }
        if let Some(rest) = name.strip_suffix("date") {
            return format!("{}_at", rest.trim_end_matches('_'));
        }
    }
    free(name)
}

/// The name of a value that names a row.
#[must_use]
pub fn reference(name: &str) -> String {
    let name = snake(name);
    if name == "id" {
        return name;
    }
    if let Some((_, known)) = KNOWN.iter().find(|(source, _)| *source == name) {
        return (*known).to_owned();
    }
    let base = name
        .strip_suffix("id")
        .map_or(name.as_str(), |b| b.trim_end_matches('_'));
    match base.strip_suffix("user").map(|b| b.trim_end_matches('_')) {
        Some("") => "account_id".to_owned(),
        Some(before) => format!("{before}_account_id"),
        None => format!("{base}_id"),
    }
}

/// Whether a whole number names a row, from its name alone.
#[must_use]
pub fn is_reference(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.len() > 2
        && name.ends_with("id")
        && ![
            "paid", "valid", "invalid", "uuid", "guid", "void", "avoid", "grid",
        ]
        .contains(&name.as_str())
}

/// The name of a parameter or a field whose type is a whole number, a text or something else.
#[must_use]
pub fn field(name: &str, whole: bool) -> String {
    if whole && (name == "id" || is_reference(name)) {
        reference(name)
    } else {
        column(name)
    }
}

/// A text with its first letter in capitals.
#[must_use]
pub fn sentence(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or_default(|first| first.to_uppercase().collect::<String>() + letters.as_str())
}
