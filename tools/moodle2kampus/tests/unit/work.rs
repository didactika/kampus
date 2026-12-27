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
use moodle2kampus::work::{Line, Outcome, Package, Task, apply, finish};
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
    let now = apply(&files(), ANSWER, &[]).unwrap();
    assert!(now[FILE].contains("        format!(\"{code}+\")\n    }\n\n    /// The last code."));
    assert!(!now[FILE].contains("waiting("));
    assert!(now["tests/unit/cabinet.rs"].ends_with("\"a+\");\n}\n"));
}

#[test]
fn an_answer_stays_in_the_folders_of_the_code_and_silences_nothing() {
    let refused = |answer: &str| apply(&files(), answer, &[]).unwrap_err().to_string();
    assert_eq!(refused("I could not do it."), "the answer has no unified diff");
    for path in ["build.rs", "src/../Cargo.toml", "/etc/hosts", "tests"] {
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
    let new = "--- a/tests/unit/new.rs\n+++ b/tests/unit/new.rs\n@@ -0,0 +1 @@\n+x\n";
    let now = apply(&files(), new, &[]).unwrap();
    assert_eq!(now["tests/unit/new.rs"], "x\n");
    let twice = format!("--- /dev/null\n+++ b/{FILE}\n@@ -0,0 +1 @@\n+x\n");
    assert!(refused(&twice).contains("there already"));
}

#[test]
fn an_answer_says_that_the_plugin_needs_more_only_with_the_lines_of_its_package() {
    let line = |file: &str, line: &str| Line {
        file: file.to_owned(),
        line: line.to_owned(),
    };
    let may_need = [
        line("Cargo.toml", "uuid.workspace = true"),
        line("version.toml", "files = \">=0.1.0\""),
    ];
    let mut files = files();
    files.insert(
        "Cargo.toml".to_owned(),
        "[dependencies]\nsqlx.workspace = true\n".to_owned(),
    );
    files.insert(
        "version.toml".to_owned(),
        "[component]\nversion = \"1.0.0\"\n".to_owned(),
    );
    let added = "--- a/Cargo.toml\n+++ b/Cargo.toml\n@@ -2 +2 @@\n sqlx.workspace = true\n+uuid.workspace = true\n\
                 --- a/version.toml\n+++ b/version.toml\n@@ -2 +2 @@\n version = \"1.0.0\"\n+\n+[requires]\n+files = \">=0.1.0\"\n";
    let now = apply(&files, added, &may_need).unwrap();
    assert!(now["Cargo.toml"].ends_with("sqlx.workspace = true\nuuid.workspace = true\n"));
    assert!(now["version.toml"].ends_with("[requires]\nfiles = \">=0.1.0\"\n"));
    let refused = |answer: &str| apply(&files, answer, &may_need).unwrap_err().to_string();
    let other = added.replace("+uuid", "+rand");
    assert!(refused(&other).contains("`rand.workspace = true` is not one of the lines it may add"));
    let taken = added.replace(" sqlx", "-sqlx");
    assert!(refused(&taken).contains("only adds lines to it"));
}

#[test]
fn a_function_is_finished_after_those_it_calls() {
    let folder = tempfile::tempdir().unwrap();
    let task = task(folder.path(), "", &[]);
    let two = WAITS.replace(
        "    /// The last code.",
        "    /// The first code.\n    pub fn begin() -> String {\n        waiting(\"cabinet::begin\")\n    }\n\n    /// The last code.",
    );
    std::fs::write(task.plugin.join(FILE), two).unwrap();
    let path = |name: &str| task.work.join(format!("cabinet/{name}.json"));
    let mut package: Package =
        serde_json::from_str(&std::fs::read_to_string(path("after")).unwrap()).unwrap();
    package.function.after = vec!["cabinet::begin".to_owned()];
    std::fs::write(path("after"), serde_json::to_string(&package).unwrap()).unwrap();
    "begin".clone_into(&mut package.function.name);
    package.function.after = vec!["cabinet::gone".to_owned()];
    std::fs::write(path("begin"), serde_json::to_string(&package).unwrap()).unwrap();
    let ended = finish(&task, &mut |_| ()).unwrap();
    let names: Vec<&str> = ended.0.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["cabinet::begin", "cabinet::after"]);
}

/// A class of the plugin of loans whose function uses a bit of everything, and what calls it.
const DESK: &str = "<?php
namespace local_loans;

/**
 * The desk where things are lent.
 */
class desk {
    /** @var int How many things the desk has room for. */
    const ROOM = 30;

    /** @var string Where it is. */
    protected string $place;

    /**
     * A desk.
     *
     * @param string $place Where it is.
     */
    public function __construct(string $place) {
        $this->place = get_config('local_loans', 'remind') ? $place : '';
    }

    /**
     * What the desk shows.
     *
     * @param int $courseid The course.
     * @return string
     */
    public function shows(int $courseid): string {
        global $OUTPUT;
        $context = \\context_course::instance($courseid);
        require_capability('local/loans:manage', $context);
        \\local_loans\\event\\item_lent::create(['context' => $context])->trigger();
        return $OUTPUT->render_from_template('local_loans/items', [
            'title' => get_string('noitems', 'local_loans') . $this->place,
            'days' => get_config('local_loans', 'days'),
            'room' => self::ROOM,
            'locked' => get_config('local_loans', 'secret') !== '',
            'text' => file_get_contents('php://input'),
            'shelf' => (new shelf())->label(3),
        ]);
    }

    /**
     * What a desk of the library shows.
     *
     * @return string
     */
    public static function library(): string {
        return (new desk('Library'))->shows(1);
    }
}

/**
 * A shelf the platform searches.
 */
class shelf extends \\core_search\\base {
    /** Its label. */
    public function label(int $number): string {
        return $this->prefix() . $number;
    }

    /** What its label starts with. */
    public function prefix(): string {
        return 'S';
    }
}
";

/// Copies a folder.
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let to = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy(&path, &to);
        } else {
            std::fs::copy(&path, &to).unwrap();
        }
    }
}

#[test]
fn a_package_tells_what_is_around_the_function() {
    let folder = tempfile::tempdir().unwrap();
    copy(&fixture("local_loans"), folder.path());
    std::fs::write(folder.path().join("classes/desk.php"), DESK).unwrap();
    let done = convert(folder.path(), &Options::default()).unwrap();
    let (_, text) = done
        .work
        .iter()
        .find(|(path, _)| *path == "desk/shows.json")
        .unwrap();
    let package: Package = serde_json::from_str(text).unwrap();
    let names: Vec<String> = package
        .names
        .iter()
        .map(|n| format!("{} {} is {}: {}", n.kind, n.was, n.is, n.about))
        .collect();
    let relied: Vec<&str> = package.relies_on.iter().map(|o| o.name.as_str()).collect();
    let called: Vec<&str> = package.called_from.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(
        relied,
        [
            "local_loans\\desk::ROOM",
            "local_loans\\desk::$place",
            "local_loans\\desk::__construct",
            "local_loans\\shelf::label",
            "local_loans\\shelf::prefix"
        ]
    );
    assert_eq!(called, ["local_loans\\desk::library"]);
    assert!(
        package.called_from[0]
            .text
            .contains("(new desk('Library'))->shows(1)")
    );
    let said = names.join("\n");
    for name in [
        "text noitems is local_loans.noitems: This course lends nothing yet.",
        "permission local/loans:manage is crate::permissions::MANAGE: Lend things and take them back",
        "setting days is crate::settings::campus::DAYS: Days of a loan: a whole number from 0 to 1000000, 14 by default",
        "setting remind is crate::settings::campus::REMIND",
        "setting secret is nothing: The setting secret is a secret, and settings are not encrypted",
        "event local_loans\\event\\item_lent is crate::events::ITEM_LENT: Thing lent. Its payload has item, account",
        "view items is views/Items.tsx, beside the plugin: The things a course lends. The function answers its data and the client draws it. It \
         shows hasitems [items [name, url, code, visible]]. For example: {",
    ] {
        assert!(said.contains(name), "{name}\n{said}");
    }
    let drawn: Vec<&str> = package
        .declarations
        .iter()
        .filter(|d| d.from.starts_with("views/"))
        .map(|d| d.name.as_str())
        .collect();
    assert_eq!(drawn, ["ItemsData", "ActionsData"]);
}

#[test]
fn a_package_says_how_what_it_names_is_called() {
    let done = convert(&fixture("local_loans"), &Options::default()).unwrap();
    for (path, text) in done.work.iter() {
        let package: Package = serde_json::from_str(text).unwrap();
        let declared = |name: &str| package.declarations.iter().find(|d| d.name == name);
        assert!(
            declared("src/lib.rs").unwrap().text.contains("pub struct Loans"),
            "{path}"
        );
        assert!(declared("src/service/mod.rs").is_some(), "{path}");
        assert!(declared("ScopeId").unwrap().text.contains("from_uuid"), "{path}");
        let helpers = || package.helpers.iter().map(|h| h.signature.as_str());
        assert!(
            helpers().any(|h| h.starts_with("Error: pub fn not_found("))
                && helpers().any(|h| h.starts_with("pub fn classify(")),
            "{path}"
        );
        assert!(package.site.text.contains("with_plugin(&PLUGIN)"), "{path}");
        assert!(
            package
                .site
                .offers
                .iter()
                .any(|h| h.signature.contains("async fn enrol("))
        );
        assert!(
            package
                .site
                .types
                .iter()
                .any(|t| t.text.contains("struct Person"))
        );
        assert_eq!(
            package.may_go,
            package.function.called_by == "other code of the plugin"
        );
    }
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

#[test]
fn a_function_with_nothing_left_to_do_goes_with_what_calls_it() {
    let folder = tempfile::tempdir().unwrap();
    let task = task(folder.path(), "cat ../answer.diff", &["true"]);
    let waits = "     /// The code after another one.\n     pub fn after(code: &str) -> String {\n         let _ = \"}\";\n         waiting(\"cabinet::after\")\n     }\n";
    let gone = waits.replace("\n     ", "\n-    ").replacen("     ", "-    ", 1);
    std::fs::write(folder.path().join("answer.diff"), diff(&gone)).unwrap();
    let path = task.work.join("cabinet/after.json");
    let may_go = |may: bool| {
        let mut package: Package = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        package.may_go = may;
        std::fs::write(&path, serde_json::to_string(&package).unwrap()).unwrap();
    };
    may_go(false);
    assert!(matches!(ended(&task), Outcome::Waiting { .. }));
    assert_eq!(std::fs::read_to_string(task.plugin.join(FILE)).unwrap(), WAITS);
    may_go(true);
    assert_eq!(ended(&task), Outcome::Gone);
    let now = std::fs::read_to_string(task.plugin.join(FILE)).unwrap();
    assert!(!now.contains("fn after") && now.contains("fn last"), "{now}");
    assert_eq!(ended(&task), Outcome::Gone);
}

#[test]
fn a_file_of_the_service_goes_with_its_last_function() {
    let folder = tempfile::tempdir().unwrap();
    let task = task(folder.path(), "cat ../answer.diff", &["true"]);
    let only = "//! The cabinet.\n\nuse crate::support::waiting;\n\nimpl Keys {\n    pub fn after() -> String {\n        \
                waiting(\"cabinet::after\")\n    }\n}\n";
    std::fs::write(task.plugin.join(FILE), only).unwrap();
    let parts = task.plugin.join("src/service/mod.rs");
    std::fs::write(&parts, "//! The service.\n\nmod cabinet;\nmod keys;\n").unwrap();
    let gone = "-    pub fn after() -> String {\n-        waiting(\"cabinet::after\")\n-    }\n";
    let answer = format!("--- a/{FILE}\n+++ b/{FILE}\n@@ -5,5 +5,2 @@\n impl Keys {{\n{gone} }}\n");
    std::fs::write(folder.path().join("answer.diff"), answer).unwrap();
    assert_eq!(ended(&task), Outcome::Gone);
    assert!(!task.plugin.join(FILE).exists());
    let parts = std::fs::read_to_string(parts).unwrap();
    assert_eq!(parts, "//! The service.\n\nmod keys;\n");
    assert_eq!(ended(&task), Outcome::Gone);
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
