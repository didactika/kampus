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

//! How the fixed values of a declaration are worked out.

use moodle2kampus::php::{Resolver, Value, parse};

/// What a file leaves in its variables.
fn follow(code: &str) -> Resolver {
    let mut resolver = Resolver::default();
    resolver
        .constants
        .insert("RISK_ONE".to_owned(), Value::Text("one".to_owned()));
    resolver
        .constants
        .insert("RISK_TWO".to_owned(), Value::Text("two".to_owned()));
    resolver.follow(&parse(&format!("<?php\n{code}")).statements);
    resolver
}

#[test]
fn a_declaration_is_read_without_running_it() {
    let values = follow(
        "$base = 'local'; $list = ['a' => ['n' => 60 * 24, 'risk' => RISK_ONE | RISK_TWO]];
        $list['b'] = ['name' => $base . '_x', 'when' => time()];",
    );
    let list = &values.variables["list"];
    assert_eq!(list.get("a").unwrap().get("n"), Some(&Value::Int(1440)));
    assert_eq!(
        list.get("a").unwrap().get("risk").unwrap().text(),
        Some("one|two")
    );
    assert_eq!(
        list.get("b").unwrap().get("name").unwrap().text(),
        Some("local_x")
    );
    assert_eq!(
        list.get("b").unwrap().get("when"),
        Some(&Value::Code("time()".to_owned()))
    );
}

#[test]
fn the_elements_without_a_key_have_their_position() {
    let values = follow("$x = ['a', 'k' => 'b', 5 => 'c', 'd']; $x[] = 'e';");
    let keys: Vec<_> = values.variables["x"]
        .items()
        .iter()
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(keys, ["0", "k", "5", "6", "4"]);
}

#[test]
fn what_an_object_is_given_is_kept() {
    let values = follow("$plugin->version = 2026010100; define('LOCAL_X', 3); $y = LOCAL_X;");
    assert_eq!(values.variables["plugin->version"].int(), Some(2_026_010_100));
    assert_eq!(values.variables["y"], Value::Int(3));
}

#[test]
fn what_counts_as_true_is_what_php_says() {
    for (code, truthy) in [
        ("0", false),
        ("'0'", false),
        ("''", false),
        ("[]", false),
        ("null", false),
        ("0.0", false),
        ("'a'", true),
        ("1", true),
        ("[0]", true),
    ] {
        assert_eq!(
            follow(&format!("$x = {code};")).variables["x"].truthy(),
            truthy,
            "{code}"
        );
    }
}
