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

//! What a plugin says of itself in its version file, and what it becomes.

use serde::Serialize;

use super::Parsed;
use crate::failure::{Failure, Result};
use crate::php::{Resolver, Value};

/// Another plugin this one needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dependency {
    /// Its component.
    pub component: String,
    /// The version it needs; none when any will do.
    pub version: Option<i64>,
}

/// The types of plugin of the platform it comes from, as the converter tells them apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kind {
    /// The prefix of its component (`mod`, `block`…).
    pub code: String,
    /// What it becomes.
    pub target: Target,
}

/// What a type of plugin becomes in Kampus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Target {
    /// The type of plugin of Kampus.
    pub kind: &'static str,
    /// Whether that type takes plugins today.
    pub state: TargetState,
    /// What to know.
    pub note: &'static str,
}

/// Whether a type of plugin of Kampus takes plugins today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetState {
    /// It does, for the same purpose.
    Ready,
    /// It has no type of its own yet: its declarations and logic become a local plugin.
    AsLocal,
}

/// What a plugin says of itself.
#[derive(Debug, Clone, Serialize)]
pub struct Plugin {
    /// Its component.
    pub component: String,
    /// Its type.
    pub kind: Kind,
    /// Its name, without the type.
    pub name: String,
    /// Its version.
    pub version: Option<i64>,
    /// The name of its release.
    pub release: Option<String>,
    /// The oldest version of the platform it takes.
    pub requires: Option<String>,
    /// The branches of the platform it was tested with: the first and the last.
    pub supported: Option<(i64, i64)>,
    /// The first branch it does not take.
    pub incompatible: Option<i64>,
    /// How finished it is.
    pub maturity: Option<&'static str>,
    /// The plugins it needs.
    pub dependencies: Vec<Dependency>,
    /// Its licence, as an SPDX expression.
    pub license: Option<String>,
    /// Who holds its rights, as its files say.
    pub copyrights: Vec<String>,
    /// Its name for people, in English.
    pub title: Option<String>,
}

impl Plugin {
    /// Its name among the plugins of the type it becomes: with its type when it has none of its own in Kampus, so that
    /// two of different types stay apart.
    #[must_use]
    pub fn name_now(&self) -> String {
        if self.kind.target.state == TargetState::AsLocal {
            format!("{}_{}", self.kind.code, self.name)
        } else {
            self.name.clone()
        }
    }

    /// Its component in Kampus, which starts its codes and its texts.
    #[must_use]
    pub fn component_now(&self) -> String {
        format!("{}_{}", self.kind.target.kind, self.name_now())
    }

    /// The prefix of its functions: the whole component, or the name alone for an activity.
    #[must_use]
    pub fn function_prefixes(&self) -> Vec<String> {
        let mut prefixes = vec![format!("{}_", self.component)];
        if self.kind.code == "mod" {
            prefixes.push(format!("{}_", self.name));
        }
        prefixes
    }

    /// The path of its file of texts in a language.
    #[must_use]
    pub fn strings_path(&self, language: &str) -> String {
        let file = if self.kind.code == "mod" {
            &self.name
        } else {
            &self.component
        };
        format!("lang/{language}/{file}.php")
    }
}

/// What a type of plugin becomes.
fn target(code: &str) -> Target {
    let ready = |kind| Target {
        kind,
        state: TargetState::Ready,
        note: "",
    };
    let local = |note| Target {
        kind: "local",
        state: TargetState::AsLocal,
        note,
    };
    match code {
        "mod" => ready("activity"),
        "block" => ready("widget"),
        "local" => ready("local"),
        "format" => ready("outline"),
        "tool" => local("A tool is a local plugin with its commands, jobs and operations."),
        "report" | "coursereport" | "gradereport" => {
            local("Reports have no type of plugin yet: its data is answered by operations.")
        }
        "enrol" => local("Methods of enrolment have no type of plugin yet."),
        "auth" => local("Ways of signing in have no type of plugin yet."),
        "theme" => local("Themes have no type of plugin yet: set its colours in the theme of the campus."),
        "qtype" | "qbehaviour" | "qbank" | "qformat" => local("Questions have no type of plugin yet."),
        "availability" => local("A condition is declared by a plugin: see the kinds of condition."),
        _ => local("Its type has no equal: what it declares and does becomes a local plugin."),
    }
}

/// Reads what a plugin says of itself.
pub(super) fn read(parsed: &Parsed) -> Result<Plugin> {
    let file = parsed
        .php
        .get("version.php")
        .ok_or_else(|| Failure::new("version.php cannot be read"))?;
    let mut resolver = Resolver::default();
    resolver.follow(&file.statements);
    let field = |name: &str| {
        ["plugin", "module"]
            .iter()
            .find_map(|object| resolver.variables.get(&format!("{object}->{name}")))
    };
    let component = field("component")
        .and_then(Value::text)
        .map(ToOwned::to_owned)
        .or_else(|| guess(parsed))
        .ok_or_else(|| Failure::new("version.php does not name the component of the plugin"))?;
    let (code, name) = component
        .split_once('_')
        .filter(|(code, name)| !code.is_empty() && !name.is_empty())
        .ok_or_else(|| Failure::new(format!("{component:?} is not the name of a plugin")))?;
    let sound = |text: &str| {
        text.starts_with(|c: char| c.is_ascii_lowercase())
            && text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    if !sound(code) || !sound(name) || component.len() > 60 {
        return Err(Failure::new(format!("{component:?} is not the name of a plugin")));
    }
    let supported = field("supported").and_then(|v| {
        let ends: Vec<i64> = v.items().iter().filter_map(|(_, v)| v.int()).collect();
        Some((*ends.first()?, *ends.last()?))
    });
    let mut plugin = Plugin {
        kind: Kind {
            code: code.to_owned(),
            target: target(code),
        },
        name: name.to_owned(),
        version: field("version").and_then(Value::int),
        release: field("release").map(Value::show),
        requires: field("requires").map(Value::show),
        supported,
        incompatible: field("incompatible").and_then(Value::int),
        maturity: field("maturity").and_then(maturity),
        dependencies: field("dependencies").map_or_default(|v| {
            v.items()
                .iter()
                .map(|(component, version)| Dependency {
                    component: component.clone(),
                    version: version.int(),
                })
                .collect()
        }),
        license: None,
        copyrights: Vec::new(),
        title: None,
        component,
    };
    plugin.license = license(parsed);
    plugin.copyrights = copyrights(parsed);
    plugin.title = parsed.php.get(&plugin.strings_path("en")).and_then(|strings| {
        let mut resolver = Resolver::default();
        resolver.follow(&strings.statements);
        let texts = resolver.variables.get("string")?;
        texts
            .get("pluginname")
            .or_else(|| texts.get("modulename"))
            .and_then(Value::text)
            .map(ToOwned::to_owned)
    });
    Ok(plugin)
}

/// The component of a plugin whose version file does not say it: from its file of texts or that of its block.
fn guess(parsed: &Parsed) -> Option<String> {
    parsed.php.keys().find_map(|path| {
        let file = path.strip_prefix("lang/en/")?.strip_suffix(".php")?;
        if file.contains('_') {
            Some(file.to_owned())
        } else if parsed.php.contains_key("mod_form.php") {
            Some(format!("mod_{file}"))
        } else {
            None
        }
    })
}

/// How finished a plugin says it is.
fn maturity(value: &Value) -> Option<&'static str> {
    match value {
        Value::Code(name) => match name.as_str() {
            "MATURITY_ALPHA" => Some("alpha"),
            "MATURITY_BETA" => Some("beta"),
            "MATURITY_RC" => Some("rc"),
            "MATURITY_STABLE" => Some("stable"),
            _ => None,
        },
        Value::Int(number) => match number {
            ..100 => Some("alpha"),
            100..150 => Some("beta"),
            150..200 => Some("rc"),
            _ => Some("stable"),
        },
        _ => None,
    }
}

/// The licence the files of a plugin give.
fn license(parsed: &Parsed) -> Option<String> {
    let head = |path: &str| -> Option<String> {
        parsed
            .source
            .text(path)
            .map(|t| t.chars().take(4000).collect::<String>())
    };
    let notice = head("version.php").unwrap_or_default();
    if let Some(line) = notice.lines().find(|l| l.contains("SPDX-License-Identifier:")) {
        return line
            .split_once("SPDX-License-Identifier:")
            .map(|(_, l)| l.trim().trim_end_matches("*/").trim().to_owned());
    }
    let tag = parsed
        .php
        .get("version.php")
        .and_then(|f| f.doc.as_ref())
        .and_then(|d| d.get("license"))
        .unwrap_or("")
        .to_owned();
    let whole = [
        "LICENSE",
        "LICENSE.txt",
        "LICENSE.md",
        "LICENCE",
        "COPYING",
        "COPYING.txt",
    ]
    .iter()
    .find_map(|p| head(p))
    .unwrap_or_default();
    [tag, notice, whole].iter().find_map(|text| named_license(text))
}

/// The licence a text names.
fn named_license(text: &str) -> Option<String> {
    let text = text.to_ascii_lowercase();
    let later = text.contains("or later") || text.contains("any later version");
    let version = if text.contains("version 3") || text.contains("v3") || text.contains("gpl-3") {
        "3.0"
    } else {
        "2.0"
    };
    let suffix = if later { "or-later" } else { "only" };
    if text.contains("affero") || text.contains("agpl") {
        Some(format!("AGPL-3.0-{suffix}"))
    } else if text.contains("lesser general public") || text.contains("lgpl") {
        Some(format!("LGPL-{version}-{suffix}"))
    } else if text.contains("gnu general public") || text.contains("gnu gpl") || text.contains("copyleft/gpl")
    {
        Some(format!("GPL-{version}-{suffix}"))
    } else if text.contains("mit license") {
        Some("MIT".to_owned())
    } else if text.contains("apache license") {
        Some("Apache-2.0".to_owned())
    } else {
        None
    }
}

/// Who holds the rights of a plugin, as its own files say, each once and in the order found.
fn copyrights(parsed: &Parsed) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut take = |text: &str| {
        let text = text.trim().to_owned();
        if !text.is_empty() && !found.contains(&text) {
            found.push(text);
        }
    };
    let version = parsed.php.get("version.php").into_iter();
    for file in version.chain(parsed.php.values()) {
        let docs = file
            .doc
            .iter()
            .chain(file.classes.iter().filter_map(|c| c.doc.as_ref()));
        for doc in docs {
            for (tag, text) in &doc.tags {
                if tag == "copyright" {
                    take(text);
                }
            }
        }
    }
    found.truncate(20);
    found
}
