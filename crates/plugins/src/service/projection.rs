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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! An installed plugin as a module of the campus: what its manifest declares, written the way the modules of the build
//! declare it, so whoever reads modules sees no difference. A process makes it once for each version it meets and keeps
//! it as long as it lives, as the modules of the build.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};

use kampus_common::component::Manifest as Component;
use kampus_common::{Error, FieldError, Result};
use kampus_module::{
    Cells, EventDeclaration, JobDeclaration, ListenerDeclaration, Module, PermissionDeclaration,
    PrivacyHandlerDeclaration, Resize, RoleTemplateDeclaration, ScheduleDeclaration, SettingDeclaration,
    Value, ValueKind, WidgetDeclaration, WidgetSetting, WidgetSize,
};
use kampus_plugin_host::Manifest;
use kampus_plugin_host::manifest::PluginType;
use kampus_plugin_host::manifest::contribution::{KindSpec, ResizeSpec, WidgetSpec};
use kampus_plugin_host::schema::intern::{list, text, texts};

use super::run;
use crate::permissions::MANAGE;

/// The roles that hold every permission of a plugin from the start, besides those its manifest names: whoever
/// administers.
const ADMINISTRATORS: [&str; 2] = ["platform_administrator", "campus_administrator"];

/// How long a job of a plugin may take, in seconds: a little more than the engine gives it, so the engine says why.
const JOB_TIME: u32 = 90;

/// A plugin as a module.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Projected {
    /// While it runs.
    pub(crate) enabled: &'static Module,
    /// While it does not: what it declares stays, so that values, permissions and personal data stay with it, and
    /// nothing of it works. What it listens to waits for it.
    pub(crate) disabled: &'static Module,
    /// What the database is told of it while it does not run: as above, with the events it listens to, whose deliveries
    /// wait.
    pub(crate) paused: &'static Module,
}

/// The plugins met by this process, by version.
static MET: Mutex<BTreeMap<uuid::Uuid, Projected>> = Mutex::new(BTreeMap::new());

/// A version of a plugin as a module, made the first time it is asked for.
pub(crate) fn projected(version: uuid::Uuid, manifest: &Manifest, built: &[&Module]) -> Projected {
    let mut met = MET.lock().unwrap_or_else(PoisonError::into_inner);
    *met.entry(version).or_insert_with(|| project(manifest, built))
}

/// A plugin as a module.
fn project(manifest: &Manifest, built: &[&Module]) -> Projected {
    let whole = module(manifest, built);
    let paused = Module {
        widgets: &[],
        jobs: &[],
        schedules: &[],
        ..whole
    };
    let disabled = Module {
        listeners: &[],
        ..paused
    };
    Projected {
        enabled: Box::leak(Box::new(whole)),
        disabled: Box::leak(Box::new(disabled)),
        paused: Box::leak(Box::new(paused)),
    }
}

/// The events of the build and those of the plugin itself.
fn known_events<'m>(own: &'m [EventDeclaration], built: &'m [&Module]) -> BTreeSet<&'m str> {
    built
        .iter()
        .flat_map(|m| m.events.iter())
        .chain(own)
        .map(|e| e.code)
        .collect()
}

/// Everything a plugin declares, as a module. An event the campus no longer has is not listened to.
fn module(manifest: &Manifest, built: &[&Module]) -> Module {
    let component = manifest.component();
    let name = text(&component);
    let summary = text(&manifest.plugin.summary);
    let own = |part: &str| text(&format!("{component}.{part}"));
    let events = events(manifest, &own);
    let known = known_events(events, built);
    let listeners = manifest
        .listeners
        .iter()
        .filter(|l| known.contains(l.event.as_str()))
        .map(|l| ListenerDeclaration {
            event: text(&l.event),
            name: text(&l.event.replace('.', "_")),
            run: run::listener,
        });
    let jobs = manifest.jobs.iter().map(|job| JobDeclaration {
        code: own(&job.name),
        summary: text(&job.summary),
        max_attempts: job.attempts,
        backoff_seconds: job.backoff_seconds,
        timeout_seconds: JOB_TIME,
        concurrency: None,
        run: run::job,
    });
    let schedules = manifest.jobs.iter().filter_map(|job| {
        Some(ScheduleDeclaration {
            job: own(&job.name),
            cron: text(job.schedule.as_deref()?),
            time_zone: "UTC",
        })
    });
    let personal = (!manifest.schema().personal().is_empty()).then(|| PrivacyHandlerDeclaration {
        code: own("data"),
        purpose: summary,
        export: crate::privacy::export,
        erase: crate::privacy::erase,
    });
    Module {
        name,
        manifest: Component {
            package: name,
            version: text(&manifest.plugin.version),
            summary,
            license: text(&manifest.plugin.license),
            ..Component::DEFAULTS
        },
        summary,
        permissions: list(manifest.permissions.iter().map(|p| PermissionDeclaration {
            code: own(&p.name),
            kind: p.kind,
            risks: list(p.risks.iter().copied()),
            lowest_kind: p.lowest,
        })),
        templates: templates(manifest, &own),
        settings: list(manifest.settings.iter().map(|s| SettingDeclaration {
            key: own(&s.name),
            summary,
            group: "plugin",
            kind: kind(&s.kind),
            levels: list(s.levels.iter().copied()),
            permission: s.permission.as_deref().map_or(MANAGE, own),
            restart_required: false,
        })),
        widgets: list(manifest.widget.iter().map(|w| widget(name, summary, w))),
        events,
        listeners: list(listeners),
        jobs: list(jobs),
        schedules: list(schedules),
        privacy_handlers: list(personal),
        ..Module::EMPTY
    }
}

/// The events a plugin declares.
fn events(manifest: &Manifest, own: &impl Fn(&str) -> &'static str) -> &'static [EventDeclaration] {
    list(manifest.events.iter().map(|e| EventDeclaration {
        code: own(&e.name),
        version: 1,
        summary: text(&e.summary),
        fields: texts(&e.fields),
        audited: e.audited,
        personal_fields: texts(&e.personal),
    }))
}

/// The values the permissions of a plugin have in the default roles.
fn templates(manifest: &Manifest, own: &impl Fn(&str) -> &'static str) -> &'static [RoleTemplateDeclaration] {
    let mut held: BTreeMap<&str, Vec<(&'static str, Value)>> = BTreeMap::new();
    for permission in &manifest.permissions {
        let named = permission.roles.iter().map(String::as_str);
        let roles: BTreeSet<&str> = named.chain(ADMINISTRATORS).collect();
        for role in roles {
            held.entry(role)
                .or_default()
                .push((own(&permission.name), Value::Allow));
        }
    }
    list(held.into_iter().map(|(role, values)| RoleTemplateDeclaration {
        code: text(role),
        version: 1,
        values: list(values),
    }))
}

/// The kind of a value.
fn kind(spec: &KindSpec) -> ValueKind {
    match spec {
        KindSpec::Boolean { default } => ValueKind::Boolean { default: *default },
        KindSpec::Choice { options, default } => ValueKind::Choice {
            options: texts(options),
            default: text(default),
        },
        KindSpec::Integer { min, max, default } => ValueKind::Integer {
            min: *min,
            max: *max,
            default: *default,
        },
        KindSpec::Text { max, default } => ValueKind::Text {
            max: *max,
            default: text(default),
        },
        KindSpec::RichText { max } => ValueKind::RichText { max: *max },
    }
}

/// The widget of a plugin of that type.
fn widget(name: &'static str, summary: &'static str, spec: &WidgetSpec) -> WidgetDeclaration {
    let cells = |[w, h]: [u8; 2]| Cells::new(w, h);
    WidgetDeclaration {
        code: name,
        summary,
        icon: "extension",
        single: spec.single,
        required: false,
        sizes: list(spec.sizes.iter().map(|size| WidgetSize {
            page_kind: text(&size.page),
            min: cells(size.min),
            default: cells(size.default),
            max: cells(size.max),
            resize: match size.resize {
                ResizeSpec::None => Resize::None,
                ResizeSpec::Horizontal => Resize::Horizontal,
                ResizeSpec::Vertical => Resize::Vertical,
                ResizeSpec::Both => Resize::Both,
            },
            bands: &[],
            grows: size.grows,
        })),
        settings: list(spec.settings.iter().map(|s| WidgetSetting {
            key: text(&s.name),
            kind: kind(&s.kind),
            required: s.required,
            translatable: s.translatable,
        })),
    }
}

/// Checks what a manifest says of the campus it arrives at, which only the campus knows: the events it listens to, the
/// pages its widget goes on, the roles that hold its permissions, the rules of its jobs, and the rules of its type.
pub(crate) fn check(version: uuid::Uuid, manifest: &Manifest, built: &[&Module]) -> Result<()> {
    let projected = projected(version, manifest, built).enabled;
    let known = known_events(projected.events, built);
    let mut wrong = Vec::new();
    for (at, listener) in manifest.listeners.iter().enumerate() {
        if !known.contains(listener.event.as_str()) {
            wrong.push(FieldError::new(format!("listeners[{at}].event"), "one_of"));
        }
    }
    let pages: BTreeSet<&str> = built
        .iter()
        .flat_map(|m| m.page_kinds.iter())
        .map(|p| p.code)
        .collect();
    let sizes = manifest.widget.iter().flat_map(|w| w.sizes.iter()).enumerate();
    for (at, size) in sizes {
        if !pages.contains(size.page.as_str()) {
            wrong.push(FieldError::new(format!("widget.sizes[{at}].page"), "one_of"));
        }
    }
    let roles: BTreeSet<&str> = built
        .iter()
        .flat_map(|m| m.templates.iter())
        .map(|t| t.code)
        .collect();
    for (at, permission) in manifest.permissions.iter().enumerate() {
        if !permission.roles.iter().all(|r| roles.contains(r.as_str())) {
            wrong.push(FieldError::new(format!("permissions[{at}].roles"), "one_of"));
        }
    }
    for schedule in projected.schedules {
        if !kampus_tasks::is_rule(schedule.cron, schedule.time_zone) {
            wrong.push(FieldError::new(schedule.job, "schedule"));
        }
    }
    let problems = match manifest.plugin.kind {
        PluginType::Widget => kampus_widget::conformance::problems(projected),
        PluginType::Local => kampus_local::conformance::problems(projected),
        _ => Vec::new(),
    };
    if wrong.is_empty() && problems.is_empty() {
        return Ok(());
    }
    if wrong.is_empty() {
        wrong.push(FieldError::new("plugin", "conformance"));
    }
    Err(Error::validation("plugins.manifest_invalid", wrong).with_param("detail", problems.join("; ")))
}
