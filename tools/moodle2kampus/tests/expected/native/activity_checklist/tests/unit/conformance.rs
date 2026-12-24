// This file is part of activity_checklist, a plugin of Kampus.
//
// Converted from mod_checklist 2026010100 with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The plugin keeps the rules of its type and those of every schema.

#[test]
fn the_plugin_keeps_the_rules_of_its_type() {
    let problems = kampus_activity::conformance::problems(&kampus_activity_checklist::MODULE);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn its_tables_keep_the_rules_of_every_schema() {
    let schemas = [
        kampus_activities::MODULE.schema(),
        kampus_courses::MODULE.schema(),
        kampus_identity::MODULE.schema(),
        kampus_activity_checklist::MODULE.schema(),
    ];
    let findings: Vec<String> = kampus_db::lint::lint(&schemas, "0.1.0")
        .iter()
        .filter(|f| f.module == kampus_activity_checklist::module::NAME)
        .map(ToString::to_string)
        .collect();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}
