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
// -----------------------------------------------------------------------------//! The rules of the settings of a type: each once and of a kind that goes there, the dates and limits with the names and
//! the kinds everyone reads them by, and the grades with their highest and passing grade.

use std::collections::BTreeSet;

use kampus_module::{ActivitySetting, ActivityTypeDeclaration, ROW_ID, ValueKind, feature};

/// The settings that are the dates of a course module, by the name the calendar and the exceptions read.
const DATES: &[&str] = &["opens_at", "due_at", "cutoff_at", "closes_at"];

/// The settings that are the limits of a course module.
const LIMITS: &[&str] = &["time_limit_seconds", "attempts"];

/// What is wrong with the settings of a type.
pub(super) fn problems(activity: &ActivityTypeDeclaration) -> Vec<String> {
    let mut problems = twice(activity.code, activity.settings);
    for setting in activity.settings {
        if DATES.contains(&setting.key) && setting.kind != ValueKind::Instant {
            problems.push(format!("{} of {} is not an instant", setting.key, activity.code));
        }
        if LIMITS.contains(&setting.key) && !matches!(setting.kind, ValueKind::Integer { min: 0, .. }) {
            problems.push(format!(
                "{} of {} is not a whole number from 0, which is without a limit",
                setting.key, activity.code
            ));
        }
        if let ValueKind::Rows { fields, .. } = setting.kind {
            problems.extend(rows(setting.key, fields));
        }
    }
    for key in activity.more {
        if !activity.settings.iter().any(|s| s.key == *key) {
            problems.push(format!(
                "{key} is among the other options of {} and is none of its settings",
                activity.code
            ));
        }
    }
    let limited = activity
        .settings
        .iter()
        .any(|s| DATES.contains(&s.key) || LIMITS.contains(&s.key));
    if activity.has(feature::EXCEPTIONS) && !limited {
        problems.push(format!(
            "{} has exceptions, and no date or limit for them to move",
            activity.code
        ));
    }
    problems.extend(grades(activity));
    problems
}

/// The settings there are twice.
fn twice(of: &str, settings: &[ActivitySetting]) -> Vec<String> {
    let mut keys = BTreeSet::new();
    settings
        .iter()
        .filter(|s| !keys.insert(s.key))
        .map(|s| format!("{of} has two settings {}", s.key))
        .collect()
}

/// What is wrong with the fields of a list of rows.
fn rows(key: &str, fields: &'static [ActivitySetting]) -> Vec<String> {
    let mut problems = twice(key, fields);
    if fields.is_empty() {
        problems.push(format!("the rows of {key} have no field"));
    }
    for field in fields {
        if field.key == ROW_ID {
            problems.push(format!(
                "a field of the rows of {key} takes the name of their identifier"
            ));
        }
        if matches!(field.kind, ValueKind::Rows { .. } | ValueKind::Content { .. }) {
            problems.push(format!(
                "the field {} of the rows of {key} is a list or a content, which a type keeps in tables of its own",
                field.key
            ));
        }
    }
    problems
}

/// What is wrong with the grades of a type.
fn grades(activity: &ActivityTypeDeclaration) -> Vec<String> {
    let mut problems = Vec::new();
    if activity.has(feature::GRADING) == activity.grades.is_empty() {
        problems.push(format!(
            "{} supports grading and declares no grade, or declares one and does not support it",
            activity.code
        ));
    }
    let number = |key: &str| {
        activity.settings.iter().any(|s| {
            s.key == key
                && matches!(
                    s.kind,
                    ValueKind::Integer { min: 0, .. } | ValueKind::Decimal { min: 0, .. }
                )
        })
    };
    let mut numbers = BTreeSet::new();
    for grade in activity.grades {
        if !numbers.insert(grade.number) {
            problems.push(format!("{} has two grades {}", activity.code, grade.number));
        }
        if grade.number != 0 && grade.name.is_none() {
            problems.push(format!(
                "the grade {} of {} has no name",
                grade.number, activity.code
            ));
        }
        for key in std::iter::once(grade.max).chain(grade.pass) {
            if !number(key) {
                problems.push(format!(
                    "the grade {} of {} reads the setting {key}, which is not a number from 0",
                    grade.number, activity.code
                ));
            }
        }
    }
    problems
}
