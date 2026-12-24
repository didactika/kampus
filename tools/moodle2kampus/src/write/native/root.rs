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

//! What every crate of a plugin has: its packages, its version, its descriptor, its service and the test of its type.

use std::collections::BTreeSet;

use super::Crate;
use super::service::parts;
use crate::model::{Model, Shape, name};
use crate::write::text::{doc, quoted};
use crate::write::{Options, notice};

/// The versions of Kampus a converted plugin works with.
const KAMPUS: &str = ">=0.1.0, <0.2.0";

/// Writes the files.
pub(super) fn write(files: &mut Crate<'_>, options: &Options) {
    let head = notice::marked(files.model, options, "#");
    let packages = packages(files, options);
    files.files.add("Cargo.toml", format!("{head}{packages}"));
    let version = version(files.model);
    files.files.add("version.toml", format!("{head}{version}"));
    library(files);
    descriptor(files);
    tests(files);
}

/// The name of the package.
fn package(model: &Model) -> String {
    format!(
        "kampus-{}-{}",
        model.identity.kind,
        name::kebab(&model.identity.name)
    )
}

/// Whether a type is anywhere in what the operations take and answer.
fn uses_type(model: &Model, wanted: &Shape) -> bool {
    fn inside(shape: &Shape, wanted: &Shape) -> bool {
        shape == wanted
            || match shape {
                Shape::List { of } => inside(of, wanted),
                Shape::Object { fields, .. } => fields.iter().any(|f| inside(&f.shape, wanted)),
                _ => false,
            }
    }
    model
        .operations
        .iter()
        .any(|o| inside(&o.takes, wanted) || inside(&o.answers, wanted))
}

/// The modules of the core the crate uses.
fn modules(model: &Model) -> Vec<&'static str> {
    let mut found = Vec::new();
    if model.has_service() {
        found.push("access");
    }
    let mut add = |module: &'static str, when: bool| {
        if when {
            found.push(module);
        }
    };
    add("courses", model.needs_courses());
    add("events", !model.events.is_empty());
    add("identity", !model.operations.is_empty());
    add("notify", !model.notifications.is_empty());
    add("settings", !model.settings.is_empty());
    found
}

/// The line that brings a module of the core.
fn depends(module: &str, options: &Options) -> String {
    if module == "access" {
        "kampus-access.workspace = true\n".to_owned()
    } else {
        format!(
            "kampus-{module} = {{ path = \"{}/crates/{module}\" }}\n",
            options.kampus
        )
    }
}

/// The modules whose tables those of the plugin refer to.
fn referenced(model: &Model) -> BTreeSet<&'static str> {
    model
        .tables
        .iter()
        .flat_map(|t| &t.columns)
        .filter_map(|c| c.reference.as_ref()?.module)
        .collect()
}

/// `Cargo.toml`.
fn packages(files: &Crate<'_>, options: &Options) -> String {
    let model = files.model;
    let identity = &model.identity;
    let mut needed: Vec<String> = ["kampus-common", "kampus-db", "kampus-module"]
        .map(|n| format!("{n}.workspace = true\n"))
        .to_vec();
    let typed = identity.kind == "widget" || files.hooks.is_some();
    if typed {
        needed.push(format!("kampus-{}.workspace = true\n", identity.kind));
    }
    for module in modules(model) {
        needed.push(depends(module, options));
    }
    let mut third = |name: &str, when: bool| {
        if when {
            needed.push(format!("{name}.workspace = true\n"));
        }
    };
    let api = !model.operations.is_empty();
    third("kampus-cache", !model.caches.is_empty());
    third("axum", api);
    third("bytes", !model.caches.is_empty());
    third("rust_decimal", uses_type(model, &Shape::Decimal));
    third("schemars", api);
    third("serde", api);
    third(
        "serde_json",
        !model.settings.is_empty()
            || !model.notifications.is_empty()
            || !model.personal.is_empty()
            || uses_type(model, &Shape::Any),
    );
    third("sqlx", model.has_service());
    third(
        "uuid",
        model.needs_courses()
            || !model.notifications.is_empty()
            || !model.personal.is_empty()
            || uses_type(model, &Shape::Uuid),
    );
    let mut tests = String::new();
    if !typed {
        tests.push_str(&format!("kampus-{}.workspace = true\n", identity.kind));
    }
    let used = modules(model);
    for module in referenced(model) {
        if !used.contains(&module) {
            tests.push_str(&depends(module, options));
        }
    }
    format!(
        "[package]\nname = {}\ndescription = {}\nversion = {}\nedition.workspace = true\nrust-version.workspace = true\nlicense \
         = {}\npublish.workspace = true\n\n[package.metadata.kampus]\nkind = \"module\"\n\n[dependencies]\n{}{}\n[lints]\nworkspace \
         = true\n",
        quoted(&package(model)),
        quoted(&identity.summary),
        quoted(&identity.version),
        quoted(&identity.license),
        needed.concat(),
        if tests.is_empty() {
            String::new()
        } else {
            format!("\n[dev-dependencies]\n{tests}")
        }
    )
}

/// `version.toml`.
fn version(model: &Model) -> String {
    let mut requires: Vec<&str> = modules(model);
    let of_the_type = match model.identity.kind {
        "widget" => Some("customise"),
        "activity" => Some("activities"),
        "outline" => Some("courses"),
        _ => None,
    };
    requires.extend(of_the_type);
    requires.extend(referenced(model));
    requires.sort_unstable();
    requires.dedup();
    let requires: String = requires
        .iter()
        .map(|module| format!("{module} = {}\n", quoted(KAMPUS)))
        .collect();
    let section = if requires.is_empty() {
        String::new()
    } else {
        format!("\n[requires]\n{requires}")
    };
    format!(
        "[component]\nversion = {}\nmaturity = {}\nkampus = {}\n{section}",
        quoted(&model.identity.version),
        quoted(model.identity.maturity),
        quoted(KAMPUS)
    )
}

/// The folders of the crate that are modules.
fn folders(model: &Model) -> Vec<&'static str> {
    let service = model.has_service();
    let settings = !model.settings.is_empty()
        || !model.notifications.is_empty()
        || !model.caches.is_empty()
        || model.shown.is_some();
    [
        ("db", true),
        ("events", !model.events.is_empty()),
        ("http", !model.operations.is_empty()),
        ("jobs", !model.jobs.is_empty()),
        ("model", !model.operations.is_empty()),
        ("module", true),
        ("observers", !model.listeners.is_empty()),
        ("permissions", true),
        ("privacy", !model.personal.is_empty()),
        ("service", service),
        ("settings", settings),
        ("support", service),
    ]
    .into_iter()
    .filter(|(_, there)| *there)
    .map(|(name, _)| name)
    .collect()
}

/// `src/lib.rs`.
fn library(files: &mut Crate<'_>) {
    let model = files.model;
    let identity = &model.identity;
    let service = &identity.service;
    let mods: String = folders(model).iter().map(|f| format!("pub mod {f};\n")).collect();
    let mut body = format!("{mods}\n");
    if model.has_service() {
        let parts = parts(model);
        let mut uses = String::new();
        if parts.iter().any(|(_, ty, ..)| ty.contains("Arc")) {
            uses.push_str("use std::sync::Arc;\n\n");
        }
        let mut imports: Vec<&str> = parts.iter().map(|(.., import)| *import).collect();
        imports.sort_unstable();
        uses.push_str(&imports.concat());
        let fields: String = parts
            .iter()
            .map(|(name, ty, about, _)| format!("{}    {name}: {ty},\n", doc(about, 4)))
            .collect();
        let parameters: String = parts
            .iter()
            .map(|(name, ty, ..)| format!("{name}: {ty},"))
            .collect();
        let names: String = parts.iter().map(|(name, ..)| format!("{name},")).collect();
        let pure = if parts.iter().any(|(_, ty, ..)| ty.contains("Arc")) {
            "fn"
        } else {
            "const fn"
        };
        body.push_str(&format!(
            "{uses}\npub use module::MODULE;\n\n{}#[derive(Clone)]\npub struct {service} {{\n{fields}}}\n\nimpl std::fmt::Debug for \
             {service} {{\n    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{\n        \
             f.debug_struct({}).field(\"db\", &self.db).finish_non_exhaustive()\n    }}\n}}\n\nimpl {service} {{\n    /// The \
             service of an installation.\n    #[must_use]\n    pub {pure} new({parameters}) -> Self {{\n        Self {{ {names} \
             }}\n    }}\n",
            doc(&format!("The service of the plugin: {}", identity.summary), 0),
            quoted(service)
        ));
        if !model.personal.is_empty() {
            body.push_str(
                "\n    /// The quoted name of a table of this plugin.\n    fn table(&self, name: &str) -> String {\n        \
                 format!(\"{}.\\\"{name}\\\"\", self.db.prefix().schema(module::NAME))\n    }\n",
            );
        }
        body.push_str("}\n");
        if !model.personal.is_empty() {
            body.push_str(
                "\n/// Wraps SQL built by this plugin as audited: only quoted, prefixed names are interpolated, and every value is \
                 bound.\nfn sql(text: String) -> sqlx::AssertSqlSafe<String> {\n    sqlx::AssertSqlSafe(text)\n}\n",
            );
        }
    } else {
        body.push_str("pub use module::MODULE;\n");
    }
    files.rust("src/lib.rs", &identity.summary, &body);
}

/// `src/module.rs`.
fn descriptor(files: &mut Crate<'_>) {
    let model = files.model;
    let mut fields = String::new();
    let mut add = |field: &str, value: &str, when: bool| {
        if when {
            fields.push_str(&format!("    {field}: {value},\n"));
        }
    };
    add("steps", "crate::db::STEPS", true);
    add("permissions", "crate::permissions::PERMISSIONS", true);
    add("templates", "crate::permissions::TEMPLATES", true);
    add(
        "settings",
        "crate::settings::campus::SETTINGS",
        !model.settings.is_empty(),
    );
    add(
        "notification_types",
        "crate::settings::notifications::TYPES",
        !model.notifications.is_empty(),
    );
    add("events", "crate::events::EVENTS", !model.events.is_empty());
    add(
        "listeners",
        "crate::observers::LISTENERS",
        !model.listeners.is_empty(),
    );
    add("jobs", "crate::jobs::JOBS", !model.jobs.is_empty());
    add(
        "schedules",
        "crate::jobs::SCHEDULES",
        model.jobs.iter().any(|j| j.schedule.is_some()),
    );
    add(
        "privacy_handlers",
        "crate::privacy::HANDLERS",
        !model.personal.is_empty(),
    );
    let kind = model.shown.as_ref().map(|_| model.identity.kind);
    add(
        "widgets",
        "crate::settings::customise::WIDGETS",
        kind == Some("widget"),
    );
    add(
        "activity_types",
        "crate::settings::activities::ACTIVITY_TYPES",
        kind == Some("activity"),
    );
    add(
        "outlines",
        "crate::settings::courses::OUTLINES",
        kind == Some("outline"),
    );
    add(
        "routes",
        "Some(crate::http::routes)",
        !model.operations.is_empty(),
    );
    add(
        "operations",
        "crate::http::OPERATIONS",
        !model.operations.is_empty(),
    );
    add("services", "Some(crate::service::register)", model.has_service());
    files.rust(
        "src/module.rs",
        "The descriptor of the plugin, which the server reads to install it",
        &format!(
            "use kampus_module::Module;\n\n/// The name of the plugin, which names its schema and starts its codes.\npub const \
             NAME: &str = {};\n\n/// The plugin as the server reads it.\npub const MODULE: Module = Module {{\n    name: \
             NAME,\n    manifest: kampus_common::manifest!(),\n    summary: {},\n{fields}    ..Module::EMPTY\n}};\n",
            quoted(&model.identity.component),
            quoted(&model.identity.summary)
        ),
    );
}

/// `tests/unit`.
fn tests(files: &mut Crate<'_>) {
    let model = files.model;
    let krate = package(model).replace('-', "_");
    let kind = model.identity.kind;
    files.rust(
        "tests/unit/main.rs",
        "The unit tests of this crate, one module per topic",
        "mod conformance;\n",
    );
    let schemas: String = referenced(model)
        .iter()
        .map(|module| format!("kampus_{module}::MODULE.schema(), "))
        .collect();
    let schema = if model.tables.is_empty() {
        String::new()
    } else {
        format!(
            "\n#[test]\nfn its_tables_keep_the_rules_of_every_schema() {{\n    let schemas = [{schemas}{krate}::MODULE.schema()];\n    \
             let findings: Vec<String> = kampus_db::lint::lint(&schemas, \"0.1.0\")\n        .iter()\n        .filter(|f| f.module == \
             {krate}::module::NAME)\n        .map(ToString::to_string)\n        .collect();\n    assert!(findings.is_empty(), \"{{}}\", \
             findings.join(\"\\n\"));\n}}\n"
        )
    };
    files.rust(
        "tests/unit/conformance.rs",
        "The plugin keeps the rules of its type and those of every schema",
        &format!(
            "#[test]\nfn the_plugin_keeps_the_rules_of_its_type() {{\n    let problems = \
             kampus_{kind}::conformance::problems(&{krate}::MODULE);\n    assert!(problems.is_empty(), \"{{}}\", \
             problems.join(\"\\n\"));\n}}\n{schema}"
        ),
    );
}
