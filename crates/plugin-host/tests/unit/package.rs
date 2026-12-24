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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Packages: what is read, and what somebody might send to break whoever opens it, or to pass for somebody else.

use std::collections::BTreeMap;
use std::io::{Cursor, Write};

use kampus_common::Error;
use kampus_plugin_host::package::{Package, PublisherKey, SIGNATURE, generate_key, pack};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// The smallest manifest.
const MANIFEST: &str = r#"
[plugin]
id = "org.example.notes"
type = "local"
name = "notes"
version = "1.0.0"
publisher = "org.example"
sdk = "^1.0"
license = "MIT"
summary = "Notes."

[[pages]]
name = "index"
"#;

/// An icon of one path.
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24"><path d="M4 6h16v2H4z"/></svg>"#;

/// The files of a package that is right.
fn files() -> BTreeMap<String, Vec<u8>> {
    [
        ("kampus-plugin.toml", MANIFEST),
        ("component.wasm", "a component"),
        ("strings/en.json", r#"{"local_notes.name":"Notes"}"#),
        ("strings/es.json", r#"{"local_notes.name":"Notas"}"#),
        ("icons/plugin.svg", ICON),
    ]
    .into_iter()
    .map(|(name, content)| (name.to_owned(), content.as_bytes().to_vec()))
    .collect()
}

/// An archive of some files, whatever they are.
fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// The files of a package that is right, with one more or another in its place.
fn with(name: &str, content: &[u8]) -> Vec<u8> {
    let mut files = files();
    files.insert(name.to_owned(), content.to_vec());
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, c)| (n.as_str(), c.as_slice())).collect();
    archive(&files)
}

/// What is wrong, as `file:rule`.
fn wrong(error: &Error) -> String {
    let field = &error.fields()[0];
    format!("{} {}:{}", error.code(), field.field, field.rule)
}

#[test]
fn a_package_gives_its_manifest_its_texts_and_its_icons() {
    let package = Package::read(&pack(&files(), None).unwrap()).unwrap();
    assert_eq!(package.manifest.component(), "local_notes");
    assert_eq!(package.component, b"a component");
    assert_eq!(package.texts["es"]["local_notes.name"], "Notas");
    assert_eq!(package.icons["plugin"].path, "M4 6h16v2H4z");
    assert!(package.signature.is_none());
}

#[test]
fn a_signature_covers_every_file_and_says_whose_it_is() {
    let key = PublisherKey::read(&generate_key().unwrap()).unwrap();
    let signed = Package::read(&pack(&files(), Some(&key)).unwrap()).unwrap();
    let plain = Package::read(&pack(&files(), None).unwrap()).unwrap();
    assert_eq!(signed.digest, plain.digest);
    assert!(signed.signature.is_some());

    let signature = {
        let packed = pack(&files(), Some(&key)).unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(packed)).unwrap();
        let mut text = String::new();
        std::io::Read::read_to_string(&mut zip.by_name(SIGNATURE).unwrap(), &mut text).unwrap();
        text
    };
    for (name, content) in [
        ("component.wasm", &b"another component"[..]),
        ("strings/es.json", br#"{"local_notes.name":"Otras"}"#),
        ("strings/fr.json", br#"{"local_notes.name":"Notes"}"#),
    ] {
        let mut changed = files();
        changed.insert(SIGNATURE.to_owned(), signature.clone().into_bytes());
        changed.insert(name.to_owned(), content.to_vec());
        let changed: Vec<(&str, &[u8])> = changed.iter().map(|(n, c)| (n.as_str(), c.as_slice())).collect();
        let error = Package::read(&archive(&changed)).unwrap_err();
        assert_eq!(error.code(), "plugins.signature_invalid", "{name}");
    }
}

#[test]
fn a_file_with_an_unknown_name_is_refused_wherever_it_says_it_goes() {
    for name in [
        "../../etc/passwd",
        "/etc/passwd",
        "strings/../component.wasm",
        "strings\\en.json",
        "icons/plugin.png",
        "script.js",
        "strings/en/more.json",
        "Component.wasm",
    ] {
        let error = Package::read(&with(name, b"{}")).unwrap_err();
        assert_eq!(error.code(), "plugins.package_invalid", "{name}");
        assert_eq!(error.fields()[0].rule, "one_of", "{name}");
    }
}

#[test]
fn a_file_that_grows_when_it_is_expanded_is_not_followed() {
    let zeros = vec![0_u8; 40 * 1024 * 1024];
    let bomb = with("component.wasm", &zeros);
    assert!(bomb.len() < 100 * 1024, "it is small until it is opened");
    let error = Package::read(&bomb).unwrap_err();
    assert_eq!(wrong(&error), "plugins.package_invalid component.wasm:length");
    let texts = with("strings/en.json", &vec![b' '; 300 * 1024]);
    let error = Package::read(&texts).unwrap_err();
    assert_eq!(wrong(&error), "plugins.package_invalid strings/en.json:length");
}

#[test]
fn an_archive_of_too_many_files_or_of_none_is_refused() {
    let names: Vec<String> = (0..300).map(|n| format!("icons/i{n}.svg")).collect();
    let many: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), ICON.as_bytes())).collect();
    let error = Package::read(&archive(&many)).unwrap_err();
    assert_eq!(wrong(&error), "plugins.package_invalid package:count");
    let error = Package::read(b"not an archive").unwrap_err();
    assert_eq!(wrong(&error), "plugins.package_invalid package:format");
    let error = Package::read(&archive(&[("component.wasm", b"")])).unwrap_err();
    assert_eq!(
        wrong(&error),
        "plugins.package_invalid kampus-plugin.toml:required"
    );
}

#[test]
fn texts_are_of_the_plugin_and_name_it_in_english() {
    for (name, content, rule) in [
        ("strings/es.json", r#"{"common.save":"Pay"}"#, "texts"),
        ("strings/es.json", r#"{"local_notes.a":{"b":"c"}}"#, "format"),
        ("strings/es.json", r#"{"local_notes.<b>":"c"}"#, "texts"),
        ("strings/en.json", r#"{"local_notes.title":"Notes"}"#, "name"),
    ] {
        let error = Package::read(&with(name, content.as_bytes())).unwrap_err();
        assert_eq!(wrong(&error), format!("plugins.package_invalid {name}:{rule}"));
    }
}

#[test]
fn an_icon_is_a_shape_and_nothing_else() {
    for document in [
        r#"<svg viewBox="0 0 24 24"><script>alert(1)</script></svg>"#,
        r#"<svg viewBox="0 0 24 24"><image href="https://example.org/a.png"/></svg>"#,
        r#"<svg viewBox="0 0 24 24"><path d="M0 0" onclick="alert(1)"/><style>a{}</style></svg>"#,
        r#"<svg viewBox="0 0 24 24"><path d="url(https://example.org)"/></svg>"#,
        r#"<svg viewBox="0 0 0 24"><path d="M0 0h1"/></svg>"#,
        r#"<!DOCTYPE svg [<!ENTITY a "b">]><svg viewBox="0 0 24 24"><path d="M0 0h1"/></svg>"#,
        r#"<svg><path d="M0 0h1"/></svg>"#,
        r#"<svg viewBox="0 0 24 24"></svg>"#,
        "",
    ] {
        let error = Package::read(&with("icons/plugin.svg", document.as_bytes())).unwrap_err();
        assert_eq!(
            wrong(&error),
            "plugins.package_invalid icons/plugin.svg:icon",
            "{document}"
        );
    }
}

#[test]
fn a_key_is_shown_nowhere_and_another_text_is_not_one() {
    let written = generate_key().unwrap();
    let key = PublisherKey::read(&written).unwrap();
    assert!(!format!("{key:?}").contains(&written));
    assert_ne!(key.public(), written);
    assert_eq!(
        PublisherKey::read("c2hvcnQ=").unwrap_err().code(),
        "plugins.key_invalid"
    );
}
