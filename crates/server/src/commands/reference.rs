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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The reference of a build: what each of its modules declares, from permissions with the role templates that grant them
//! to widgets, file areas or commands, and the adapters of its ports with their options, read from the descriptors
//! alone, so the handbook is generated from what the code really has.

use kampus_common::adapter::{OptionKind, Registration};
use kampus_module::permission::Value as Grant;
use kampus_module::{Cells, Module, ReportDeclaration, ValueKind, WidgetDeclaration};
use serde_json::{Value, json};

/// What a setting accepts, with its default.
fn accepts(kind: ValueKind) -> Value {
    match kind {
        ValueKind::Boolean { default } => json!({ "type": "boolean", "default": default }),
        ValueKind::Choice { options, default } => {
            json!({ "type": "choice", "options": options, "default": default })
        }
        ValueKind::Integer { min, max, default } => {
            json!({ "type": "integer", "min": min, "max": max, "default": default })
        }
        ValueKind::Text { max, default } => json!({ "type": "text", "max": max, "default": default }),
        ValueKind::RichText { max } => json!({ "type": "rich_text", "max": max, "default": "" }),
        ValueKind::Plugin { of, default } => json!({ "type": "plugin", "of": of, "default": default }),
        ValueKind::Instant => json!({ "type": "instant", "default": "" }),
        ValueKind::TimeZone { default } => json!({ "type": "time_zone", "default": default }),
        ValueKind::Decimal { min, max, default } => {
            json!({ "type": "decimal", "min": min, "max": max, "default": default })
        }
        ValueKind::Content { max } => json!({ "type": "content", "max": max, "default": "" }),
        ValueKind::Rows { max, fields } => json!({
            "type": "rows",
            "max": max,
            "fields": fields.iter().map(|f| json!({ "key": f.key, "accepts": accepts(f.kind) })).collect::<Vec<_>>(),
            "default": [],
        }),
    }
}

/// The role templates of every module that allow a permission.
fn granted_by(modules: &[&Module], code: &str) -> Vec<&'static str> {
    let mut roles: Vec<&'static str> = modules
        .iter()
        .flat_map(|m| m.templates.iter())
        .filter(|t| t.values.iter().any(|(p, v)| *p == code && *v == Grant::Allow))
        .map(|t| t.code)
        .collect();
    roles.sort_unstable();
    roles.dedup();
    roles
}

/// A size on a grid, as columns by rows.
fn cells(size: Cells) -> Value {
    json!([size.w, size.h])
}

/// The reference of a widget: where it goes, at which sizes, and what is set in it.
fn widget(w: &WidgetDeclaration) -> Value {
    json!({
        "code": w.code,
        "summary": w.summary,
        "icon": w.icon,
        "single": w.single,
        "required": w.required,
        "sizes": w.sizes.iter().map(|s| json!({
            "page_kind": s.page_kind,
            "min": cells(s.min),
            "default": cells(s.default),
            "max": cells(s.max),
            "resize": s.resize.code(),
            "grows": s.grows,
        })).collect::<Vec<_>>(),
        "settings": w.settings.iter().map(|s| json!({
            "key": s.key,
            "accepts": accepts(s.kind),
            "required": s.required,
            "translatable": s.translatable,
        })).collect::<Vec<_>>(),
    })
}

/// The reference of what a module adds to courses: types of activity, kinds of condition and rules of progress.
fn learning(m: &Module) -> Value {
    json!({
        "outlines": m.outlines.iter().map(|o| json!({ "code": o.code, "summary": o.summary, "icon": o.icon })).collect::<Vec<_>>(),
        "activity_types": m.activity_types.iter().map(|a| json!({
            "code": a.code,
            "kind": a.kind.as_str(),
            "summary": a.summary,
            "icon": a.icon,
            "contract": a.contract,
            "features": a.features,
            "grades": a.grades.iter().map(|g| json!({ "number": g.number, "max": g.max, "pass": g.pass })).collect::<Vec<_>>(),
            "tells_who_took_part": a.taking_part.is_some(),
            "settings": a.settings.iter().map(|s| json!({ "key": s.key, "accepts": accepts(s.kind) })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "condition_kinds": m.condition_kinds.iter().map(|c| json!({ "code": c.code, "summary": c.summary })).collect::<Vec<_>>(),
        "progress_rules": m.progress_rules.iter().map(|p| json!({
            "code": p.code,
            "activity_type": p.activity_type,
            "summary": p.summary,
        })).collect::<Vec<_>>(),
        "reports": m.reports.iter().map(report).collect::<Vec<_>>(),
    })
}

/// The reference of a report.
fn report(r: &ReportDeclaration) -> Value {
    json!({
        "code": r.code,
        "summary": r.summary,
        "icon": r.icon,
        "place": r.place,
        "permission": r.permission,
        "filters": r.filters,
        "columns": r.columns,
        "writes_to": r.writes_to,
    })
}

/// The reference of what a module adds to the pages and the customisation of a campus.
fn customisation(m: &Module) -> Value {
    json!({
        "widgets": m.widgets.iter().map(widget).collect::<Vec<_>>(),
        "page_kinds": m.page_kinds.iter().map(|p| json!({
            "code": p.code,
            "summary": p.summary,
            "columns": p.grid.columns,
            "row": p.grid.row.pixels(),
            "personal": p.personal,
        })).collect::<Vec<_>>(),
        "question_types": m.question_types.iter().map(|q| json!({
            "code": q.code,
            "summary": q.summary,
            "icon": q.icon,
            "asks": q.asks,
        })).collect::<Vec<_>>(),
        "menu_kinds": m.menu_kinds.iter().map(|k| json!({ "code": k.code, "summary": k.summary })).collect::<Vec<_>>(),
        "field_kinds": m.field_kinds.iter().map(|k| json!({ "code": k.code, "summary": k.summary })).collect::<Vec<_>>(),
        "rule_actions": m.rule_actions.iter().map(|a| json!({
            "code": a.code,
            "summary": a.summary,
            "params": a.params.iter().map(|p| json!({ "key": p.key, "accepts": accepts(p.kind), "required": p.required })).collect::<Vec<_>>(),
            "needs": a.needs,
            "permission": a.permission,
            "publishes": a.publishes,
        })).collect::<Vec<_>>(),
    })
}

/// The reference of what a module keeps and offers besides: files, personal data, preferences and commands.
fn keeps(m: &Module) -> Value {
    json!({
        "file_areas": m.file_areas.iter().map(|a| json!({
            "code": a.code,
            "summary": a.summary,
            "max_size": a.max_size,
            "allowed_types": a.allowed_types,
            "upload_permission": a.upload_permission,
        })).collect::<Vec<_>>(),
        "privacy_handlers": m.privacy_handlers.iter().map(|h| json!({ "code": h.code, "purpose": h.purpose })).collect::<Vec<_>>(),
        "preferences": m.preferences.iter().map(|p| json!({ "key": p.key, "summary": p.summary, "accepts": accepts(p.kind) })).collect::<Vec<_>>(),
        "commands": m.commands.iter().map(|c| json!({ "usage": c.usage(m.name), "summary": c.summary })).collect::<Vec<_>>(),
    })
}

/// One object with the members of several.
fn joined(parts: impl IntoIterator<Item = Value>) -> Value {
    let mut whole = serde_json::Map::new();
    for part in parts {
        if let Value::Object(members) = part {
            whole.extend(members);
        }
    }
    Value::Object(whole)
}

/// The reference of an adapter: the addresses it serves and the options it takes.
fn adapter(a: &Registration) -> Value {
    json!({
        "name": a.manifest.component(),
        "port": a.port,
        "summary": a.manifest.summary,
        "schemes": a.schemes,
        "options": a.options.iter().map(|o| json!({
            "name": o.name,
            "summary": o.summary,
            "kind": match o.kind {
                OptionKind::Text => "text",
                OptionKind::Url => "url",
                OptionKind::Secret => "secret",
            },
            "required": o.required,
        })).collect::<Vec<_>>(),
    })
}

/// The reference of one module.
fn module(modules: &[&Module], m: &Module) -> Value {
    let base = json!({
        "name": m.name,
        "summary": m.summary,
        "permissions": m.permissions.iter().map(|p| json!({
            "code": p.code,
            "kind": p.kind,
            "risks": p.risks,
            "lowest_scope": p.lowest_kind,
            "granted_by": granted_by(modules, p.code),
        })).collect::<Vec<_>>(),
        "settings": m.settings.iter().map(|s| json!({
            "key": s.key,
            "summary": s.summary,
            "accepts": accepts(s.kind),
            "levels": s.levels,
            "permission": s.permission,
            "restart_required": s.restart_required,
        })).collect::<Vec<_>>(),
        "flags": m.flags.iter().map(|f| json!({ "code": f.code, "summary": f.summary, "default": f.default })).collect::<Vec<_>>(),
        "terms": m.terms.iter().map(|t| json!({
            "code": t.code,
            "forms": t.forms.iter().map(|f| json!({ "language": f.language, "singular": f.singular, "plural": f.plural })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "events": m.events.iter().map(|e| json!({
            "code": e.code,
            "version": e.version,
            "summary": e.summary,
            "fields": e.fields,
            "personal_fields": e.personal_fields,
            "audited": e.audited,
        })).collect::<Vec<_>>(),
        "notification_types": m.notification_types.iter().map(|n| json!({
            "code": n.code,
            "summary": n.summary,
            "channels": n.channels,
            "required": n.required,
        })).collect::<Vec<_>>(),
        "jobs": m.jobs.iter().map(|j| json!({
            "code": j.code,
            "summary": j.summary,
            "max_attempts": j.max_attempts,
            "schedule": m.schedules.iter().find(|s| s.job == j.code).map(|s| json!({ "cron": s.cron, "time_zone": s.time_zone })),
        })).collect::<Vec<_>>(),
    });
    joined([base, customisation(m), learning(m), keeps(m)])
}

/// The reference of every module of the build, in the order of the build, and of its adapters.
#[must_use]
pub fn reference(modules: &[&Module], adapters: &[Registration]) -> Value {
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "modules": modules.iter().map(|m| module(modules, m)).collect::<Vec<_>>(),
        "adapters": adapters.iter().map(adapter).collect::<Vec<_>>(),
    })
}
