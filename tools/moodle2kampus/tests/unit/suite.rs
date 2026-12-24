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

//! The suite: which plugins it finds, what it says of each one and how it goes on.

use std::fs;
use std::path::Path;
use std::time::Duration;

use moodle2kampus::suite::{Commands, Task, Tried, find, suite, summary};

/// Writes a plugin with one table, with the name of its component.
fn plugin(folder: &Path, component: &str) {
    fs::create_dir_all(folder.join("db")).unwrap();
    fs::write(
        folder.join("version.php"),
        format!("<?php $plugin->component = '{component}'; $plugin->version = 2026010100;"),
    )
    .unwrap();
    fs::write(
        folder.join("locallib.php"),
        "<?php function local_double(int $n): int { return $n * 2; }",
    )
    .unwrap();
}

/// A folder of plugins, one that is not a package and a repository with what the suite reads of it.
fn stage(folder: &Path) -> Task {
    let plugins = folder.join("plugins");
    plugin(&plugins.join("local/one"), "local_one");
    plugin(&plugins.join("local/one/part/three"), "local_three");
    plugin(&plugins.join("local/one/tests/fixtures/four"), "local_four");
    plugin(&plugins.join("two"), "local_two");
    fs::write(plugins.join("broken.zip"), "nothing").unwrap();
    let kampus = folder.join("kampus");
    let support = kampus.join("tools/moodle2kampus/tests/converted/tests/support");
    fs::create_dir_all(&support).unwrap();
    fs::write(support.join("installs.rs"), "").unwrap();
    let needs = "[package]\nname = \"tests\"\n\n[dev-dependencies]\nkampus-db.workspace = true\n\
                 kampus-files = { path = \"../../../../crates/files\" }\n\
                 kampus-one = { path = \"../expected/native/one\" }\n\n[lints]\nworkspace = true\n";
    fs::write(support.join("../../Cargo.toml"), needs).unwrap();
    fs::write(kampus.join("Cargo.lock"), "").unwrap();
    let manifest = "[workspace]\nmembers = [\"crates/*\"]\n[workspace.dependencies]\nkampus-db = { path = \"crates/db\" }\n";
    fs::write(kampus.join("Cargo.toml"), manifest).unwrap();
    Task {
        plugins,
        out: folder.join("out"),
        kampus,
        size: 10,
        limit: Duration::from_secs(20),
        commands: Commands {
            build: "echo 'error: could not compile `kampus-local-two` (lib) due to 1 previous error'; \
                    echo 'plugins/local_two/src/lib.rs:4:1: error: something is missing'; exit 1"
                .to_owned(),
            lint: "echo 'plugins/local_one/src/lib.rs:1:1: warning: something'".to_owned(),
            install: "cp Cargo.toml campus/tests/suite/main.rs ../..; cp campus/Cargo.toml ../../campus.toml; cat <<'E'
test local_one::keeps_the_rules_of_its_type ... ok
test local_one::installs_and_leaves_nothing_behind ... ok
test local_three::keeps_the_rules_of_its_type ... ok
test local_three::installs_and_leaves_nothing_behind ... FAILED
failures:

---- local_three::installs_and_leaves_nothing_behind stdout ----
its tables are still there

failures:
    local_three::installs_and_leaves_nothing_behind
E"
            .to_owned(),
        },
    }
}

#[test]
fn a_folder_has_its_plugins_and_those_inside_them_but_not_those_of_their_tests() {
    let folder = tempfile::tempdir().unwrap();
    let task = stage(folder.path());
    let found: Vec<String> = find(&task.plugins).unwrap().into_iter().map(|f| f.path).collect();
    assert_eq!(found, ["broken.zip", "local/one", "local/one/part/three", "two"]);
}

#[test]
fn it_is_known_of_each_plugin_how_far_it_goes() {
    let folder = tempfile::tempdir().unwrap();
    let mut task = stage(folder.path());
    let tried = suite(&task, &mut |_| ()).unwrap();
    let of = |plugin: &str| tried.iter().find(|t| t.plugin == plugin).unwrap();
    assert_ne!(of("broken.zip").refused, "");
    let one = of("local/one");
    assert!(one.builds && one.keeps && one.installs, "{one:?}");
    assert_eq!((one.findings, one.written), (1, 1));
    assert_eq!(one.said, ["src/lib.rs:1:1: warning: something"]);
    let three = of("local/one/part/three");
    assert!(three.builds && three.keeps && !three.installs, "{three:?}");
    assert_eq!(three.said, ["its tables are still there"]);
    let two = of("two");
    assert!(!two.builds && !two.installs);
    assert_eq!(two.said, ["src/lib.rs:4:1: error: something is missing"]);
    let read = |name: &str| fs::read_to_string(folder.path().join(name)).unwrap();
    let manifest = read("Cargo.toml");
    assert!(manifest.contains(r#"members = ["plugins/local_one", "plugins/local_three", "campus"]"#));
    assert!(manifest.contains("/kampus/crates/db\""), "{manifest}");
    let campus = read("campus.toml");
    for needed in [
        "kampus-db.workspace = true\n",
        "/kampus/crates/files\" }\n",
        "/kampus/crates/widget\" }\n",
        "kampus-local-one = { path = \"../plugins/local_one\" }\n",
    ] {
        assert!(campus.contains(needed), "{needed} in {campus}");
    }
    assert!(!campus.contains("/expected/") && !campus.contains("[lints]"));
    assert!(read("main.rs").contains("mod local_one;\nmod local_three;\n"));
    task.commands = Commands {
        build: "exit 1".to_owned(),
        lint: "exit 1".to_owned(),
        install: "exit 1".to_owned(),
    };
    assert_eq!(suite(&task, &mut |_| ()).unwrap(), tried, "it is not tried again");
    fs::remove_file(task.out.join("results/two.json")).unwrap();
    let failure = suite(&task, &mut |_| ()).unwrap_err().to_string();
    assert!(failure.contains("the plugins cannot be built"), "{failure}");
}

#[test]
fn the_table_counts_and_names_no_plugin() {
    let good = Tried {
        plugin: "red".to_owned(),
        kind: "local".to_owned(),
        builds: true,
        keeps: true,
        installs: true,
        written: 3,
        begun: 1,
        waiting: 2,
        ..Tried::default()
    };
    let bad = Tried {
        plugin: "blue".to_owned(),
        refused: "it is not one".to_owned(),
        ..Tried::default()
    };
    let table = summary(&[good, bad]);
    assert!(
        table.contains("| local | 1 | 1 | 1 | 1 | 1 | 1 | 3 | 1 | 2 |\n"),
        "{table}"
    );
    assert!(table.contains("| not known | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |\n"));
    assert!(table.contains("| **All** | 2 | 1 | 1 | 1 | 1 | 1 | 3 | 1 | 2 |\n"));
    assert!(!table.contains("red") && !table.contains("blue"));
}
