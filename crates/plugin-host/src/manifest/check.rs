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

//! What is wrong with a manifest: every name and number in it is checked before anything reads it, since it was written
//! by whoever made the plugin.

use std::collections::BTreeSet;

use kampus_common::FieldError;
use kampus_module::Grid;
use semver::{Version, VersionReq};

use super::capability::Capability;
use super::contribution::{KindSpec, SettingSpec, WidgetSpec};
use super::{Manifest, PluginType};
use crate::schema::Schema;

/// How many of each thing a plugin may declare.
const MANY: usize = 100;

/// The longest name of a plugin: with its type and the prefix of the installation it names a schema of the database.
const LONGEST_NAME: usize = 32;

/// The tallest widget, in rows.
const TALLEST: u8 = 24;

/// The longest text for people.
const LONGEST_TEXT: usize = 500;

/// Whether a text is a name: lower-case letters, digits and `_`, starting with a letter.
pub(crate) fn is_name(text: &str) -> bool {
    text.len() <= 63
        && text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Whether a text is one or more names joined with `.`, as a permission and an event are.
pub(crate) fn is_path(text: &str) -> bool {
    text.len() <= 120 && text.split('.').all(is_name)
}

/// Whether a text is a domain written backwards, of three labels at least.
fn is_reverse_domain(text: &str) -> bool {
    let label = |l: &str| {
        l.starts_with(|c: char| c.is_ascii_lowercase())
            && !l.ends_with('-')
            && l.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    };
    text.len() <= 120 && text.split('.').count() >= 3 && text.split('.').all(label)
}

/// Whether a text says something, on one line and not too long.
fn is_text(text: &str) -> bool {
    !text.trim().is_empty() && text.chars().count() <= LONGEST_TEXT && !text.chars().any(char::is_control)
}

/// The problems found so far.
#[derive(Default)]
struct Found(Vec<FieldError>);

impl Found {
    /// Notes a problem unless `holds`.
    fn expect(&mut self, holds: bool, field: impl Into<String>, rule: &str) {
        if !holds {
            self.0.push(FieldError::new(field, rule));
        }
    }

    /// Checks the names of a list: each one well written, none twice, and not too many.
    fn names<'n>(
        &mut self,
        list: &str,
        names: impl Iterator<Item = &'n str>,
        written: impl Fn(&str) -> bool,
    ) {
        let mut seen = BTreeSet::new();
        let mut count = 0;
        for (at, name) in names.enumerate() {
            self.expect(written(name), format!("{list}[{at}]"), "name");
            self.expect(seen.insert(name), format!("{list}[{at}]"), "unique");
            count += 1;
        }
        self.expect(count <= MANY, list, "length");
    }
}

/// Everything wrong with a manifest.
pub(super) fn problems(manifest: &Manifest) -> Vec<FieldError> {
    let mut found = Found::default();
    identity(manifest, &mut found);
    capabilities(manifest, &mut found);
    contributions(manifest, &mut found);
    by_type(manifest, &mut found);
    if let Err(problems) = Schema::of(&manifest.migrations) {
        found.0.extend(problems);
    }
    found.0
}

/// Who it is.
fn identity(manifest: &Manifest, found: &mut Found) {
    let plugin = &manifest.plugin;
    found.expect(is_reverse_domain(&plugin.id), "plugin.id", "reverse_domain");
    found.expect(
        is_name(&plugin.name) && plugin.name.len() <= LONGEST_NAME,
        "plugin.name",
        "name",
    );
    let version = Version::parse(&plugin.version);
    found.expect(
        version.is_ok() && plugin.version.len() <= 40,
        "plugin.version",
        "version",
    );
    found.expect(
        is_reverse_domain(&format!("{}.x", plugin.publisher)),
        "plugin.publisher",
        "reverse_domain",
    );
    let range = VersionReq::parse(&plugin.sdk);
    found.expect(range.is_ok(), "plugin.sdk", "version_range");
    found.expect(
        is_text(&plugin.license) && plugin.license.len() <= 100,
        "plugin.license",
        "text",
    );
    found.expect(is_text(&plugin.summary), "plugin.summary", "text");
    let homepage = plugin.homepage.as_deref();
    found.expect(
        homepage.is_none_or(|h| h.starts_with("https://") && is_text(h)),
        "plugin.homepage",
        "url",
    );
    found.expect(plugin.kind.is_supported(), "plugin.type", "supported");
}

/// What it asks for: each thing known, with a reason, and what it declares backed by the capability it needs.
fn capabilities(manifest: &Manifest, found: &mut Found) {
    for (code, reason) in &manifest.capabilities {
        if let Err(error) = code.parse::<Capability>() {
            found.0.extend(error.fields().iter().cloned());
        }
        found.expect(is_text(reason), format!("capabilities.{code}"), "reason");
    }
    found.expect(manifest.capabilities.len() <= MANY, "capabilities", "length");
    let asks = |capability: &str| manifest.capabilities.contains_key(capability);
    for (declared, capability) in [
        (manifest.migrations.is_empty(), "storage"),
        (manifest.events.is_empty(), "events"),
        (manifest.jobs.is_empty(), "jobs"),
        (manifest.listeners.is_empty(), "listen"),
    ] {
        found.expect(
            declared || asks(capability),
            format!("capabilities.{capability}"),
            "required",
        );
    }
}

/// What it adds, whatever its type. A plugin that listened to every event would learn what it was not granted, so it names
/// each one.
fn contributions(manifest: &Manifest, found: &mut Found) {
    let permissions: BTreeSet<&str> = manifest.permissions.iter().map(|p| p.name.as_str()).collect();
    found.names(
        "permissions",
        manifest.permissions.iter().map(|p| p.name.as_str()),
        is_path,
    );
    for (at, permission) in manifest.permissions.iter().enumerate() {
        found.expect(
            permission.roles.len() <= 20 && permission.roles.iter().all(|r| is_name(r)),
            format!("permissions[{at}].roles"),
            "name",
        );
    }
    found.names(
        "settings",
        manifest.settings.iter().map(|s| s.name.as_str()),
        is_name,
    );
    for (at, setting) in manifest.settings.iter().enumerate() {
        setting_problems(setting, &permissions, &format!("settings[{at}]"), found);
    }
    found.names("events", manifest.events.iter().map(|e| e.name.as_str()), is_name);
    for (at, event) in manifest.events.iter().enumerate() {
        let name = |part: &str| format!("events[{at}].{part}");
        found.expect(is_text(&event.summary), name("summary"), "text");
        found.names(&name("fields"), event.fields.iter().map(String::as_str), is_name);
        found.expect(
            event.personal.iter().all(|p| event.fields.contains(p)),
            name("personal"),
            "one_of",
        );
    }
    found.names(
        "listeners",
        manifest.listeners.iter().map(|l| l.event.as_str()),
        |event| is_path(event) && event.contains('.') && event != "events.any",
    );
    found.names("jobs", manifest.jobs.iter().map(|j| j.name.as_str()), is_name);
    for (at, job) in manifest.jobs.iter().enumerate() {
        let name = |part: &str| format!("jobs[{at}].{part}");
        found.expect(is_text(&job.summary), name("summary"), "text");
        found.expect((1..=20).contains(&job.attempts), name("attempts"), "range");
        found.expect(
            (1..=86_400).contains(&job.backoff_seconds),
            name("backoff_seconds"),
            "range",
        );
        found.expect(
            job.schedule.as_deref().is_none_or(is_schedule),
            name("schedule"),
            "schedule",
        );
    }
    found.names("pages", manifest.pages.iter().map(|p| p.name.as_str()), is_name);
    for (at, page) in manifest.pages.iter().enumerate() {
        let permission = page.permission.as_deref();
        found.expect(
            permission.is_none_or(|p| permissions.contains(p)),
            format!("pages[{at}].permission"),
            "one_of",
        );
    }
}

/// Whether a rule has the five parts of a schedule and does not run more often than every five minutes.
fn is_schedule(rule: &str) -> bool {
    let parts: Vec<&str> = rule.split(' ').collect();
    let written = |p: &&str| {
        !p.is_empty()
            && p.bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'*' | b'/' | b',' | b'-'))
    };
    let often = match parts.first() {
        Some(minute) if minute.contains('-') || *minute == "*" => false,
        Some(minute) => match minute.strip_prefix("*/") {
            Some(step) => step.parse::<u8>().is_ok_and(|s| s >= 5),
            None => !minute.contains(['*', '/']) && minute.split(',').count() <= 12,
        },
        None => false,
    };
    parts.len() == 5 && rule.len() <= 100 && parts.iter().all(written) && often
}

/// What is wrong with a setting.
fn setting_problems(setting: &SettingSpec, permissions: &BTreeSet<&str>, field: &str, found: &mut Found) {
    found.expect(setting.kind.is_sound(), format!("{field}.default"), "kind");
    found.expect(!setting.levels.is_empty(), format!("{field}.levels"), "required");
    let permission = setting.permission.as_deref();
    found.expect(
        permission.is_none_or(|p| permissions.contains(p)),
        format!("{field}.permission"),
        "one_of",
    );
}

/// What only a plugin of its type declares.
fn by_type(manifest: &Manifest, found: &mut Found) {
    let kind = manifest.plugin.kind;
    found.expect(
        manifest.widget.is_some() == (kind == PluginType::Widget),
        "widget",
        "plugin_type",
    );
    found.expect(
        manifest.pages.is_empty() || kind == PluginType::Local,
        "pages",
        "plugin_type",
    );
    if let Some(widget) = &manifest.widget {
        widget_problems(widget, found);
    }
}

/// What is wrong with a widget.
fn widget_problems(widget: &WidgetSpec, found: &mut Found) {
    found.expect(!widget.sizes.is_empty(), "widget.sizes", "required");
    found.names(
        "widget.sizes",
        widget.sizes.iter().map(|s| s.page.as_str()),
        is_path,
    );
    for (at, size) in widget.sizes.iter().enumerate() {
        let holds = size.max[1] <= TALLEST && size.on("").problem(Grid::STANDARD).is_none();
        found.expect(holds, format!("widget.sizes[{at}]"), "size");
    }
    found.names(
        "widget.settings",
        widget.settings.iter().map(|s| s.name.as_str()),
        is_name,
    );
    for (at, setting) in widget.settings.iter().enumerate() {
        found.expect(
            setting.kind.is_sound(),
            format!("widget.settings[{at}].default"),
            "kind",
        );
        let written = matches!(setting.kind, KindSpec::Text { .. } | KindSpec::RichText { .. });
        found.expect(
            written || !(setting.required || setting.translatable),
            format!("widget.settings[{at}]"),
            "text",
        );
    }
}
