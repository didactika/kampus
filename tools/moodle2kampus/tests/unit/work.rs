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

//! The packages of the functions a conversion leaves, and the loop that finishes them.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use moodle2kampus::conversion::{Options, convert};
use moodle2kampus::work::{Outcome, Package, Task, apply, finish};
use moodle2kampus::write::{self, Files};

use super::golden;
use super::support::fixture;

/// The file of the plugin of these tests.
const FILE: &str = "src/service/cabinet.rs";

/// What the file has: a function that waits.
const WAITS: &str = "impl Keys {
    /// The code after another one.
    pub fn after(code: &str) -> String {
        let _ = \"}\";
        waiting(\"cabinet::after\")
    }

    /// The last code.
    pub fn last() -> i64 {
        9
    }
}
";

/// An answer that writes it, with words around the diff and lines counted wrong.
const ANSWER: &str = "The function adds one:

--- a/src/service/cabinet.rs
+++ b/src/service/cabinet.rs
@@ -40,3 +40,2 @@
     pub fn after(code: &str) -> String {
-        let _ = \"}\";
-        waiting(\"cabinet::after\")
+        format!(\"{code}+\")
     }
--- /dev/null
+++ b/tests/unit/cabinet.rs
@@ -0,0 +1,4 @@
+#[test]
+fn a_code_has_another_one_after_it() {
+    assert_eq!(Keys::after(\"a\"), \"a+\");
+}

That is all.
";

/// The files of the plugin.
fn files() -> BTreeMap<String, String> {
    BTreeMap::from([(FILE.to_owned(), WAITS.to_owned())])
}

/// A diff of one hunk over the file.
fn diff(hunk: &str) -> String {
    format!("--- a/{FILE}\n+++ b/{FILE}\n@@ -1 +1 @@\n{hunk}")
}

#[test]
fn an_answer_goes_where_its_lines_are() {
    let now = apply(&files(), ANSWER).unwrap();
    assert!(now[FILE].contains("        format!(\"{code}+\")\n    }\n\n    /// The last code."));
    assert!(!now[FILE].contains("waiting("));
    assert!(now["tests/unit/cabinet.rs"].ends_with("\"a+\");\n}\n"));
}

#[test]
fn an_answer_stays_in_the_folders_of_the_code_and_silences_nothing() {
    let refused = |answer: &str| apply(&files(), answer).unwrap_err().to_string();
    assert_eq!(refused("I could not do it."), "the answer has no unified diff");
    for path in ["Cargo.toml", "src/../Cargo.toml", "/etc/hosts", "tests"] {
        let answer = format!("--- /dev/null\n+++ b/{path}\n@@ -0,0 +1 @@\n+x\n");
        assert!(
            refused(&answer).contains("only changes the files under"),
            "{path}"
        );
    }
    let gone = format!("--- a/{FILE}\n+++ /dev/null\n@@ -1 +0,0 @@\n-impl Keys {{\n");
    assert!(refused(&gone).contains("may not take a file away"));
    assert!(refused(&diff("-        9\n+        todo!()\n")).contains("may not add `todo!(`"));
    assert!(refused(&diff("+    #[allow(dead_code)]\n         9\n")).contains("may not add `#[allow(`"));
    assert!(refused(&diff("-        8\n+        9\n")).contains("starts with `8` are not in the file"));
    let twice = format!("--- /dev/null\n+++ b/{FILE}\n@@ -0,0 +1 @@\n+x\n");
    assert!(refused(&twice).contains("there already"));
}

#[test]
fn each_function_that_waits_has_a_package_with_what_it_needs() {
    let done = convert(&fixture("local_loans"), &Options::default()).unwrap();
    let packages: BTreeMap<&str, Package> = done
        .work
        .iter()
        .map(|(path, text)| (path, serde_json::from_str(text).unwrap()))
        .collect();
    let waiting = done
        .model
        .pieces
        .iter()
        .filter(|p| !p.logic.why.is_empty())
        .count();
    assert_eq!(packages.len(), waiting);
    for (path, package) in &packages {
        let wanted = &package.function;
        assert_eq!(*path, format!("{}/{}.json", wanted.module, wanted.name));
        assert!(!wanted.stops.is_empty(), "{path}");
        assert!(
            wanted.signature.contains(&format!("fn {}(", wanted.name)),
            "{}",
            wanted.signature
        );
        let file = done.written.plugin.get(&wanted.file).unwrap();
        assert!(file.contains("waiting("), "{path}");
        assert!(package.source.text.contains("function "), "{path}");
        assert!(package.helpers.iter().any(|h| h.signature.contains("fn table(")));
        assert!(package.helpers.iter().all(|h| !h.about.is_empty()), "{path}");
        assert!(!package.tests.is_empty() && !package.answer.is_empty());
    }
}

/// Writes a plugin whose function waits, with its package, and answers the task of finishing it.
fn task(folder: &Path, assistant: &str, checks: &[&str]) -> Task {
    let done = convert(&fixture("local_loans"), &Options::default()).unwrap();
    let (_, text) = done.work.iter().next().unwrap();
    let mut package: Package = serde_json::from_str(text).unwrap();
    "after".clone_into(&mut package.function.name);
    "cabinet".clone_into(&mut package.function.module);
    FILE.clone_into(&mut package.function.file);
    let (plugin, work) = (folder.join("plugin"), folder.join("work"));
    std::fs::create_dir_all(plugin.join("src/service")).unwrap();
    std::fs::create_dir_all(work.join("cabinet")).unwrap();
    std::fs::write(plugin.join(FILE), WAITS).unwrap();
    std::fs::write(folder.join("answer.diff"), ANSWER).unwrap();
    std::fs::write(
        work.join("cabinet/after.json"),
        serde_json::to_string(&package).unwrap(),
    )
    .unwrap();
    Task {
        plugin,
        work,
        assistant: (!assistant.is_empty()).then(|| assistant.to_owned()),
        checks: checks.iter().map(|&c| c.to_owned()).collect(),
        only: Vec::new(),
        attempts: 2,
        limit: Duration::from_secs(20),
    }
}

/// How the function ended.
fn ended(task: &Task) -> Outcome {
    let mut done = finish(task, &mut |_| ()).unwrap();
    assert_eq!(done.0.len(), 1);
    let (name, outcome) = done.0.remove(0);
    assert_eq!(name, "cabinet::after");
    outcome
}

#[test]
fn an_answer_that_passes_stays_and_is_not_asked_for_again() {
    let folder = tempfile::tempdir().unwrap();
    let task = task(folder.path(), "cat ../answer.diff", &["true"]);
    assert_eq!(ended(&task), Outcome::Now { attempt: 1 });
    let now = std::fs::read_to_string(task.plugin.join(FILE)).unwrap();
    assert!(now.contains("format!("), "{now}");
    assert!(task.plugin.join("tests/unit/cabinet.rs").is_file());
    assert_eq!(ended(&task), Outcome::Already);
}

#[test]
fn an_answer_that_does_not_pass_leaves_the_plugin_as_it_was() {
    let folder = tempfile::tempdir().unwrap();
    let check = "if test -d tests; then echo 'the check found a fault'; exit 1; fi";
    let assistant = "cat > ../asked.json; cat ../answer.diff";
    let task = task(folder.path(), assistant, &[check]);
    let Outcome::Waiting { why } = ended(&task) else {
        panic!("it should wait");
    };
    assert!(why.contains("the check found a fault"), "{why}");
    assert_eq!(std::fs::read_to_string(task.plugin.join(FILE)).unwrap(), WAITS);
    assert!(!task.plugin.join("tests/unit/cabinet.rs").exists());
    let asked: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(folder.path().join("asked.json")).unwrap()).unwrap();
    assert_eq!(asked["attempt"], 2);
    assert_eq!(asked["present"], WAITS);
    assert_eq!(asked["function"]["name"], "after");
    assert_eq!(asked["refused"]["answer"], ANSWER);
    let kept = std::fs::read_to_string(task.work.join("cabinet/after.refused.txt")).unwrap();
    assert!(kept.contains("the check found a fault") && kept.contains("+++ b/"));
}

#[test]
fn what_is_answered_has_to_be_whole_and_tested() {
    let folder = tempfile::tempdir().unwrap();
    let why = |assistant: &str| match ended(&task(folder.path(), assistant, &["true"])) {
        Outcome::Waiting { why } => why,
        other => panic!("{other:?}"),
    };
    assert!(why("").starts_with("it "));
    assert!(why("echo no; exit 3").contains("The assistant failed: no"));
    assert!(why("echo nothing").contains("no unified diff"));
    assert!(why("sed '/^--- .dev/,$d' ../answer.diff").contains("adds no test"));
    let test = format!("cat <<'E'\n{}E\n", ANSWER.split_once("     }\n").unwrap().1);
    assert!(why(&test).contains("calls `waiting` still"));
    assert!(why("echo mine > src/mine.rs").contains("it has to answer a diff"));
    assert!(!folder.path().join("plugin/src/mine.rs").exists());
}

#[test]
fn a_plugin_that_does_not_pass_is_not_touched_and_a_command_has_a_limit() {
    let folder = tempfile::tempdir().unwrap();
    let mut task = task(folder.path(), "cat ../answer.diff", &["sleep 30"]);
    task.limit = Duration::from_millis(300);
    let failure = finish(&task, &mut |_| ()).unwrap_err().to_string();
    assert!(failure.contains("does not pass its checks as it is"), "{failure}");
    assert!(failure.contains("It did not end in"), "{failure}");
    task.only = vec!["cabinet::another".to_owned()];
    assert_eq!(finish(&task, &mut |_| ()).unwrap().0.len(), 0);
}

#[test]
fn the_support_of_what_waits_goes_with_the_last_function() {
    let folder = tempfile::tempdir().unwrap();
    let task = task(folder.path(), "cat ../answer.diff", &["true"]);
    let file = format!("use crate::support::{{person, waiting}};\n\n{WAITS}");
    std::fs::write(task.plugin.join(FILE), file).unwrap();
    let support = "/// Who.\nfn person() {}\n\n/// Nothing yet.\n/// At all.\nfn waiting() {}\n\n/// More.\nfn more() {}\n";
    std::fs::create_dir_all(task.plugin.join("src/support")).unwrap();
    std::fs::write(task.plugin.join("src/support/mod.rs"), support).unwrap();
    assert_eq!(ended(&task), Outcome::Now { attempt: 1 });
    let read = |path: &str| std::fs::read_to_string(task.plugin.join(path)).unwrap();
    assert!(read(FILE).starts_with("use crate::support::person;\n\nimpl Keys"));
    assert_eq!(
        read("src/support/mod.rs"),
        "/// Who.\nfn person() {}\n\n/// More.\nfn more() {}\n"
    );
}

#[test]
fn a_plugin_is_finished_to_its_last_function() {
    let folder = tempfile::tempdir().unwrap();
    let options = Options {
        write: write::Options {
            kampus: "../../../../../..".to_owned(),
            date: "2026-12-24".to_owned(),
            ..write::Options::default()
        },
        ..Options::default()
    };
    let done = convert(&fixture("local_keys"), &options).unwrap();
    let plugin = done.save(folder.path()).unwrap();
    let answers = fixture("answers/local_keys").to_string_lossy().replace('\\', "/");
    let name = r#"sed -n 's/^    "name": "\(.*\)",$/\1/p' | head -n 1"#;
    let task = Task {
        plugin: plugin.clone(),
        work: folder.path().join("work"),
        assistant: Some(format!("cat \"{answers}/$({name}).diff\"")),
        checks: vec!["true".to_owned()],
        only: Vec::new(),
        attempts: 1,
        limit: Duration::from_secs(20),
    };
    let ended = finish(&task, &mut |_| ()).unwrap();
    let now = Outcome::Now { attempt: 1 };
    let expected = ["cabinet::next_code", "cabinet::rooms_line"].map(|name| (name.to_owned(), now.clone()));
    assert_eq!(ended.0, expected);
    let mut files = Files::default();
    for (path, text) in golden::kept(&plugin) {
        assert!(!text.contains("waiting"), "{path}");
        files.add(path, text);
    }
    golden::compare("finished/local_keys", &files);
}
