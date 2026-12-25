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

//! The settings and the grades a type declares.

use kampus_activity::conformance::problems;
use kampus_activity::{
    ActivitySetting, ActivityTypeDeclaration, GradeItemDeclaration, ROW_ID, ValueKind, feature,
};

use super::{plugin, poll};

/// A setting.
const fn setting(key: &'static str, kind: ValueKind) -> ActivitySetting {
    ActivitySetting { key, kind }
}

/// A whole number from 0.
const NUMBER: ValueKind = ValueKind::Integer {
    min: 0,
    max: 100,
    default: 0,
};

/// Text.
const TEXT: ValueKind = ValueKind::Text { max: 20, default: "" };

/// A grade whose highest one is in a setting.
const fn grade(number: i32, name: Option<&'static str>, max: &'static str) -> GradeItemDeclaration {
    GradeItemDeclaration {
        number,
        name,
        max,
        pass: None,
    }
}

/// A field of a row.
const LABEL: ActivitySetting = setting("label", TEXT);

/// The highest grade.
const HIGHEST: ActivitySetting = setting("max_grade", NUMBER);

/// A list of rows.
const fn rows(fields: &'static [ActivitySetting]) -> ActivitySetting {
    setting("rows", ValueKind::Rows { max: 10, fields })
}

/// What is wrong with a type of some settings.
fn wrong_with(settings: &'static [ActivitySetting]) -> Vec<String> {
    let types: &'static [ActivityTypeDeclaration] = Box::leak(Box::new([poll("activity_poll", settings)]));
    problems(&plugin(types))
}

/// What is wrong with a type of some settings, features and grades.
fn wrong_with_grades(
    settings: &'static [ActivitySetting],
    features: &'static [&'static str],
    grades: &'static [GradeItemDeclaration],
) -> Vec<String> {
    let types: &'static [ActivityTypeDeclaration] = Box::leak(Box::new([ActivityTypeDeclaration {
        features,
        grades,
        ..poll("activity_poll", settings)
    }]));
    problems(&plugin(types))
}

/// Settings, or grades, that live as long as a declaration.
fn all<T, const N: usize>(of: [T; N]) -> &'static [T] {
    Box::leak(Box::new(of))
}

#[test]
fn dates_limits_rows_and_grades_that_say_the_same_keep_the_rules() {
    let settings = all([
        setting("opens_at", ValueKind::Instant),
        setting("attempts", NUMBER),
        HIGHEST,
        rows(all([LABEL])),
    ]);
    let grades = all([
        grade(0, None, "max_grade"),
        grade(1, Some("grades.peers"), "max_grade"),
    ]);
    assert_eq!(
        wrong_with_grades(settings, &[feature::EXCEPTIONS, feature::GRADING], grades),
        Vec::<String>::new()
    );
}

#[test]
fn a_date_that_is_not_an_instant_or_a_limit_that_is_not_a_number_breaks_the_rules() {
    for key in ["due_at", "attempts"] {
        assert_eq!(wrong_with(all([setting(key, TEXT)])).len(), 1, "{key}");
    }
}

#[test]
fn the_options_few_people_change_are_among_its_settings() {
    let with = |more: &'static [&'static str]| {
        let types: &'static [ActivityTypeDeclaration] = Box::leak(Box::new([ActivityTypeDeclaration {
            more,
            ..poll("activity_poll", &[LABEL])
        }]));
        problems(&plugin(types)).len()
    };
    assert_eq!(with(&["label"]), 0);
    assert_eq!(with(&["colour"]), 1);
}

#[test]
fn exceptions_need_a_date_or_a_limit_to_move() {
    assert_eq!(wrong_with_grades(&[], &[feature::EXCEPTIONS], &[]).len(), 1);
}

#[test]
fn rows_without_fields_with_one_twice_with_the_name_of_the_identifier_or_nested_break_the_rules() {
    for fields in [
        all([]),
        all([LABEL, LABEL]),
        all([setting(ROW_ID, TEXT)]),
        all([setting("text", ValueKind::Content { max: 10 })]),
    ] {
        assert_eq!(wrong_with(all([rows(fields)])).len(), 1, "{fields:?}");
    }
}

#[test]
fn grading_and_its_grades_go_together_with_numbers_names_and_a_highest_grade_of_their_own() {
    let first = grade(0, None, "max_grade");
    for (settings, features, grades) in [
        (all([HIGHEST]), all([feature::GRADING]), all([])),
        (all([HIGHEST]), all([]), all([first])),
        (
            all([HIGHEST]),
            all([feature::GRADING]),
            all([grade(1, None, "max_grade")]),
        ),
        (all([HIGHEST]), all([feature::GRADING]), all([first, first])),
        (all([]), all([feature::GRADING]), all([first])),
    ] {
        assert_eq!(
            wrong_with_grades(settings, features, grades).len(),
            1,
            "{grades:?}"
        );
    }
}
