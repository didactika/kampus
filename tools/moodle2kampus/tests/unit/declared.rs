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

//! What a plugin declares: permissions, work in the background, notifications, caches, settings and its API.

use std::fs;
use std::path::Path;

use moodle2kampus::analysis::Parsed;
use moodle2kampus::model::{NoteState, SettingKind, Shape, Verb};
use moodle2kampus::source::Source;
use moodle2kampus::translate;

use crate::support::{file, model, model_of, says};

#[test]
fn a_capability_is_a_permission_with_the_roles_of_a_new_campus() {
    let model = model(&[(
        "db/access.php",
        "<?php $capabilities = [
            'local/sample:manageall' => ['riskbitmask' => RISK_SPAM | RISK_PERSONAL, 'captype' => 'write',
                'contextlevel' => CONTEXT_COURSE,
                'archetypes' => ['editingteacher' => CAP_ALLOW, 'student' => CAP_PROHIBIT]],
            'local/sample:addinstance' => ['captype' => 'write', 'contextlevel' => CONTEXT_BLOCK],
        ];",
    )]);
    assert_eq!(model.permissions.len(), 1);
    let manage = &model.permissions[0];
    assert_eq!(
        (manage.name.as_str(), manage.writes, manage.lowest),
        ("manageall", true, "course")
    );
    assert_eq!(manage.risks, ["PersonalData", "Spam"]);
    assert_eq!(
        manage.roles,
        [
            ("platform_administrator", "Allow"),
            ("campus_administrator", "Allow"),
            ("teacher", "Allow"),
            ("learner", "Forbid"),
        ]
    );
    assert!(says(&model, NoteState::Left, "local/sample:addinstance"));
}

#[test]
fn a_task_is_a_job_and_its_hours_are_told() {
    let model = model(&[
        (
            "db/tasks.php",
            "<?php $tasks = [
                ['classname' => 'local_sample\\task\\clean_task', 'minute' => '15', 'hour' => '*/6'],
                ['classname' => 'local_sample\\task\\send', 'minute' => 'R', 'hour' => '3', 'disabled' => 1],
                ['classname' => 'local_sample\\task\\count', 'minute' => '5', 'hour' => 'R', 'dayofweek' => 'R'],
            ];",
        ),
        (
            "classes/task/later.php",
            "<?php namespace local_sample\\task;
            /** Writes a note later. */
            class later extends \\core\\task\\adhoc_task { public function execute() {} }",
        ),
    ]);
    let jobs: Vec<(&str, Option<&str>)> = model
        .jobs
        .iter()
        .map(|j| (j.name.as_str(), j.schedule.as_deref()))
        .collect();
    assert_eq!(
        jobs,
        [
            ("clean", Some("15 */6 * * *")),
            ("send", None),
            ("count", Some("5 2 * * 3")),
            ("later", None)
        ]
    );
    assert!(says(&model, NoteState::Check, "ran at a time chosen at random"));
    assert!(says(
        &model,
        NoteState::Check,
        "were off until somebody turned them on"
    ));
}

#[test]
fn an_observer_listens_to_the_event_that_says_the_same() {
    let model = model(&[(
        "db/events.php",
        "<?php $observers = [
            ['eventname' => '\\core\\event\\course_deleted', 'callback' => '\\local_sample\\watcher::gone'],
            ['eventname' => '\\mod_board\\event\\post_created', 'callback' => 'local_sample_posted'],
        ];",
    )]);
    let heard: Vec<(&str, &str)> = model
        .listeners
        .iter()
        .map(|l| (l.event.as_str(), l.name.as_str()))
        .collect();
    assert_eq!(heard, [("courses.course_deleted", "gone")]);
    assert!(says(&model, NoteState::Do, "mod_board\\event\\post_created, for"));
}

#[test]
fn a_message_goes_through_the_channels_it_had_on() {
    let model = model(&[(
        "db/messages.php",
        "<?php $messageproviders = [
            'late' => ['defaults' => ['popup' => MESSAGE_PERMITTED + MESSAGE_DEFAULT_ENABLED, 'email' => MESSAGE_PERMITTED]],
            'urgent' => ['defaults' => ['email' => MESSAGE_FORCED]],
        ];",
    )]);
    let kinds: Vec<(&str, &[&str], bool)> = model
        .notifications
        .iter()
        .map(|n| (n.name.as_str(), n.channels.as_slice(), n.required))
        .collect();
    assert_eq!(
        kinds,
        [
            ("late", ["inbox"].as_slice(), false),
            ("urgent", ["email"].as_slice(), true)
        ]
    );
}

#[test]
fn a_cache_that_was_not_of_everybody_asks_for_its_keys() {
    let model = model(&[(
        "db/caches.php",
        "<?php $definitions = [
            'counts' => ['mode' => cache_store::MODE_APPLICATION, 'ttl' => 60],
            'mine' => ['mode' => cache_store::MODE_SESSION],
        ];",
    )]);
    let caches: Vec<(&str, u64, bool)> = model
        .caches
        .iter()
        .map(|c| (c.name.as_str(), c.seconds, c.personal))
        .collect();
    assert_eq!(caches, [("counts", 60, false), ("mine", 86_400, true)]);
    assert!(says(&model, NoteState::Do, "put who reads it in its keys"));
}

#[test]
fn a_page_of_administration_is_a_list_of_settings() {
    let model = model(&[(
        "settings.php",
        "<?php if ($hassiteconfig) {
            $settings = new admin_settingpage('local_sample', 'Sample');
            $settings->add(new admin_setting_configcheckbox('local_sample/on', 'On', '', 1));
            $settings->add(new admin_setting_configtext('local_sample/most', 'Most', '', 5, PARAM_INT));
            $settings->add(new admin_setting_configselect('local_sample/way', 'Way', '', 'up', ['up' => 'Up', 'down' => 'Down']));
            $settings->add(new admin_setting_confightmleditor('local_sample/hello', 'Hello', '', ''));
            $settings->add(new admin_setting_configpasswordunmask('local_sample/key', 'Key', '', ''));
        }",
    )]);
    let kinds: Vec<(&str, &SettingKind)> = model
        .settings
        .iter()
        .map(|s| (s.name.as_str(), &s.kind))
        .collect();
    assert_eq!(kinds.len(), 4);
    assert_eq!(kinds[0], ("on", &SettingKind::Boolean { default: true }));
    assert!(matches!(
        kinds[1],
        ("most", SettingKind::Integer { default: 5, .. })
    ));
    assert_eq!(
        kinds[2].1,
        &SettingKind::Choice {
            options: vec!["up".to_owned(), "down".to_owned()],
            default: "up".to_owned()
        }
    );
    assert!(matches!(kinds[3].1, SettingKind::RichText { .. }));
    assert!(says(&model, NoteState::Do, "The setting key is a secret"));
    assert!(
        model
            .permissions
            .iter()
            .any(|p| p.name == "configure" && p.source.is_empty())
    );
}

#[test]
fn a_function_of_the_services_is_an_operation_with_its_types() {
    let model = model(&[
        (
            "db/services.php",
            "<?php $functions = ['local_sample_find_notes' => ['classname' => 'local_sample\\external\\find',
                'methodname' => 'execute', 'description' => 'Finds notes.', 'type' => 'read',
                'capabilities' => 'local/sample:view']];",
        ),
        (
            "classes/external/find.php",
            "<?php namespace local_sample\\external;
            class find extends \\core_external\\external_api {
                public static function execute_parameters() {
                    return new external_function_parameters([
                        'courseid' => new external_value(PARAM_INT, 'The course'),
                        'words' => new external_multiple_structure(new external_value(PARAM_TEXT, 'A word')),
                        'page' => new external_value(PARAM_INT, 'The page', VALUE_DEFAULT, 1),
                    ]);
                }
                public static function execute($courseid, $words, $page = 1) { return []; }
                public static function execute_returns() {
                    return new external_multiple_structure(new external_single_structure([
                        'id' => new external_value(PARAM_INT, 'The note'),
                        'done' => new external_value(PARAM_BOOL, 'Whether it is done', VALUE_OPTIONAL),
                    ]));
                }
            }",
        ),
    ]);
    let found = &model.operations[0];
    assert_eq!((found.name.as_str(), found.reads), ("find_notes", true));
    assert_eq!(found.verb, Verb::Post, "a list does not go in an address");
    assert_eq!(found.permissions, ["local/sample:view"]);
    let Shape::Object { fields, .. } = &found.takes else {
        panic!("{:?}", found.takes)
    };
    assert_eq!(
        (fields[0].name.as_str(), &fields[0].shape),
        ("course_id", &Shape::Uuid)
    );
    assert_eq!(
        fields[1].shape,
        Shape::List {
            of: Box::new(Shape::Text)
        }
    );
    assert_eq!(fields[2].default, Some(serde_json::json!(1)));
    let Shape::List { of } = &found.answers else {
        panic!("{:?}", found.answers)
    };
    let Shape::Object { fields, .. } = of.as_ref() else {
        panic!("{of:?}")
    };
    assert!(fields[1].optional);
}

#[test]
fn a_plugin_of_a_type_without_equal_is_local_and_keeps_its_type_in_its_name() {
    let version = "<?php $plugin->component = 'tool_sweep'; $plugin->version = 1;";
    let model = model(&[("version.php", version)]);
    assert_eq!(
        (model.identity.kind, model.identity.component.as_str()),
        ("local", "local_tool_sweep")
    );
    assert_eq!(model.identity.service, "ToolSweep");
}

#[test]
fn a_plugin_called_as_one_kampus_brings_is_told() {
    let named = |component: &str| {
        let version = format!("<?php $plugin->component = '{component}'; $plugin->version = 2026010100;");
        let source = Source::from_files("sample", vec![file("version.php", &version)]).unwrap();
        model_of(&Parsed::new(source), &translate::Options::default())
    };
    let told = "Kampus brings a plugin called widget_text";
    assert!(says(&named("block_text"), NoteState::Do, told));
    assert!(!says(&named("block_sundial"), NoteState::Do, "Kampus brings"));
}

#[test]
fn the_plugins_kampus_brings_are_those_of_its_modules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    for module in fs::read_dir(root.join("crates")).unwrap() {
        let module = module.unwrap();
        let Ok(plugins) = fs::read_dir(module.path().join("plugins")) else {
            continue;
        };
        for plugin in plugins {
            found.push(format!(
                "{}_{}",
                module.file_name().display(),
                plugin.unwrap().file_name().display()
            ));
        }
    }
    found.sort();
    let kept: Vec<&str> = include_str!("../../data/kampus-plugins.txt").lines().collect();
    assert_eq!(kept, found, "data/kampus-plugins.txt has another list");
}
