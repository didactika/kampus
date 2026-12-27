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

//! The texts: their keys, their values, their plurals and what each language lacks.

use moodle2kampus::model::NoteState;

use crate::support::{model, says};

#[test]
fn a_text_has_its_values_between_braces_and_no_marks() {
    let model = model(&[(
        "lang/en/local_sample.php",
        "<?php
        $string['pluginname'] = 'Sample';
        $string['hello'] = 'Hello, {$a}';
        $string['handedin'] = '<b>{$a->fullname}</b> handed in {$a->what}';
        $string['openit'] = 'Please <a href=\"{$a->address}\">open {$a->what}</a> now.';
        $string['privacy:metadata'] = 'Nothing.';",
    )]);
    let english = &model.strings["en"];
    assert_eq!(english["local_sample.name"], "Sample");
    assert_eq!(english["local_sample.hello"], "Hello, {value}");
    assert_eq!(english["local_sample.handedin"], "{fullname} handed in {what}");
    assert_eq!(english["local_sample.openit"], "Please open {what} now.");
    assert!(!english.keys().any(|k| k.contains("privacy")));
    assert_eq!(model.text_keys["hello"], "local_sample.hello");
}

#[test]
fn a_text_for_one_thing_and_for_several_is_one_with_its_number() {
    let model = model(&[(
        "lang/en/local_sample.php",
        "<?php $string['note'] = '{$a} note'; $string['notes'] = '{$a} notes';",
    )]);
    let english = &model.strings["en"];
    assert_eq!(english["local_sample.note.one"], "{n} note");
    assert_eq!(english["local_sample.note.other"], "{n} notes");
}

#[test]
fn a_language_is_named_as_kampus_does_and_says_what_it_lacks() {
    let model = model(&[
        (
            "lang/en/local_sample.php",
            "<?php $string['a'] = 'A'; $string['b'] = 'B';",
        ),
        ("lang/pt_br/local_sample.php", "<?php $string['a'] = 'Á';"),
        ("lang/en_kids/local_sample.php", "<?php $string['a'] = 'Aa';"),
    ]);
    let languages: Vec<&str> = model.strings.keys().map(String::as_str).collect();
    assert_eq!(languages, ["en", "pt-BR"]);
    assert!(says(&model, NoteState::Do, "texts are not in pt-BR"));
    assert!(says(&model, NoteState::Left, "en_kids"));
}

#[test]
fn a_plugin_that_only_has_a_name_is_described_by_it_in_each_language() {
    let model = model(&[
        (
            "lang/en/local_sample.php",
            "<?php $string['pluginname'] = 'Sample'; $string['a'] = 'A';",
        ),
        (
            "lang/es/local_sample.php",
            "<?php $string['pluginname'] = 'Muestra';",
        ),
    ]);
    assert_eq!(model.strings["es"]["local_sample.about"], "Muestra");
    assert!(says(&model, NoteState::Do, "1 text is not in es"));
}
