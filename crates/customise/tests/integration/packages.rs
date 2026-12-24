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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! One test per behaviour of packages, against PostgreSQL: exporting what a scope sets, previewing the
//! differences of an import, applying it in one transaction once, and refusing what does not fit.

use std::collections::BTreeMap;

use kampus_common::ErrorKind;
use kampus_customise::{
    Choice, FieldSpec, FieldType, FieldVisibility, MenuItem, Package, PackageFile, PackageKind, Placement,
    RuleAction, RuleSpec, Wording,
};
use kampus_module::Gender;
use serde_json::json;

use crate::world::{World, world};

/// Every kind.
const ALL: &[PackageKind] = &[
    PackageKind::Terms,
    PackageKind::Flags,
    PackageKind::Fields,
    PackageKind::Layouts,
    PackageKind::Menus,
    PackageKind::Theme,
    PackageKind::Rules,
];

/// Sets one of everything in the category.
async fn customised(w: &World) {
    let c = &w.customise;
    c.rename_term(
        &w.admin,
        "testing.course",
        w.category,
        "es",
        Wording {
            singular: "asignatura",
            plural: "asignaturas",
            gender: Some(Gender::Feminine),
        },
        false,
    )
    .await
    .unwrap();
    c.set_flag(&w.admin, "testing.groups", w.category, false, false)
        .await
        .unwrap();
    c.create_field(
        &w.admin,
        "testing.thing",
        w.category,
        FieldSpec {
            code: "mode".to_owned(),
            name: "Mode".to_owned(),
            field_type: FieldType::Choice,
            required: false,
            visibility: FieldVisibility::Public,
            max_length: None,
            choices: vec![Choice {
                code: "day".to_owned(),
                label: "Day".to_owned(),
            }],
        },
    )
    .await
    .unwrap();
    let clock = Placement {
        widget: "testing.clock".to_owned(),
        x: 0,
        y: 0,
        w: 3,
        h: 2,
        pinned: false,
        locked: false,
        held: false,
        grows: false,
        settings: BTreeMap::new(),
        permission: None,
    };
    c.set_layout(&w.admin, "testing.page", w.category, vec![clock], false)
        .await
        .unwrap();
    let item = MenuItem {
        label: "Home".to_owned(),
        labels: BTreeMap::new(),
        target: "/".to_owned(),
        permission: None,
        children: Vec::new(),
    };
    c.set_menu(&w.admin, "testing.menu", w.category, vec![item], false)
        .await
        .unwrap();
    let tokens = serde_json::from_value(json!({ "primary": "#0f766e", "radius": 12 })).unwrap();
    c.set_theme(&w.admin, w.category, &tokens, false).await.unwrap();
    let rule = RuleSpec {
        name: "Note".to_owned(),
        trigger: "testing.happened".to_owned(),
        conditions: None,
        actions: vec![RuleAction {
            action: "testing.note".to_owned(),
            params: serde_json::from_value(json!({ "tag": "imported" })).unwrap(),
        }],
        enabled: true,
    };
    c.create_rule(&w.admin, w.category, rule).await.unwrap();
}

#[tokio::test]
async fn a_package_exports_what_a_scope_sets_and_imports_once_into_another() {
    let w = world().await;
    let c = &w.customise;
    customised(&w).await;
    let exported = c.export(&w.admin, w.category, ALL).await.unwrap();
    let package = &exported.package;
    assert_eq!(
        (
            package.terms.len(),
            package.flags.len(),
            package.fields.len(),
            package.layouts.len()
        ),
        (1, 1, 1, 1)
    );
    assert_eq!((package.menus.len(), package.rules.len()), (1, 1));
    assert_eq!(package.theme.as_ref().unwrap().tokens["radius"], json!(12));
    assert_eq!(exported.checksum.len(), 64);
    assert_eq!(package.terms[0].gender, Some(Gender::Feminine));
    let only_terms = c
        .export(&w.admin, w.category, &[PackageKind::Terms])
        .await
        .unwrap();
    assert_eq!(only_terms.package.flags.len(), 0);

    let import = c
        .preview_import(&w.admin, w.course, package.clone())
        .await
        .unwrap();
    assert_eq!(import.differences.len(), 7);
    assert!(import.differences.iter().all(|d| d.before.is_none()));
    assert_eq!(import.checksum, exported.checksum);
    let applied = c.apply_import(&w.admin, import.id).await.unwrap();
    assert!(applied.applied_at.is_some());
    let again = c.apply_import(&w.admin, import.id).await.unwrap_err();
    assert_eq!(again.code(), "customise.import_applied");
    let copied = c.export(&w.admin, w.course, ALL).await.unwrap();
    assert_eq!(copied.checksum, exported.checksum, "the course now sets the same");
    let same = c
        .preview_import(&w.admin, w.course, package.clone())
        .await
        .unwrap();
    assert_eq!(same.differences, []);

    let mut changed = package.clone();
    changed.terms[0].plural = "materias".to_owned();
    let diff = c.preview_import(&w.admin, w.course, changed).await.unwrap();
    assert_eq!(diff.differences.len(), 1);
    assert_eq!(diff.differences[0].key, "testing.course/es");
    assert!(diff.differences[0].before.is_some());
    w.drop().await;
}

#[tokio::test]
async fn an_import_that_does_not_fit_the_scope_is_refused_whole() {
    let w = world().await;
    let c = &w.customise;
    let mut package = Package::empty();
    package.terms = serde_json::from_value(json!([
        { "code": "testing.unknown", "language": "en", "singular": "a", "plural": "b" },
        { "code": "testing.course", "language": "en", "singular": "", "plural": "b" }
    ]))
    .unwrap();
    package.layouts = serde_json::from_value(json!([
        { "page_kind": "testing.elsewhere", "placements": [] },
        { "page_kind": "testing.page", "placements": [
            { "widget": "testing.unknown", "x": 0, "y": 0, "w": 3, "h": 2 },
            { "widget": "testing.clock", "x": 0, "y": 2, "w": 90, "h": 2 }
        ] }
    ]))
    .unwrap();
    package.theme = serde_json::from_value(json!({ "tokens": { "primary": "yellow" } })).unwrap();
    package.rules = vec![RuleSpec {
        name: "Bad".to_owned(),
        trigger: "testing.happened".to_owned(),
        conditions: None,
        actions: vec![],
        enabled: true,
    }];
    let refused = c.preview_import(&w.admin, w.course, package).await.unwrap_err();
    assert_eq!(refused.code(), "customise.package_invalid");
    let fields: Vec<&str> = refused.fields().iter().map(|f| f.field.as_str()).collect();
    for expected in [
        "terms[1].singular",
        "layouts[1].placements[1].w",
        "theme.tokens.primary",
        "rules[0].actions",
    ] {
        assert!(fields.contains(&expected), "{expected} in {fields:?}");
    }
    let tokens = serde_json::from_value(json!({ "radius": 4 })).unwrap();
    c.set_theme(&w.admin, w.campus, &tokens, true).await.unwrap();
    let mut themed = Package::empty();
    themed.theme = serde_json::from_value(json!({ "tokens": { "radius": 10 } })).unwrap();
    let locked = c
        .preview_import(&w.admin, w.course, themed.clone())
        .await
        .unwrap_err();
    assert_eq!(locked.fields()[0].rule, "locked_above");
    let denied = c.preview_import(&w.nobody, w.course, themed).await.unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    w.drop().await;
}

#[tokio::test]
async fn what_needs_something_not_installed_is_left_out_and_the_rest_is_imported() {
    let w = world().await;
    let c = &w.customise;
    let widget = |code: &str| json!({ "widget": code, "x": 0, "y": 0, "w": 3, "h": 2 });
    let rule = |name: &str, trigger: &str, action: &str| json!({ "name": name, "trigger": trigger, "actions": [{ "action": action, "params": { "tag": "a" } }], "enabled": true });
    let field = |code: &str, kind: &str, of: &str| json!({ "kind": kind, "code": code, "name": code, "type": of, "required": false, "visibility": "public" });
    let file: PackageFile = serde_json::from_value(json!({
        "format": 1,
        "terms": [
            { "code": "other.word", "language": "en", "singular": "a", "plural": "b" },
            { "code": "testing.course", "language": "en", "singular": "Subject", "plural": "Subjects" }
        ],
        "flags": [{ "code": "other.flag", "enabled": true }],
        "fields": [field("place", "testing.thing", "map"), field("room", "other.thing", "text"), field("note", "testing.thing", "text")],
        "layouts": [
            { "page_kind": "testing.page", "placements": [widget("other.weather"), widget("testing.clock")] },
            { "page_kind": "other.page", "placements": [] }
        ],
        "menus": [{ "kind": "other.menu", "items": [] }],
        "rules": [rule("One", "other.happened", "testing.note"), rule("Two", "testing.happened", "other.act"), rule("Three", "testing.happened", "testing.note")]
    }))
    .unwrap();
    let import = c.preview_import(&w.admin, w.course, file).await.unwrap();
    let left_out: Vec<(&str, &str, bool)> = import
        .not_applicable
        .iter()
        .map(|n| (n.key.as_str(), n.missing.as_str(), n.partial))
        .collect();
    assert_eq!(
        left_out,
        [
            ("testing.thing/place", "map", false),
            ("other.word/en", "other.word", false),
            ("other.flag", "other.flag", false),
            ("other.thing/room", "other.thing", false),
            ("other.page", "other.page", false),
            ("testing.page", "other.weather", true),
            ("other.menu", "other.menu", false),
            ("One", "other.happened", false),
            ("Two", "other.act", false),
        ]
    );
    let taken: Vec<&str> = import.differences.iter().map(|d| d.key.as_str()).collect();
    assert_eq!(
        taken,
        ["testing.course/en", "testing.thing/note", "testing.page", "Three"]
    );
    let applied = c.apply_import(&w.admin, import.id).await.unwrap();
    assert_eq!(
        applied.not_applicable, import.not_applicable,
        "kept with the import"
    );
    let now = c.export(&w.admin, w.course, ALL).await.unwrap().package;
    assert_eq!(now.layouts[0].placements.len(), 1);
    assert_eq!((now.rules.len(), now.fields.len(), now.menus.len()), (1, 1, 0));
    w.drop().await;
}

/// The problems a package is refused with in the course.
async fn refused(w: &World, package: Package) -> Vec<String> {
    let error = w
        .customise
        .preview_import(&w.admin, w.course, package)
        .await
        .unwrap_err();
    assert_eq!(error.code(), "customise.package_invalid");
    error
        .fields()
        .iter()
        .map(|f| format!("{} {}", f.field, f.rule))
        .collect()
}

#[tokio::test]
async fn a_package_holds_each_item_once_and_a_bounded_number_of_them() {
    let w = world().await;
    let mut twice = Package::empty();
    twice.flags = serde_json::from_value(json!([
        { "code": "testing.groups", "enabled": true },
        { "code": "testing.groups", "enabled": false }
    ]))
    .unwrap();
    assert_eq!(refused(&w, twice).await, ["flags[1] unique"]);
    let mut large = Package::empty();
    large.terms = (0..1001)
        .map(|n| {
            serde_json::from_value(json!({
                "code": "testing.course", "language": format!("x-{n}"), "singular": "a", "plural": "b"
            }))
            .unwrap()
        })
        .collect();
    assert_eq!(refused(&w, large).await, ["terms length"]);
    let mut odd = Package::empty();
    odd.terms = serde_json::from_value(json!([
        { "code": "testing.course", "language": "not a tag", "singular": "a", "plural": "b" }
    ]))
    .unwrap();
    assert_eq!(refused(&w, odd).await, ["terms[0].language language"]);
    w.drop().await;
}

#[tokio::test]
async fn a_rule_is_not_imported_over_several_of_the_scope_that_share_its_name() {
    let w = world().await;
    let rule = RuleSpec {
        name: "Same".to_owned(),
        trigger: "testing.happened".to_owned(),
        conditions: None,
        actions: vec![RuleAction {
            action: "testing.note".to_owned(),
            params: serde_json::from_value(json!({ "tag": "a" })).unwrap(),
        }],
        enabled: true,
    };
    for _ in 0..2 {
        w.customise
            .create_rule(&w.admin, w.course, rule.clone())
            .await
            .unwrap();
    }
    let mut package = Package::empty();
    package.rules = vec![rule];
    assert_eq!(refused(&w, package).await, ["rules[0].name ambiguous"]);
    w.drop().await;
}

#[tokio::test]
async fn a_layout_is_imported_as_any_layout_is_stored() {
    let w = world().await;
    let c = &w.customise;
    let mut package = Package::empty();
    package.layouts = serde_json::from_value(json!([{ "page_kind": "testing.page", "placements": [{
        "widget": "testing.note", "x": 0, "y": 5, "w": 3, "h": 2,
        "settings": { "title": "Note", "body": "<p onclick=\"x()\">Hello<script>alert(1)</script></p>" }
    }] }]))
    .unwrap();
    let import = c
        .preview_import(&w.admin, w.course, package.clone())
        .await
        .unwrap();
    c.apply_import(&w.admin, import.id).await.unwrap();
    let stored = c
        .export(&w.admin, w.course, &[PackageKind::Layouts])
        .await
        .unwrap()
        .package;
    let note = &stored.layouts[0].placements[0];
    assert_eq!(
        note.settings["body"],
        json!("<p>Hello</p>"),
        "sanitised as it is stored"
    );
    assert_eq!(note.y, 0, "risen to the top");

    let clock = Placement {
        widget: "testing.clock".to_owned(),
        x: 6,
        y: 0,
        w: 3,
        h: 2,
        pinned: false,
        locked: true,
        held: false,
        grows: false,
        settings: BTreeMap::new(),
        permission: None,
    };
    c.set_layout(&w.admin, "testing.page", w.campus, vec![clock], true)
        .await
        .unwrap();
    assert_eq!(refused(&w, package).await, ["layouts[0] locked_above"]);
    w.drop().await;
}
