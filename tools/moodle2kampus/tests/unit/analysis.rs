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

//! What is known of a plugin once it is analysed.

use moodle2kampus::analysis::{self, Analysis, Role, TargetState};
use moodle2kampus::equivalence::{State, Table};

use super::support::{analysed, plugin};

/// The role of a file.
fn role(analysis: &Analysis, path: &str) -> Role {
    analysis.files.iter().find(|f| f.path == path).unwrap().role
}

#[test]
fn a_plugin_says_what_it_is() {
    let loans = analysed("local_loans").plugin;
    assert_eq!(loans.component, "local_loans");
    assert_eq!(loans.version, Some(2_026_050_102));
    assert_eq!(loans.release.as_deref(), Some("1.2.0"));
    assert_eq!(loans.requires.as_deref(), Some("2024100700"));
    assert_eq!(loans.supported, Some((405, 503)));
    assert_eq!(loans.maturity, Some("beta"));
    assert_eq!(loans.license.as_deref(), Some("GPL-3.0-or-later"));
    assert_eq!(loans.copyrights, ["2026 Example Workshop <workshop@example.org>"]);
    assert_eq!(loans.title.as_deref(), Some("Register of loans"));
    let notice = analysed("block_notice").plugin;
    assert_eq!(notice.dependencies[0].component, "local_loans");
    assert_eq!(notice.dependencies[0].version, Some(2_026_050_100));
}

#[test]
fn each_type_of_plugin_has_its_own_in_kampus() {
    for (name, kind) in [
        ("local_loans", "local"),
        ("block_notice", "widget"),
        ("mod_checklist", "activity"),
    ] {
        let target = analysed(name).plugin.kind.target;
        assert_eq!((target.kind, target.state), (kind, TargetState::Ready), "{name}");
    }
}

#[test]
fn every_file_has_a_role() {
    let loans = analysed("local_loans");
    for (path, expected) in [
        ("version.php", Role::Manifest),
        ("db/install.xml", Role::Schema),
        ("db/upgrade.php", Role::Upgrade),
        ("db/access.php", Role::Capabilities),
        ("db/services.php", Role::Services),
        ("db/events.php", Role::Observers),
        ("db/tasks.php", Role::Tasks),
        ("db/messages.php", Role::Messages),
        ("db/caches.php", Role::Caches),
        ("settings.php", Role::Settings),
        ("lang/es/local_loans.php", Role::Strings),
        ("templates/items.mustache", Role::Template),
        ("classes/privacy/provider.php", Role::Privacy),
        ("classes/event/item_lent.php", Role::Event),
        ("classes/task/send_reminders.php", Role::Task),
        ("classes/external/lend.php", Role::External),
        ("classes/manager.php", Role::Logic),
        ("lib.php", Role::Logic),
        ("index.php", Role::Page),
        ("amd/src/items.js", Role::Script),
        ("amd/build/items.min.js", Role::Built),
        ("styles.css", Role::Style),
        ("pix/icon.svg", Role::Asset),
        ("tests/manager_test.php", Role::Test),
        ("README.md", Role::Repository),
    ] {
        assert_eq!(role(&loans, path), expected, "{path}");
    }
    assert_eq!(role(&analysed("block_notice"), "edit_form.php"), Role::Form);
}

#[test]
fn what_comes_from_others_is_told_apart() {
    let parsed = plugin(&[
        (
            "thirdpartylibs.xml",
            "<libraries><library><location>lib/parts</location></library></libraries>",
        ),
        (
            "lib/parts/code.php",
            "<?php function other() { get_string('a'); }",
        ),
        ("lib/own.php", "<?php function local_sample_own() {}"),
    ]);
    let found = analysis::analyse(&parsed, &Table::load().unwrap()).unwrap();
    assert_eq!(role(&found, "lib/parts/code.php"), Role::Vendored);
    assert_eq!(role(&found, "lib/own.php"), Role::Logic);
    assert_eq!(found.functions.len(), 1);
    assert!(found.uses.is_empty(), "{:?}", found.uses);
}

#[test]
fn functions_classes_and_callbacks_have_their_place() {
    let loans = analysed("local_loans");
    let own: Vec<_> = loans.functions.iter().filter(|f| f.file == "lib.php").collect();
    let menu = own[0];
    assert_eq!(menu.name, "local_loans_extend_navigation_course");
    assert_eq!(menu.callback.as_deref(), Some("extend_navigation_course"));
    assert_eq!((menu.file.as_str(), menu.parameters.len()), ("lib.php", 3));
    assert_eq!(own[1].callback, None);
    let manager = loans
        .classes
        .iter()
        .find(|c| c.name == "local_loans\\manager")
        .unwrap();
    assert_eq!(manager.methods.len(), 11);
    let checklist = analysed("mod_checklist");
    let callbacks: Vec<_> = checklist
        .functions
        .iter()
        .filter_map(|f| f.callback.as_deref())
        .collect();
    assert_eq!(
        callbacks,
        ["supports", "add_instance", "update_instance", "delete_instance"]
    );
}

#[test]
fn what_it_uses_has_its_equivalence_and_its_places() {
    let loans = analysed("local_loans");
    let of = |api: &str| loans.uses.iter().find(|u| u.api == api).unwrap();
    let require = of("require_capability()");
    assert!(require.known);
    assert_eq!((require.state, require.places.len()), (State::Direct, 4));
    assert_eq!(of("$DB->get_records_sql()").state, State::Manual);
    assert_eq!(of("script:core/str").places[0].file, "amd/src/items.js");
    assert_eq!(of("callback:extend_navigation_course").places[0].line, 23);
    assert!(
        !loans.uses.iter().any(|u| u.api.contains("local_loans")),
        "its own code is not a use"
    );
}

#[test]
fn what_the_table_does_not_know_is_left_to_a_person() {
    let parsed = plugin(&[(
        "lib.php",
        "<?php\nfunction local_sample_x() { return some_platform_call(); }",
    )]);
    let found = analysis::analyse(&parsed, &Table::load().unwrap()).unwrap();
    assert_eq!(found.uses.len(), 1);
    assert!(!found.uses[0].known);
    assert_eq!(found.uses[0].state, State::Manual);
}

#[test]
fn a_name_that_is_not_one_of_a_plugin_is_refused() {
    for name in ["loans", "local_", "Local_x", "local_x-y", "../x_y"] {
        let parsed = moodle2kampus::analysis::Parsed::new(
            moodle2kampus::source::Source::from_files(
                "x",
                vec![super::support::file(
                    "version.php",
                    &format!("<?php $plugin->component = '{name}';"),
                )],
            )
            .unwrap(),
        );
        assert!(
            analysis::analyse(&parsed, &Table::load().unwrap()).is_err(),
            "{name}"
        );
    }
}
