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

//! What a conversion says of itself.

use std::path::Path;

use moodle2kampus::conversion::{Conversion, Options, convert};
use moodle2kampus::report::{self, Progress};
use moodle2kampus::write;

use super::support::fixture;

/// An invented plugin, converted.
fn converted(plugin: &Path) -> Conversion {
    let options = Options {
        write: write::Options {
            date: "2026-12-24".to_owned(),
            ..write::Options::default()
        },
        ..Options::default()
    };
    convert(plugin, &options).unwrap()
}

#[test]
fn every_file_has_a_state_and_what_it_became_exists() {
    for plugin in ["local_loans", "block_notice", "mod_checklist"] {
        let done = converted(&fixture(plugin));
        assert_eq!(done.report.files.len(), done.analysis.files.len());
        assert_eq!(
            done.report.estimate.files.values().sum::<usize>(),
            done.report.files.len()
        );
        for file in &done.report.files {
            assert!(!file.about.is_empty(), "{}", file.path);
            for path in &file.into {
                let written = &done.written;
                assert!(
                    written
                        .plugin
                        .get(path)
                        .or_else(|| written.beside.get(path))
                        .is_some(),
                    "{path}"
                );
            }
            if file.state == Progress::Converted {
                assert!(!file.into.is_empty(), "{} became nothing", file.path);
            }
        }
    }
}

#[test]
fn the_estimate_counts_what_is_left() {
    let done = converted(&fixture("local_loans"));
    let estimate = &done.report.estimate;
    assert!(estimate.done > 0 && estimate.done < 100);
    assert!(estimate.hours_from <= estimate.hours_to);
    let minutes: Vec<usize> = estimate.left.iter().map(|p| p.minutes).collect();
    assert!(minutes.is_sorted_by(|a, b| a >= b));
    assert!(estimate.functions_written > 0 && estimate.functions_written < estimate.functions);
}

#[test]
fn what_nobody_knows_of_the_platform_goes_first() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        folder.path().join("version.php"),
        "<?php $plugin->component = 'local_sample'; $plugin->version = 1;",
    )
    .unwrap();
    std::fs::write(
        folder.path().join("lib.php"),
        "<?php function local_sample_x() { require_capability('a', $b); $c = context_course::instance(1); an_unknown_thing(); }",
    )
    .unwrap();
    let done = converted(folder.path());
    let first = &done.report.platform[0];
    assert_eq!(
        (first.source.as_str(), first.state),
        ("an_unknown_thing()", "unknown")
    );
    assert_eq!(first.places, ["lib.php:1"]);
    let said = report::markdown(&done.report);
    assert!(
        said.contains("| `an_unknown_thing()` |  | unknown | `lib.php:1` |"),
        "{said}"
    );
}

#[test]
fn the_texts_of_the_plugin_are_only_text_in_the_page() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        folder.path().join("version.php"),
        "<?php $plugin->component = 'local_sample'; $plugin->version = 1;",
    )
    .unwrap();
    std::fs::create_dir_all(folder.path().join("lang/en")).unwrap();
    std::fs::write(
        folder.path().join("lang/en/local_sample.php"),
        "<?php $string['pluginname'] = 'A </title><script>alert(1)</script> \"sample\"';",
    )
    .unwrap();
    let mut done = converted(folder.path());
    done.report.plugin.summary = "A </title><script>alert(1)</script> \"sample\"".to_owned();
    let page = report::html(&done.report);
    assert!(!page.contains("<script>alert"));
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt; &quot;sample&quot;"));
    assert!(!page.contains("http-equiv=\"refresh\"") && !page.contains("src="));
}

#[test]
fn who_decides_reads_what_is_ready_what_is_lost_and_what_is_left() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        folder.path().join("version.php"),
        "<?php $plugin->component = 'local_sample'; $plugin->version = 1;",
    )
    .unwrap();
    std::fs::write(
        folder.path().join("lib.php"),
        "<?php function local_sample_x() { core_tag_tag::get_item_tags('a', 'b', 1); core_tag_tag::set_item_tags(); }",
    )
    .unwrap();
    let brief = converted(folder.path()).report.brief;
    assert!(brief.verdict.starts_with("The plugin cannot be used yet."));
    assert_eq!(brief.lost, ["Tags"]);
    assert_eq!(brief.developer[0], "1 piece of what the plugin does, to write");
    let whole = converted(&fixture("local_loans")).report;
    assert!(whole.brief.ready[0].starts_with("2 places for its data"));
    let said = report::markdown(&whole);
    let at = |title: &str| said.find(title).unwrap();
    assert!(at("What people lose") < at("## In detail") && at("## In detail") < at("## Files"));
}

#[test]
fn what_is_true_of_several_things_is_told_once() {
    let done = converted(&fixture("local_loans"));
    let told: Vec<_> = done
        .report
        .to_check
        .iter()
        .filter(|n| n.text.starts_with("These have a foreign key now"))
        .collect();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].list.len(), 4);
    assert!(
        told[0].list[0]
            .text
            .starts_with("local_loans_loan.itemid: select t.id")
    );
}

#[test]
fn a_type_no_campus_installs_yet_is_said_first() {
    let options = Options {
        write: write::Options {
            form: write::Form::Installable,
            ..write::Options::default()
        },
        ..Options::default()
    };
    let done = convert(&fixture("mod_checklist"), &options).unwrap();
    let verdict = done.report.brief.verdict;
    assert!(verdict.starts_with("No campus can install it"), "{verdict}");
}
