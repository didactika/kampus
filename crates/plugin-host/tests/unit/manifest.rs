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

//! The manifest: what is right, and each thing that is not.

use kampus_db::ModuleSteps;
use kampus_plugin_host::Manifest;
use kampus_plugin_host::schema::steps;

/// A manifest with a bit of everything.
const WHOLE: &str = r#"
[plugin]
id = "org.example.register"
type = "local"
name = "register"
version = "1.2.0-beta.1"
publisher = "org.example"
sdk = ">=1.0, <2"
license = "AGPL-3.0-or-later"
summary = "A register of attendance."
homepage = "https://example.org/register"

[capabilities]
storage = "Keeps who attended."
events = "Tells the campus when a register is closed."
jobs = "Closes the registers each night."
listen = "Forgets the registers of a course that is deleted."
"read:courses" = "Shows the name of the course."
"http:api.example.org" = "Sends the register to the office."

[[permissions]]
name = "register.view"
kind = "read"
risks = ["personal_data"]
lowest = "course"
roles = ["teacher"]

[[settings]]
name = "days"
type = "integer"
min = 1
max = 30
default = 7
levels = ["campus", "course"]
permission = "register.view"

[[settings]]
name = "mode"
type = "choice"
options = ["open", "closed"]
default = "open"

[[events]]
name = "register_closed"
summary = "A register was closed."
fields = ["course", "by"]
personal = ["by"]
audited = true

[[listeners]]
event = "courses.course_deleted"

[[jobs]]
name = "close"
summary = "Closes the registers."
schedule = "0 3 * * *"

[[pages]]
name = "index"
permission = "register.view"

[[migrations]]
name = "registers"
[[migrations.tables]]
name = "register"
key = ["id"]
indexes = [["course", "day"]]
columns = [
    { name = "id", type = "uuid" },
    { name = "course", type = "course" },
    { name = "day", type = "date" },
    { name = "closed_by", type = "account", optional = true },
    { name = "note", type = "text", max = 2000, optional = true },
]

[[migrations]]
name = "entries"
[[migrations.tables]]
name = "entry"
key = ["register", "person"]
columns = [
    { name = "register", type = "uuid", references = "register" },
    { name = "person", type = "account" },
    { name = "mark", type = "text", max = 1, options = ["P", "A"] },
]
"#;

/// What is wrong with the manifest once some text of it is another.
fn problems(change: (&str, &str)) -> Vec<(String, String)> {
    assert!(WHOLE.contains(change.0), "{}", change.0);
    match Manifest::parse(&WHOLE.replacen(change.0, change.1, 1)) {
        Ok(_) => Vec::new(),
        Err(error) => {
            assert_eq!(error.code(), "plugins.manifest_invalid");
            error
                .fields()
                .iter()
                .map(|f| (f.field.clone(), f.rule.clone()))
                .collect()
        }
    }
}

#[test]
fn a_whole_manifest_is_read() {
    let manifest = Manifest::parse(WHOLE).unwrap();
    assert_eq!(manifest.component(), "local_register");
    assert_eq!(manifest.requested().len(), 6);
    let schema = manifest.schema();
    assert_eq!(schema.tables.len(), 2);
    let personal: Vec<&str> = schema.personal().iter().map(|(_, c)| c.name.as_str()).collect();
    assert_eq!(personal, ["person", "closed_by"]);
}

#[test]
fn its_tables_keep_the_conventions_of_the_campus() {
    let steps = steps(&Manifest::parse(WHOLE).unwrap().migrations);
    let module = ModuleSteps {
        module: "local_register",
        steps: Box::leak(steps.into_boxed_slice()),
    };
    let found: Vec<_> = kampus_db::lint::lint(&[module], "0.1.0")
        .into_iter()
        .filter(|f| !f.detail.ends_with("a module that is not earlier"))
        .collect();
    assert_eq!(found, Vec::new());
}

#[test]
#[allow(clippy::too_many_lines, reason = "one line for each thing that may be wrong")]
fn everything_that_is_not_right_is_named() {
    for (change, field, rule) in [
        (
            (r#"id = "org.example.register""#, r#"id = "register""#),
            "plugin.id",
            "reverse_domain",
        ),
        (
            (r#"name = "register""#, r#"name = "Register""#),
            "plugin.name",
            "name",
        ),
        (
            (r#"name = "register""#, r#"name = "a\"; drop schema x""#),
            "plugin.name",
            "name",
        ),
        (
            (r#"version = "1.2.0-beta.1""#, r#"version = "1.2""#),
            "plugin.version",
            "version",
        ),
        (
            (r#"sdk = ">=1.0, <2""#, r#"sdk = "new""#),
            "plugin.sdk",
            "version_range",
        ),
        (
            (r#"type = "local""#, r#"type = "theme""#),
            "plugin.type",
            "supported",
        ),
        (
            ("https://example.org/register", "javascript:x"),
            "plugin.homepage",
            "url",
        ),
        (
            ("http:api.example.org", "http:10.0.0.1"),
            "capabilities.http:10.0.0.1",
            "host",
        ),
        (
            (r#"storage = "Keeps who attended.""#, r#"storage = " ""#),
            "capabilities.storage",
            "reason",
        ),
        (
            (r#"storage = "Keeps who attended.""#, ""),
            "capabilities.storage",
            "required",
        ),
        (
            (
                r#"listen = "Forgets the registers of a course that is deleted.""#,
                "",
            ),
            "capabilities.listen",
            "required",
        ),
        (("courses.course_deleted", "events.any"), "listeners[0]", "name"),
        (("default = 7", "default = 70"), "settings[0].default", "kind"),
        (
            (r#"permission = "register.view""#, r#"permission = "other""#),
            "settings[0].permission",
            "one_of",
        ),
        (
            (r#"personal = ["by"]"#, r#"personal = ["who"]"#),
            "events[0].personal",
            "one_of",
        ),
        (
            (r#"schedule = "0 3 * * *""#, r#"schedule = "* * * * *""#),
            "jobs[0].schedule",
            "schedule",
        ),
        (
            (r#"schedule = "0 3 * * *""#, r#"schedule = "*/1 * * * *""#),
            "jobs[0].schedule",
            "schedule",
        ),
        (
            (r#"name = "entry""#, r#"name = "register""#),
            "migrations[1].register",
            "unique",
        ),
        (
            (r#"references = "register""#, r#"references = "other""#),
            "migrations[1].entry.register",
            "reference",
        ),
        (
            (r#"key = ["register", "person"]"#, r#"key = ["who"]"#),
            "migrations[1].entry.key",
            "column",
        ),
        (
            (r#"options = ["P", "A"]"#, r#"options = ["PP"]"#),
            "migrations[1].entry.mark",
            "options",
        ),
        (("max = 2000", "max = 0"), "migrations[0].register.note", "range"),
    ] {
        let found = problems(change);
        assert!(
            found.contains(&(field.to_owned(), rule.to_owned())),
            "{change:?}: {found:?}"
        );
    }
}

#[test]
fn what_is_not_known_or_not_of_the_type_is_refused() {
    let file = |rule: &str| vec![("kampus-plugin.toml".to_owned(), rule.to_owned())];
    assert_eq!(
        problems(("[capabilities]", "[powers]\nall = true\n[capabilities]")),
        file("format")
    );
    assert_eq!(
        problems((r#"type = "local""#, r#"type = "kernel""#)),
        file("format")
    );
    let widget =
        "[widget]\nsizes = [{ page = \"dashboard\", min = [1, 1], default = [1, 1], max = [1, 1] }]\n";
    let found = problems(("[capabilities]", &format!("{widget}[capabilities]")));
    assert_eq!(found, [("widget".to_owned(), "plugin_type".to_owned())]);
    let found = problems((r#"type = "local""#, r#"type = "widget""#));
    let rules: Vec<&str> = found.iter().map(|(field, _)| field.as_str()).collect();
    assert_eq!(rules, ["widget", "pages"]);
    let sized = |size: &str, setting: &str| {
        let widget = format!(
            "[widget]\nsizes = [{{ page = \"dashboard\", min = [2, 2], default = [2, 2], {size} }}]\n\
             settings = [{{ name = \"shown\", type = \"boolean\"{setting} }}]\n"
        );
        problems(("[capabilities]", &format!("{widget}[capabilities]")))
            .into_iter()
            .map(|(field, _)| field)
            .filter(|field| field.starts_with("widget."))
            .collect::<Vec<_>>()
    };
    let growing = sized("max = [4, 2], resize = \"horizontal\", grows = true", "");
    assert_eq!(growing, [""; 0]);
    for wrong in [
        "max = [13, 2], resize = \"horizontal\"",
        "max = [4, 25], resize = \"both\"",
        "max = [4, 4]",
        "max = [4, 4], resize = \"both\", grows = true",
    ] {
        assert_eq!(sized(wrong, ""), ["widget.sizes[0]"], "{wrong}");
    }
    assert_eq!(sized("max = [2, 2]", ", required = true"), ["widget.settings[0]"]);
    assert_eq!(
        Manifest::parse(&"#".repeat(300_000)).unwrap_err().fields()[0].rule,
        "length"
    );
}
