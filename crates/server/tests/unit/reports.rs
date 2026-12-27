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

//! Tests of the reports every module declares: their codes, what they are read with and their texts.

use std::collections::{BTreeMap, BTreeSet};

use kampus_module::{Module, ReportDeclaration, ReportFilter, ReportHolds, ReportPlace, ScopeKind};
use kampus_server::wiring::registry::MODULES;

use crate::modules::{folder, languages};

/// Every report, with its module.
fn reports() -> impl Iterator<Item = (&'static Module, &'static ReportDeclaration)> {
    MODULES
        .iter()
        .flat_map(|module| module.reports.iter().map(move |report| (*module, report)))
}

/// The keys of the texts of a report.
fn keys(report: &ReportDeclaration) -> Vec<String> {
    let text = report.text();
    let mut keys = vec![text.clone(), format!("{text}.about")];
    keys.extend(
        report
            .columns
            .iter()
            .map(|column| format!("{text}.{}", column.key)),
    );
    for filter in report.filters {
        if let ReportFilter::Show { values } = filter {
            keys.extend(values.iter().map(|value| format!("{text}.show.{value}")));
        }
    }
    keys
}

#[test]
fn a_report_is_named_after_its_module_and_read_with_a_permission_of_its_place() {
    let permissions: BTreeMap<_, _> = MODULES
        .iter()
        .flat_map(|module| module.permissions)
        .map(|permission| (permission.code, permission.lowest_kind))
        .collect();
    let mut codes = BTreeSet::new();
    for (module, report) in reports() {
        assert_eq!(report.module(), module.name, "{}", report.code);
        assert!(codes.insert(report.code), "{} is declared twice", report.code);
        let lowest = permissions
            .get(report.permission)
            .unwrap_or_else(|| panic!("{} needs {}, which there is not", report.code, report.permission));
        assert!(
            report.place == ReportPlace::Campus || *lowest != ScopeKind::Campus,
            "{} is of courses, and nobody holds {} in one",
            report.code,
            report.permission
        );
    }
    assert!(!codes.is_empty());
}

#[test]
fn a_report_has_columns_and_filters_that_can_be_drawn() {
    for (_, report) in reports() {
        let columns: BTreeSet<_> = report.columns.iter().map(|column| column.key).collect();
        assert_eq!(
            columns.len(),
            report.columns.len(),
            "{} repeats a column",
            report.code
        );
        assert!(!columns.is_empty(), "{} has no column", report.code);
        assert!(
            !columns.contains("about") && !columns.contains("show"),
            "{}: the texts of a report use that key",
            report.code
        );
        let kinds: BTreeSet<_> = report
            .filters
            .iter()
            .map(|filter| serde_json::to_value(filter).unwrap()["kind"].to_string())
            .collect();
        assert_eq!(
            kinds.len(),
            report.filters.len(),
            "{} repeats a filter",
            report.code
        );
        let of_people = report.columns.iter().any(|c| c.holds == ReportHolds::Person);
        assert!(!report.writes_to || of_people, "{} writes to nobody", report.code);
        let of_a_course = report
            .filters
            .iter()
            .any(|filter| matches!(filter, ReportFilter::Group | ReportFilter::Activity { .. }));
        assert!(
            !of_a_course || report.place == ReportPlace::Course,
            "{} has no course to look for a group or an activity in",
            report.code
        );
    }
}

#[test]
fn a_report_is_told_in_each_language_and_its_icon_is_in_the_client() {
    let icons =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/ui/src/icons/symbols.generated.ts");
    let icons = std::fs::read_to_string(icons).unwrap();
    let mut problems = Vec::new();
    for (module, report) in reports() {
        if !icons.contains(&format!("\n  {}: ", report.icon)) {
            problems.push(format!(
                "{} has the icon {}, which there is not",
                report.code, report.icon
            ));
        }
        for language in languages(module) {
            let path = folder(module.name).join(format!("web/strings/{language}.json"));
            let texts: BTreeMap<String, String> =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            for key in keys(report).iter().filter(|key| !texts.contains_key(*key)) {
                problems.push(format!("{key} has no text in {}", path.display()));
            }
            for column in report.columns.iter().filter(|c| c.holds == ReportHolds::Value) {
                let values = format!("{}.{}.", report.text(), column.key);
                if !texts.keys().any(|key| key.starts_with(&values)) {
                    problems.push(format!("{values} has no value in {}", path.display()));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
