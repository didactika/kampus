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

//! What an activity asks of whoever places it: the introduction, the dates and the limits by the names the core reads
//! them, its grade, and what is only called as one of them.

use moodle2kampus::model::{Model, Setting, SettingKind};
use moodle2kampus::source::Source;
use moodle2kampus::{analysis::Parsed, translate};

use crate::support::{file, model_of, tables};

/// The model of an activity called `harvest`, with what it supports and the body of its form.
fn harvest(supports: &str, form: &str) -> Model {
    let lib = format!(
        "<?php function harvest_supports($feature) {{ switch ($feature) {{ {supports} default: return null; }} }}"
    );
    let form = format!(
        "<?php class mod_harvest_mod_form extends moodleform_mod {{ function definition() {{ $mform = $this->_form; {form} }} }}"
    );
    let fields = r#"<FIELDS><FIELD NAME="id" TYPE="int" LENGTH="10" NOTNULL="true" SEQUENCE="true"/>
        <FIELD NAME="course" TYPE="int" LENGTH="10" NOTNULL="true"/>
        <FIELD NAME="intro" TYPE="text" NOTNULL="false"/></FIELDS><KEYS></KEYS>"#;
    let files = vec![
        file(
            "version.php",
            "<?php $plugin->component = 'mod_harvest'; $plugin->version = 2026010100;",
        ),
        file("lib.php", &lib),
        file("mod_form.php", &form),
        file("db/install.xml", &tables(&[("harvest", fields)])),
    ];
    let parsed = Parsed::new(Source::from_files("harvest", files).unwrap());
    model_of(&parsed, &translate::Options::default())
}

/// A setting of the activity.
fn field<'m>(model: &'m Model, name: &str) -> &'m Setting {
    let shown = model.shown.as_ref().unwrap();
    shown
        .fields
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("no {name} in {:?}", shown.fields))
}

#[test]
fn the_introduction_of_an_activity_is_content_and_goes_first() {
    let model = harvest("", "");
    let shown = model.shown.as_ref().unwrap();
    assert_eq!(shown.fields[0].name, "introduction");
    assert_eq!(shown.fields[0].kind, SettingKind::Content { max: 100_000 });
    assert!(shown.grade.is_none());
}

#[test]
fn the_dates_and_the_limits_have_the_names_the_core_reads_them_by() {
    let model = harvest(
        "",
        "$mform->addElement('date_time_selector', 'timeopen', 'Opens', ['optional' => true]);
         $mform->addElement('date_time_selector', 'duedate', 'Due');
         $mform->addElement('duration', 'timelimit', 'Limit');
         $mform->addElement('select', 'maxattempts', 'Attempts', [0 => 'All', 1 => 'One', 3 => 'Three']);
         $mform->setDefault('maxattempts', 1);",
    );
    assert_eq!(field(&model, "opens_at").kind, SettingKind::Instant);
    assert_eq!(field(&model, "due_at").kind, SettingKind::Instant);
    assert!(matches!(
        field(&model, "time_limit_seconds").kind,
        SettingKind::Integer { min: 0, .. }
    ));
    let attempts = SettingKind::Integer {
        min: 0,
        max: 3,
        default: 1,
    };
    assert_eq!(field(&model, "attempts").kind, attempts);
    assert!(model.shown.unwrap().features.contains(&"EXCEPTIONS"));
}

#[test]
fn what_is_only_called_as_a_date_or_a_limit_has_another_name() {
    let model = harvest(
        "",
        "$mform->addElement('text', 'duedate', 'Due'); $mform->setType('duedate', PARAM_TEXT);
         $mform->addElement('advcheckbox', 'attempts', 'Attempts');",
    );
    assert!(matches!(
        field(&model, "due_at_value").kind,
        SettingKind::Text { .. }
    ));
    assert!(matches!(
        field(&model, "attempts_value").kind,
        SettingKind::Boolean { .. }
    ));
    assert!(!model.shown.unwrap().features.contains(&"EXCEPTIONS"));
}

#[test]
fn a_graded_activity_has_the_settings_of_its_grade() {
    let model = harvest(
        "case FEATURE_GRADE_HAS_GRADE: return true; case FEATURE_GROUPS: return true;",
        "$mform->addElement('advcheckbox', 'grade', 'Grade it');",
    );
    let grade = model.shown.as_ref().unwrap().grade.clone().unwrap();
    assert_eq!(grade.max, "grade");
    assert!(matches!(
        field(&model, &grade.max).kind,
        SettingKind::Decimal {
            max: 1_000,
            default: 100,
            ..
        }
    ));
    assert!(matches!(
        field(&model, &grade.pass).kind,
        SettingKind::Decimal { default: 0, .. }
    ));
    assert!(matches!(
        field(&model, "grade_value").kind,
        SettingKind::Boolean { .. }
    ));
    let features = model.shown.unwrap().features;
    assert!(features.contains(&"GRADING") && features.contains(&"GROUPS"));
}
