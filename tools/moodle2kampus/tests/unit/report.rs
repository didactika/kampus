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
    assert_eq!(estimate.functions_written, 0);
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
