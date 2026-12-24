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

//! Where the plugins of a part are built: a workspace of their own, with the crates and the versions of Kampus, and a
//! crate that installs each one in a campus.

#![allow(
    clippy::format_push_string,
    reason = "what is written here is code, put together piece by piece"
)]

use std::path::Path;

use super::{Tried, slashes};
use crate::failure::{Failure, Result};
use crate::write::Files;

/// The folder of the plugins.
pub(super) const PLUGINS: &str = "plugins";

/// The crate that tests the converted plugins of the repository.
const CONVERTED: &str = "tools/moodle2kampus/tests/converted";

/// The test that says whether a plugin keeps the rules of its type.
pub(super) const KEEPS: &str = "keeps_the_rules_of_its_type";

/// The test that says whether a campus installs a plugin and takes it out.
pub(super) const INSTALLS: &str = "installs_and_leaves_nothing_behind";

/// The package of a plugin.
pub(super) fn package(component: &str) -> String {
    format!("kampus-{}", component.replace('_', "-"))
}

/// The manifest of the workspace, from that of the repository of Kampus, and its versions.
pub(super) fn workspace(kampus: &Path, plugins: &[&Tried]) -> Result<Files> {
    let at = slashes(kampus);
    let mut members: Vec<String> = plugins
        .iter()
        .map(|p| format!("\"{PLUGINS}/{}\"", p.component))
        .collect();
    members.push("\"campus\"".to_owned());
    let mut manifest = String::new();
    for line in read(kampus, "Cargo.toml")?.lines() {
        if line.starts_with("members = ") {
            manifest.push_str(&format!("members = [{}]", members.join(", ")));
        } else {
            manifest.push_str(&line.replace("path = \"crates/", &format!("path = \"{at}/crates/")));
        }
        manifest.push('\n');
    }
    let mut files = Files::default();
    files.add("Cargo.toml", manifest);
    files.add("Cargo.lock", read(kampus, "Cargo.lock")?);
    files.add("campus/Cargo.toml", crate_of(kampus, &[])?);
    files.add("campus/src/lib.rs", "//! The campus of the suite.\n".to_owned());
    Ok(files)
}

/// The manifest of the crate of the campus: with what the tests of the converted plugins need, for they are the same.
fn crate_of(kampus: &Path, plugins: &[&Tried]) -> Result<String> {
    let at = slashes(kampus);
    let mut text = "[package]\nname = \"suite-campus\"\nversion = \"0.0.0\"\nedition.workspace = true\n\
                    rust-version.workspace = true\npublish = false\n\n[dev-dependencies]\n"
        .to_owned();
    let like = read(kampus, &format!("{CONVERTED}/Cargo.toml"))?;
    let needed = like
        .lines()
        .skip_while(|line| *line != "[dev-dependencies]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.contains("/expected/"));
    for line in needed {
        text.push_str(&line.replace("../../../../crates/", &format!("{at}/crates/")));
        text.push('\n');
    }
    for name in ["activity", "local", "outline", "widget"] {
        let package = format!("kampus-{name}");
        if !text.contains(&format!("\n{package}.")) && !text.contains(&format!("\n{package} ")) {
            text.push_str(&format!("{package} = {{ path = \"{at}/crates/{name}\" }}\n"));
        }
    }
    for plugin in plugins {
        let component = &plugin.component;
        text.push_str(&format!(
            "{} = {{ path = \"../{PLUGINS}/{component}\" }}\n",
            package(component)
        ));
    }
    Ok(text)
}

/// A file of the repository of Kampus.
fn read(kampus: &Path, name: &str) -> Result<String> {
    let path = kampus.join(name);
    std::fs::read_to_string(&path).map_err(|e| Failure::at(path.display(), e))
}

/// The crate of the campus with a file of tests for each plugin.
pub(super) fn campus(kampus: &Path, plugins: &[&Tried]) -> Result<Files> {
    let at = slashes(kampus);
    let installs = format!("{CONVERTED}/tests/support/installs.rs");
    if !kampus.join(&installs).is_file() {
        return Err(Failure::at(
            kampus.display(),
            "it is not the repository of Kampus",
        ));
    }
    let mut main = format!(
        "//! Installs each plugin in a campus.\n\n#[path = \"{at}/crates/activity/tests/support/mod.rs\"]\nmod support;\n\
         #[path = \"{at}/{installs}\"]\nmod installs;\n\n"
    );
    let mut files = Files::default();
    files.add("campus/Cargo.toml", crate_of(kampus, plugins)?);
    for plugin in plugins {
        let component = &plugin.component;
        main.push_str(&format!("mod {component};\n"));
        files.add(
            format!("campus/tests/suite/{component}.rs"),
            format!(
                "use kampus_module::Module;\n\nstatic PLUGIN: Module = kampus_{component}::MODULE;\n\n#[test]\nfn {KEEPS}() \
                 {{\n    let problems = kampus_{}::conformance::problems(&PLUGIN);\n    assert!(problems.is_empty(), \"{{}}\", \
                 problems.join(\"\\n\"));\n}}\n\n#[tokio::test]\nasync fn {INSTALLS}() {{\n    \
                 crate::installs::installs(&PLUGIN).await;\n}}\n",
                plugin.kind
            ),
        );
    }
    files.add("campus/tests/suite/main.rs", main);
    Ok(files)
}
