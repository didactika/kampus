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

//! How the code of a plugin is read.

use moodle2kampus::php::{ClassKind, ExprKind, PhpFile, StmtKind, Visibility, expressions, parse, unparse};

/// Reads some code.
fn read(code: &str) -> PhpFile {
    let file = parse(&format!("<?php\n{code}"));
    assert_eq!(file.broken_lines, Vec::<usize>::new(), "{code}");
    file
}

/// The only expression of some code, written again.
fn again(code: &str) -> String {
    let file = read(code);
    match file.statements.first().map(|s| &s.kind) {
        Some(StmtKind::Expr(expression) | StmtKind::Return(Some(expression))) => unparse(expression),
        other => panic!("{code}: {other:?}"),
    }
}

#[test]
fn the_names_of_the_classes_are_whole() {
    let file = read(
        "namespace local_sample\\task;
        use core\\task\\scheduled_task;
        use local_sample\\{helper, other as another};
        class send extends scheduled_task implements \\Countable {
            public function execute() { helper::go(); another::stop(); nearby::see(); self::own(); }
        }",
    );
    let class = &file.classes[0];
    assert_eq!(class.full_name, "local_sample\\task\\send");
    assert_eq!(class.extends.as_deref(), Some("core\\task\\scheduled_task"));
    assert_eq!(class.implements, ["Countable"]);
    let mut called = Vec::new();
    expressions(class.methods[0].body.as_ref().unwrap(), &mut |e| {
        if let ExprKind::StaticCall(class, ..) = &e.kind {
            called.push(class.clone());
        }
    });
    assert_eq!(
        called,
        [
            "local_sample\\helper",
            "local_sample\\other",
            "local_sample\\task\\nearby",
            "self"
        ]
    );
}

#[test]
fn a_function_keeps_its_signature_and_its_documentation() {
    let file = read(
        "/**
         * Adds a thing.
         *
         * @param int $id Which one.
         * @param string ...$rest The rest.
         * @return bool Whether it could.
         */
        function local_sample_add(int $id, ?string $name = null, &$out, string ...$rest): bool { return true; }",
    );
    let function = &file.functions[0];
    let names: Vec<_> = function.parameters.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["id", "name", "out", "rest"]);
    assert_eq!(function.parameters[1].ty.as_deref(), Some("?string"));
    assert!(function.parameters[1].default.is_some());
    assert!(function.parameters[2].by_reference);
    assert!(function.parameters[3].variadic);
    assert_eq!(function.returns.as_deref(), Some("bool"));
    let doc = function.doc.as_ref().unwrap();
    assert_eq!(doc.summary, "Adds a thing.");
    assert_eq!(doc.parameter("id").unwrap().2, "Which one.");
    assert_eq!(doc.returns.as_ref().unwrap().1, "Whether it could.");
    assert_eq!(function.span.line, 9);
}

#[test]
fn a_class_keeps_its_members() {
    let file = read(
        "abstract class shape {
            use drawn;
            const SIDES = 4;
            /** @var string Its name. */
            private string $name = 'square';
            protected static $count;
            public function __construct(private int $size) {}
            abstract protected function area(): int;
            public static function make() { return new self(1); }
        }
        interface sized extends \\Countable {}
        trait drawn {}
        enum side: string { case Left = 'l'; case Right = 'r'; }",
    );
    let shape = &file.classes[0];
    assert!(shape.is_abstract);
    assert_eq!(shape.traits, ["drawn"]);
    assert_eq!(shape.constants[0].name, "SIDES");
    let properties: Vec<_> = shape
        .properties
        .iter()
        .map(|p| (p.name.as_str(), p.visibility, p.is_static))
        .collect();
    assert_eq!(
        properties,
        [
            ("name", Visibility::Private, false),
            ("count", Visibility::Protected, true),
            ("size", Visibility::Private, false),
        ]
    );
    assert!(shape.methods[1].is_abstract && shape.methods[1].body.is_none());
    assert!(shape.methods[2].is_static);
    let kinds: Vec<_> = file.classes.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        [
            ClassKind::Class,
            ClassKind::Interface,
            ClassKind::Trait,
            ClassKind::Enum
        ]
    );
    assert_eq!(file.classes[1].implements, ["Countable"]);
    assert_eq!(file.classes[3].constants.len(), 2);
}

#[test]
fn the_methods_of_a_class_without_a_name_are_read() {
    let file = read("$x = new class extends base { public function go() { inner_call(); } };");
    let mut calls = Vec::new();
    expressions(&file.statements, &mut |e| {
        if let ExprKind::Call(name, _) = &e.kind {
            calls.push(name.clone());
        }
    });
    assert_eq!(calls, ["inner_call"]);
}

#[test]
fn expressions_are_read_whole() {
    for (code, written) in [
        ("return $a->b['c'] ?? null;", "$a->b['c'] ?? null"),
        ("$a .= \"x {$b->c} $d\";", "$a .= \"x {$b->c} {$d}\""),
        ("return !$a && ($b or $c);", "!$a && $b || $c"),
        ("return -1;", "-1"),
        ("return 0x1F;", "31"),
        ("return [1, 'k' => 2, ...$rest];", "[1, 'k' => 2, $rest]"),
        ("return $x ? 1 : 2;", "$x ? 1 : 2"),
        ("return (integer) $x;", "(int) $x"),
        ("return array(1, 2);", "[1, 2]"),
        ("throw new \\Exception('no');", "throw new Exception('no')"),
        ("return $obj?->go(1);", "$obj->go(1)"),
        ("$i++;", "$i++"),
    ] {
        assert_eq!(again(code), written, "{code}");
    }
}

#[test]
fn a_chain_of_conditions_is_one_choice() {
    let file = read("if ($a) { one(); } else if ($b) { two(); } elseif ($c) { three(); } else { four(); }");
    let Some(StmtKind::If(choice)) = file.statements.first().map(|s| &s.kind) else {
        panic!("{:?}", file.statements);
    };
    assert_eq!(choice.branches.len(), 3);
    assert!(choice.otherwise.is_some());
}

#[test]
fn a_broken_file_is_read_as_far_as_it_can_be() {
    let file =
        parse("<?php\nfunction good() { return 1; }\nfunction bad( { ;\nfunction last() { return 2; }\n");
    assert_ne!(file.broken_lines, [] as [usize; 0]);
    assert!(file.functions.iter().any(|f| f.name == "good"));
}

#[test]
fn code_that_nests_without_end_does_not_stop_the_analysis() {
    let deep = format!("<?php\n$x = {}1{};", "(".repeat(5_000), ")".repeat(5_000));
    let _ = parse(&deep);
    let _ = parse(&format!("<?php\n{}", "if ($a) { ".repeat(3_000)));
}
