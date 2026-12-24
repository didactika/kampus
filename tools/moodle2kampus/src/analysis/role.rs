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

//! What each file of a plugin is for, from where it is.

use serde::Serialize;

use super::Plugin;
use crate::source::Source;

/// What a file is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    /// PHP.
    Php,
    /// A script of the browser.
    Script,
    /// A style sheet.
    Style,
    /// A template.
    Mustache,
    /// XML.
    Xml,
    /// JSON.
    Json,
    /// Text for people.
    Text,
    /// Pictures, fonts, packages and the like.
    Binary,
}

/// What a file is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// What the plugin says of itself.
    Manifest,
    /// Its tables.
    Schema,
    /// The changes of its tables.
    Upgrade,
    /// What runs when it is installed or removed.
    Lifecycle,
    /// Its capabilities.
    Capabilities,
    /// Its services.
    Services,
    /// The events it listens to.
    Observers,
    /// Its scheduled tasks.
    Tasks,
    /// Its kinds of message.
    Messages,
    /// Its caches.
    Caches,
    /// The hooks it answers.
    Hooks,
    /// Another declaration of the `db` folder.
    Declaration,
    /// Its settings of administration.
    Settings,
    /// Its texts.
    Strings,
    /// A template.
    Template,
    /// What it says of personal data.
    Privacy,
    /// An event it publishes.
    Event,
    /// A task.
    Task,
    /// The functions of a service.
    External,
    /// What prepares a page.
    Output,
    /// A form.
    Form,
    /// Code.
    Logic,
    /// A page.
    Page,
    /// A command of the command line.
    Command,
    /// A script of the browser.
    Script,
    /// A script built from another.
    Built,
    /// Styles.
    Style,
    /// A picture, a font or another resource.
    Asset,
    /// A test.
    Test,
    /// The copy and the archive of a course.
    Backup,
    /// Documentation, and what the tools of its repository use.
    Repository,
    /// Something of others it brings.
    Vendored,
}

/// What a file is written in, from its name.
#[must_use]
pub(super) fn language(path: &str) -> Language {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    match name.rsplit_once('.').map_or("", |(_, extension)| extension) {
        "php" | "inc" => Language::Php,
        "js" | "mjs" | "ts" | "tsx" | "jsx" | "map" => Language::Script,
        "css" | "scss" | "less" => Language::Style,
        "mustache" => Language::Mustache,
        "xml" | "xsd" | "xsl" => Language::Xml,
        "json" => Language::Json,
        "" | "md" | "txt" | "feature" | "yml" | "yaml" | "html" | "htm" | "csv" | "dist" | "neon"
        | "lock" | "sh" | "svg" | "po" | "sql" => Language::Text,
        _ => Language::Binary,
    }
}

/// The paths of what the plugin brings from others, from the list it keeps of them.
pub(super) fn vendored(source: &Source) -> Vec<String> {
    let mut paths = vec!["vendor/".to_owned()];
    let Some(text) = source.text("thirdpartylibs.xml") else {
        return paths;
    };
    if let Ok(document) = roxmltree::Document::parse(&text) {
        for location in document.descendants().filter(|n| n.has_tag_name("location")) {
            let path = location.text().unwrap_or("").trim().trim_matches('/');
            if !path.is_empty() {
                paths.push(path.to_owned());
            }
        }
    }
    paths
}

/// Whether a file is inside something of others.
fn is_vendored(path: &str, vendored: &[String]) -> bool {
    vendored.iter().any(|root| {
        path == root
            || path
                .strip_prefix(root.trim_end_matches('/'))
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// What a file is for.
pub(super) fn of(path: &str, plugin: &Plugin, vendored: &[String]) -> Role {
    if is_vendored(path, vendored) {
        return Role::Vendored;
    }
    match path {
        "version.php" => return Role::Manifest,
        "settings.php" => return Role::Settings,
        "lib.php" | "locallib.php" => return Role::Logic,
        "db/install.xml" => return Role::Schema,
        "db/upgrade.php" | "db/upgradelib.php" => return Role::Upgrade,
        "db/install.php" | "db/uninstall.php" => return Role::Lifecycle,
        "db/access.php" => return Role::Capabilities,
        "db/services.php" => return Role::Services,
        "db/events.php" => return Role::Observers,
        "db/tasks.php" => return Role::Tasks,
        "db/messages.php" => return Role::Messages,
        "db/caches.php" => return Role::Caches,
        "db/hooks.php" => return Role::Hooks,
        "classes/privacy/provider.php" => return Role::Privacy,
        "externallib.php" => return Role::External,
        "mod_form.php" | "edit_form.php" => return Role::Form,
        "renderer.php" => return Role::Output,
        "thirdpartylibs.xml" => return Role::Repository,
        _ => {}
    }
    let written = language(path);
    let folder = path.split('/').next().unwrap_or("");
    let inside = path.contains('/');
    if inside {
        match folder {
            "db" => return Role::Declaration,
            "lang" => return Role::Strings,
            "templates" => return Role::Template,
            "tests" => return Role::Test,
            "backup" => return Role::Backup,
            "pix" | "fonts" => return Role::Asset,
            "cli" if written == Language::Php => return Role::Command,
            "amd" | "js" | "yui" => {
                let built = path.starts_with("amd/build/")
                    || path.contains("/build/")
                    || path.ends_with(".min.js")
                    || std::path::Path::new(path)
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("map"));
                return if built { Role::Built } else { Role::Script };
            }
            "classes" => return class_role(path),
            _ if folder.starts_with('.') => return Role::Repository,
            _ => {}
        }
    }
    if path.contains("/tests/") {
        return Role::Test;
    }
    match written {
        Language::Php if !inside => {
            if path == format!("block_{}.php", plugin.name) || path.ends_with("lib.php") {
                Role::Logic
            } else if path.ends_with("_form.php") {
                Role::Form
            } else {
                Role::Page
            }
        }
        Language::Php => Role::Logic,
        Language::Script => Role::Script,
        Language::Style => Role::Style,
        Language::Mustache => Role::Template,
        Language::Xml | Language::Json | Language::Text => Role::Repository,
        Language::Binary => Role::Asset,
    }
}

/// What a class is for, from its folder.
fn class_role(path: &str) -> Role {
    match path.split('/').nth(1).unwrap_or("") {
        "event" => Role::Event,
        "task" => Role::Task,
        "external" | "external.php" => Role::External,
        "output" => Role::Output,
        "form" => Role::Form,
        "privacy" => Role::Privacy,
        _ => Role::Logic,
    }
}

impl Role {
    /// Whether a file of this role is code of the plugin that somebody has to turn into other code.
    #[must_use]
    pub const fn is_logic(self) -> bool {
        matches!(
            self,
            Self::Logic
                | Self::External
                | Self::Task
                | Self::Output
                | Self::Form
                | Self::Page
                | Self::Command
                | Self::Lifecycle
                | Self::Backup
        )
    }
}
