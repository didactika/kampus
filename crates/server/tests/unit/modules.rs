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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Tests of `kampus-server`: wiring modules.

use kampus_server::wiring::modules::{OLDEST_SUPPORTED, SCHEMAS};

#[test]
fn the_schema_of_every_module_passes_the_linter() {
    let mut modules = vec![kampus_db::OWN_STEPS];
    modules.extend_from_slice(&SCHEMAS);
    let findings = kampus_db::lint::lint(&modules, OLDEST_SUPPORTED);
    assert!(
        findings.is_empty(),
        "{}",
        findings
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn every_widget_declares_sizes_that_fit_the_pages_it_goes_on() {
    use kampus_server::wiring::registry::MODULES;
    let pages: Vec<_> = MODULES.iter().flat_map(|m| m.page_kinds.iter()).collect();
    let mut problems = Vec::new();
    for widget in MODULES.iter().flat_map(|m| m.widgets.iter()) {
        if widget.sizes.is_empty() {
            problems.push(format!("{} declares no size, so it goes on no page", widget.code));
        }
        for size in widget.sizes {
            match pages.iter().find(|p| p.code == size.page_kind) {
                None => problems.push(format!(
                    "{} has a size for {}, which no module declares",
                    widget.code, size.page_kind
                )),
                Some(page) => {
                    if let Some(problem) = size.problem(page.grid) {
                        problems.push(format!("{} on {}: {problem}", widget.code, size.page_kind));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_module_keeps_the_rules_of_its_type() {
    use kampus_server::wiring::components::conformance;
    use kampus_server::wiring::registry::MODULES;
    let problems: Vec<String> = MODULES.iter().flat_map(|m| conformance(m)).collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(
        MODULES.iter().any(|m| m.name == "outline_sections"),
        "the standard outline is installed"
    );
}

#[test]
fn a_module_that_offers_what_another_type_shows_is_refused() {
    use kampus_module::Module;
    use kampus_server::wiring::components::conformance;
    use kampus_server::wiring::registry::MODULES;
    let widget = MODULES.iter().find(|m| m.name == "widget_text").unwrap();
    for name in [
        "courses",
        "widget_other",
        "outline_text",
        "activity_text",
        "local_text",
    ] {
        let module = Module { name, ..**widget };
        assert!(!conformance(&module).is_empty(), "{name}");
    }
}

#[test]
fn every_file_area_says_which_column_of_its_module_owns_its_files() {
    use kampus_db::schema::{Change, ForeignKey};
    use kampus_server::wiring::registry::MODULES;
    let references = |key: &ForeignKey, column: &str| {
        key.columns == [column] && key.module == Some("files") && key.table == "file"
    };
    for module in MODULES {
        for area in module.file_areas {
            let owner = area
                .owner
                .unwrap_or_else(|| panic!("{} says no owner", area.code));
            let linked = module
                .steps
                .iter()
                .flat_map(|s| s.changes)
                .any(|change| match change {
                    Change::CreateTable(table) => {
                        table.name == owner.table
                            && table.foreign_keys.iter().any(|k| references(k, owner.column))
                    }
                    Change::AddForeignKey { table, foreign_key } => {
                        *table == owner.table && references(foreign_key, owner.column)
                    }
                    _ => false,
                });
            assert!(
                linked,
                "{}: {}.{} references no file",
                area.code, owner.table, owner.column
            );
        }
    }
}

/// The columns of a module that hold the id of an account: those that reference an account or a principal, and those
/// that reference nothing, which outlive what they name.
fn account_columns(module: &kampus_module::Module) -> Vec<String> {
    use kampus_db::schema::{Change, ForeignKey, Type};
    let person = |key: &ForeignKey| {
        matches!(
            (key.module.unwrap_or(module.name), key.table),
            ("identity", "account") | ("access", "principal")
        )
    };
    let named = |table: &str, column: &str| format!("{}.{table}.{column}", module.name);
    let mut found = Vec::new();
    for change in module.steps.iter().flat_map(|s| s.changes) {
        match change {
            Change::CreateTable(table) => {
                let referencing =
                    |column: &str| table.foreign_keys.iter().find(|k| k.columns.contains(&column));
                for column in table.columns {
                    let holds = match referencing(column.name) {
                        Some(key) => person(key),
                        None => matches!(column.ty, Type::Uuid) && column.name != "id",
                    };
                    if holds {
                        found.push(named(table.name, column.name));
                    }
                }
            }
            Change::AddColumn { table, column } if matches!(column.ty, Type::Uuid) => {
                let referencing = module.steps.iter().flat_map(|s| s.changes).any(|change| {
                    matches!(change, Change::AddForeignKey { table: of, foreign_key }
                        if of == table && foreign_key.columns.contains(&column.name))
                });
                if !referencing {
                    found.push(named(table, column.name));
                }
            }
            Change::AddForeignKey { table, foreign_key } if person(foreign_key) => {
                found.extend(foreign_key.columns.iter().map(|c| named(table, c)));
            }
            _ => {}
        }
    }
    found
}

#[test]
fn every_module_that_keeps_the_id_of_an_account_declares_its_personal_data() {
    use kampus_server::wiring::registry::MODULES;
    for module in MODULES {
        let columns = account_columns(module);
        assert!(
            columns.is_empty() || !module.privacy_handlers.is_empty(),
            "{} keeps the ids of accounts and declares no privacy handler: {columns:?}",
            module.name
        );
    }
}

/// The folder of a module, or of a plugin inside the crate of its type.
pub(crate) fn folder(name: &str) -> std::path::PathBuf {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    match name.split_once('_') {
        Some((kind, plugin)) if crates.join(kind).join("plugins").is_dir() => {
            crates.join(kind).join("plugins").join(plugin)
        }
        _ => crates.join(name),
    }
}

/// The languages a component is told in: every one of the platform, or English at least for a plugin of others.
pub(crate) fn languages(module: &kampus_module::Module) -> &'static [&'static str] {
    if kampus_server::wiring::registry::EXTERNAL.contains(&module.manifest.package) {
        &["en"]
    } else {
        &["en", "es"]
    }
}

#[test]
fn every_data_category_is_named_after_its_module_and_told_in_each_language() {
    use kampus_server::wiring::registry::MODULES;
    let mut problems = Vec::new();
    for module in MODULES {
        for handler in module.privacy_handlers {
            if !handler.code.starts_with(&format!("{}.", module.name)) {
                problems.push(format!("{} is not named after {}", handler.code, module.name));
            }
            for language in languages(module) {
                let path = folder(module.name).join(format!("web/strings/{language}.json"));
                let texts: std::collections::BTreeMap<String, String> =
                    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|_| "{}".to_owned()))
                        .unwrap();
                if !texts.contains_key(&format!("{}.data", handler.code)) {
                    problems.push(format!("{} has no text in {}", handler.code, path.display()));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_event_and_every_job_is_told_in_each_language() {
    use kampus_server::wiring::registry::MODULES;
    let mut problems = Vec::new();
    for module in MODULES {
        let keys: Vec<String> = module
            .events
            .iter()
            .map(|e| format!("{}.event", e.code))
            .chain(module.jobs.iter().map(|j| format!("{}.job", j.code)))
            .collect();
        for language in languages(module) {
            let path = folder(module.name).join(format!("web/strings/{language}.json"));
            let texts: std::collections::BTreeMap<String, String> =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|_| "{}".to_owned()))
                    .unwrap();
            for key in keys.iter().filter(|key| !texts.contains_key(*key)) {
                problems.push(format!("{key} has no text in {}", path.display()));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_word_a_campus_renames_is_in_the_texts_of_its_module_as_it_is_declared() {
    use kampus_server::wiring::registry::MODULES;
    let mut problems = Vec::new();
    for module in MODULES {
        for (term, forms) in module
            .terms
            .iter()
            .flat_map(|term| term.forms.iter().map(move |forms| (term, forms)))
        {
            let path = folder(module.name).join(format!("web/strings/{}.json", forms.language));
            let texts: std::collections::BTreeMap<String, String> =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|_| "{}".to_owned()))
                    .unwrap();
            let told = |part: &str| {
                texts
                    .get(&format!("{}.term.{part}", term.code))
                    .map(String::as_str)
            };
            let expected = [
                ("one", Some(forms.singular)),
                ("many", Some(forms.plural)),
                ("gender", forms.gender.map(kampus_module::Gender::as_str)),
            ];
            for (part, word) in expected.into_iter().filter(|(part, word)| told(part) != *word) {
                problems.push(format!(
                    "{}.term.{part} is {:?} in {}, and {word:?} in its declaration",
                    term.code,
                    told(part),
                    path.display()
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
