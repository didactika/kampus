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

//! What the crate declares and does not run: permissions with their roles, settings, events, notifications, caches and
//! what its type shows.

use super::Crate;
use crate::model::{Model, Setting, SettingKind, name};
use crate::write::text::{constant, doc, list, quoted, whole};

/// Writes the files of the declarations.
pub(super) fn write(files: &mut Crate<'_>) {
    permissions(files);
    roles(files);
    contributions(files);
    if !files.model.events.is_empty() {
        events(files);
    }
}

/// Writes `src/permissions/mod.rs`.
fn permissions(files: &mut Crate<'_>) {
    let model = files.model;
    let mut body = String::new();
    let mut kinds = String::new();
    for permission in &model.permissions {
        let constant = constant(&permission.name);
        body.push_str(&doc(&permission.summary, 0));
        body.push_str(&format!(
            "pub const {constant}: &str = {};\n\n",
            quoted(&format!("{}.{}", model.identity.component, permission.name))
        ));
        let risks: Vec<String> = permission.risks.iter().map(|r| format!("Risk::{r}")).collect();
        kinds.push_str(&format!(
            "PermissionDeclaration {{ code: {constant}, kind: PermissionKind::{}, risks: &[{}], lowest_kind: ScopeKind::{} }},",
            if permission.writes { "Write" } else { "Read" },
            risks.join(", "),
            name::pascal(permission.lowest)
        ));
    }
    let imports = match (model.permissions.is_empty(), kinds.contains("Risk::")) {
        (true, _) => "PermissionDeclaration",
        (false, true) => "{PermissionDeclaration, PermissionKind, Risk, ScopeKind}",
        (false, false) => "{PermissionDeclaration, PermissionKind, ScopeKind}",
    };
    let about = if model.permissions.is_empty() {
        "The permissions of the plugin: none, since it shows only what the reader may already see"
    } else {
        "The permissions of the plugin"
    };
    files.rust(
        "src/permissions/mod.rs",
        about,
        &format!(
            "pub mod templates;\n\nuse kampus_module::{imports};\n\npub use templates::TEMPLATES;\n\n{body}/// The permissions \
             this plugin declares.\npub const PERMISSIONS: &[PermissionDeclaration] = &[{kinds}];\n"
        ),
    );
}

/// Writes `src/permissions/templates.rs`.
fn roles(files: &mut Crate<'_>) {
    let model = files.model;
    let mut order: Vec<&str> = Vec::new();
    for (role, _) in model.permissions.iter().flat_map(|p| &p.roles) {
        if !order.contains(role) {
            order.push(role);
        }
    }
    let known = [
        "platform_administrator",
        "campus_administrator",
        "manager",
        "course_creator",
        "teacher",
        "non_editing_teacher",
        "learner",
        "authenticated_user",
        "guest",
    ];
    order.sort_by_key(|role| known.iter().position(|k| k == role));
    let mut declared = String::new();
    let mut constants: Vec<String> = Vec::new();
    for role in &order {
        let mut values = String::new();
        for permission in &model.permissions {
            if let Some((_, value)) = permission.roles.iter().find(|(r, _)| r == role) {
                let constant = constant(&permission.name);
                values.push_str(&format!("({constant}, Value::{value}),"));
                if !constants.contains(&constant) {
                    constants.push(constant);
                }
            }
        }
        declared.push_str(&format!(
            "RoleTemplateDeclaration {{ code: {}, version: 1, values: &[{values}] }},",
            quoted(role)
        ));
    }
    let imports = if order.is_empty() {
        "use kampus_module::RoleTemplateDeclaration;\n".to_owned()
    } else {
        constants.sort();
        format!(
            "use kampus_module::{{RoleTemplateDeclaration, Value}};\n\nuse super::{{{}}};\n",
            constants.join(", ")
        )
    };
    files.rust(
        "src/permissions/templates.rs",
        "The values the plugin gives in the role templates of a new campus",
        &format!(
            "{imports}\n/// The values of this plugin in the role templates.\npub const TEMPLATES: &[RoleTemplateDeclaration] = \
             &[{declared}];\n"
        ),
    );
}

/// Writes `src/settings`.
fn contributions(files: &mut Crate<'_>) {
    let model = files.model;
    let mut modules: Vec<&str> = Vec::new();
    if !model.settings.is_empty() {
        modules.push("campus");
        settings(files);
    }
    if !model.notifications.is_empty() {
        modules.push("notifications");
        notifications(files);
    }
    if !model.caches.is_empty() {
        modules.push("caches");
        caches(files);
    }
    if model.shown.is_some() {
        modules.push(shown_module(model));
        shown(files);
    }
    if modules.is_empty() {
        return;
    }
    modules.sort_unstable();
    let body: String = modules.iter().map(|m| format!("pub mod {m};\n")).collect();
    files.rust(
        "src/settings/mod.rs",
        "What the plugin gives the campus to configure, to receive and to place",
        &body,
    );
}

/// The file of what the type of the plugin shows.
fn shown_module(model: &Model) -> &'static str {
    match model.identity.kind {
        "widget" => "customise",
        "activity" => "activities",
        _ => "courses",
    }
}

/// The kind of value of a setting.
fn kind(kind: &SettingKind) -> String {
    match kind {
        SettingKind::Boolean { default } => format!("ValueKind::Boolean {{ default: {default} }}"),
        SettingKind::Choice { options, default } => format!(
            "ValueKind::Choice {{ options: &[{}], default: {} }}",
            list(options),
            quoted(default)
        ),
        SettingKind::Integer { min, max, default } => format!(
            "ValueKind::Integer {{ min: {}, max: {}, default: {} }}",
            whole(min),
            whole(max),
            whole(default)
        ),
        SettingKind::Text { max, default } => {
            format!(
                "ValueKind::Text {{ max: {}, default: {} }}",
                whole(max),
                quoted(default)
            )
        }
        SettingKind::RichText { max } => format!("ValueKind::RichText {{ max: {} }}", whole(max)),
        SettingKind::Instant => "ValueKind::Instant".to_owned(),
        SettingKind::Decimal { min, max, default } => format!(
            "ValueKind::Decimal {{ min: {}, max: {}, default: {} }}",
            whole(min),
            whole(max),
            whole(default)
        ),
        SettingKind::Content { max } => format!("ValueKind::Content {{ max: {} }}", whole(max)),
    }
}

/// Writes `src/settings/campus.rs`.
fn settings(files: &mut Crate<'_>) {
    let model = files.model;
    let component = &model.identity.component;
    let mut body = String::new();
    let mut declared = String::new();
    for setting in &model.settings {
        let constant = constant(&setting.name);
        body.push_str(&doc(&setting.summary, 0));
        body.push_str(&format!(
            "pub const {constant}: &str = {};\n\n",
            quoted(&format!("{component}.{}", setting.name))
        ));
        declared.push_str(&format!(
            "SettingDeclaration {{ key: {constant}, summary: {}, group: {}, kind: {}, levels: &[ScopeKind::Platform, \
             ScopeKind::Campus], permission: crate::permissions::CONFIGURE, restart_required: false }},",
            quoted(&setting.summary),
            quoted(&setting.group),
            kind(&setting.kind)
        ));
    }
    files.rust(
        "src/settings/campus.rs",
        "The settings a campus gives the plugin",
        &format!(
            "use kampus_module::{{ScopeKind, SettingDeclaration, ValueKind}};\n\n{body}/// The settings of this plugin.\npub \
             const SETTINGS: &[SettingDeclaration] = &[{declared}];\n"
        ),
    );
}

/// Writes `src/settings/notifications.rs`.
fn notifications(files: &mut Crate<'_>) {
    let model = files.model;
    let mut body = String::new();
    let mut declared = String::new();
    for notification in &model.notifications {
        let constant = constant(&notification.name);
        body.push_str(&doc(&notification.summary, 0));
        body.push_str(&format!(
            "pub const {constant}: &str = {};\n\n",
            quoted(&format!("{}.{}", model.identity.component, notification.name))
        ));
        declared.push_str(&format!(
            "NotificationTypeDeclaration {{ code: {constant}, summary: {}, channels: &[{}], required: {} }},",
            quoted(&notification.summary),
            list(&notification.channels),
            notification.required
        ));
    }
    files.rust(
        "src/settings/notifications.rs",
        "The types of notification the plugin sends",
        &format!(
            "use kampus_module::NotificationTypeDeclaration;\n\n{body}/// The types of this plugin.\npub const TYPES: \
             &[NotificationTypeDeclaration] = &[{declared}];\n"
        ),
    );
}

/// Writes `src/settings/caches.rs`.
fn caches(files: &mut Crate<'_>) {
    let model = files.model;
    let mut body = String::new();
    for cache in &model.caches {
        let about = if cache.personal {
            "of one person: who reads it is part of its key"
        } else {
            "the same for everybody"
        };
        body.push_str(&doc(&format!("The cache {:?}, {about}", cache.source), 0));
        body.push_str(&format!(
            "pub const {}: Kept = Kept {{ namespace: {}, lasts: {} }};\n\n",
            constant(&cache.name),
            quoted(&format!("{}.{}", model.identity.component, cache.name)),
            duration(cache.seconds)
        ));
    }
    files.rust(
        "src/settings/caches.rs",
        "What the plugin keeps in the cache, which may forget it at any time",
        &format!(
            "use std::time::Duration;\n\n/// A place of the cache.\n#[derive(Debug, Clone, Copy)]\npub struct Kept {{\n    /// \
             What starts its keys.\n    pub namespace: &'static str,\n    /// How long an entry lives.\n    pub lasts: \
             Duration,\n}}\n\n{}",
            body.trim_end().to_owned() + "\n"
        ),
    );
}

/// A time as it is written in Rust, in the largest unit that says it whole.
fn duration(seconds: u64) -> String {
    let (unit, number) = match seconds {
        s if s > 0 && s.is_multiple_of(3_600) => ("hours", s / 3_600),
        s if s > 0 && s.is_multiple_of(60) => ("mins", s / 60),
        s => ("secs", s),
    };
    format!("Duration::from_{unit}({})", whole(&number))
}

/// Writes what the type of the plugin shows.
fn shown(files: &mut Crate<'_>) {
    let model = files.model;
    let Some(shown) = &model.shown else { return };
    let summary = quoted(&model.identity.summary);
    let each = |write: &dyn Fn(&Setting) -> String| -> String { shown.fields.iter().map(write).collect() };
    match model.identity.kind {
        "widget" => {
            let sizes: String = shown
                .pages
                .iter()
                .map(|page| {
                    format!(
                        "WidgetSize {{ page_kind: {}, min: Cells::new(2, 2), default: Cells::new(4, 2), max: Cells::new(12, 2), \
                         resize: Resize::Horizontal, bands: &[], grows: true }},",
                        quoted(page)
                    )
                })
                .collect();
            let fields = each(&|s| {
                let text = matches!(s.kind, SettingKind::Text { .. } | SettingKind::RichText { .. });
                format!(
                    "WidgetSetting {{ key: {}, kind: {}, required: false, translatable: {text} }},",
                    quoted(&s.name),
                    kind(&s.kind)
                )
            });
            let more = if shown.fields.is_empty() {
                ""
            } else {
                "ValueKind, "
            };
            let setting = if shown.fields.is_empty() {
                ""
            } else {
                "WidgetSetting, "
            };
            files.rust(
                "src/settings/customise.rs",
                "The widget this plugin offers: its icon, the sizes it takes on each kind of page and its settings",
                &format!(
                    "use kampus_widget::{{Cells, Resize, {more}WidgetDeclaration, {setting}WidgetSize}};\n\n/// The widget of \
                     this plugin.\npub const WIDGETS: &[WidgetDeclaration] = &[WidgetDeclaration {{ code: crate::module::NAME, \
                     summary: {summary}, icon: \"widgets\", single: {}, required: false, sizes: &[{sizes}], settings: \
                     &[{fields}] }}];\n",
                    shown.single
                ),
            );
        }
        "activity" => {
            let fields = each(&|s| {
                format!(
                    "ActivitySetting {{ key: {}, kind: {} }},",
                    quoted(&s.name),
                    kind(&s.kind)
                )
            });
            let mut used = vec!["ActivityKind", "ActivityTypeDeclaration", "feature"];
            let features: String = shown.features.iter().map(|f| format!("feature::{f},")).collect();
            let grades = shown.grade.as_ref().map_or_default(|grade| {
                used.push("GradeItemDeclaration");
                format!(
                    "grades: &[GradeItemDeclaration {{ number: 0, name: None, max: {}, pass: Some({}) }}],",
                    quoted(&grade.max),
                    quoted(&grade.pass)
                )
            });
            if !shown.fields.is_empty() {
                used.extend(["ActivitySetting", "ValueKind"]);
            }
            let kept = if let Some(hooks) = &files.hooks {
                let people = hooks.contains("PeopleHooks").then_some("PeopleHooks");
                used.extend(["CourseModuleHooks"].into_iter().chain(people));
                "use crate::db::kept::KEPT;\n\n"
            } else {
                ""
            };
            used.sort_unstable();
            let more = used.join(", ");
            let hooks = files.hooks.clone().unwrap_or_default();
            files.rust(
                "src/settings/activities.rs",
                "The type of activity this plugin offers, with what each of its course modules keeps",
                &format!(
                    "use kampus_module::{{{more}}};\n\n{kept}/// The type of this plugin.\npub const ACTIVITY_TYPES: \
                     &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {{ code: crate::module::NAME, kind: \
                     ActivityKind::{}, summary: {summary}, icon: {}, features: &[{features}], settings: &[{fields}], \
                     {grades} {hooks} ..ActivityTypeDeclaration::EMPTY }}];\n",
                    if shown.does { "Activity" } else { "Material" },
                    quoted(if shown.does { "assignment" } else { "article" })
                ),
            );
        }
        _ => outline(files, &summary),
    }
}

/// Writes the outline a plugin offers.
fn outline(files: &mut Crate<'_>, summary: &str) {
    files.rust(
        "src/settings/courses.rs",
        "The outline this plugin offers",
        &format!(
            "use kampus_module::OutlineDeclaration;\n\n/// The outline of this plugin.\npub const OUTLINES: \
             &[OutlineDeclaration] = &[OutlineDeclaration {{ code: crate::module::NAME, summary: {summary}, icon: \
             \"view_agenda\" }}];\n"
        ),
    );
}

/// Writes `src/events/mod.rs`.
fn events(files: &mut Crate<'_>) {
    let model = files.model;
    let mut body = String::new();
    let mut declared = String::new();
    for event in &model.events {
        let constant = constant(&event.name);
        body.push_str(&doc(&event.summary, 0));
        body.push_str(&format!(
            "pub const {constant}: &str = {};\n\n",
            quoted(&format!("{}.{}", model.identity.component, event.name))
        ));
        declared.push_str(&format!(
            "EventDeclaration {{ code: {constant}, version: 1, summary: {}, fields: &[{}], audited: {}, personal_fields: &[{}] \
             }},",
            quoted(&event.summary),
            list(&event.fields),
            event.audited,
            list(&event.personal)
        ));
    }
    files.rust(
        "src/events/mod.rs",
        "The events the plugin publishes",
        &format!(
            "use kampus_module::EventDeclaration;\n\n{body}/// The events of this plugin.\npub const EVENTS: \
             &[EventDeclaration] = &[{declared}];\n"
        ),
    );
}
