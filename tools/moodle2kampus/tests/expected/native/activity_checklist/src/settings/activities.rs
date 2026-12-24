// This file is part of activity_checklist, a plugin of Kampus.
//
// Converted from mod_checklist 2026010100 with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The type of activity this plugin offers, with what each of its course modules keeps.

use kampus_module::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, PeopleHooks, ValueKind,
    feature,
};

use crate::db::kept::KEPT;

/// The type of this plugin.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Activity,
    summary: "Checklist",
    icon: "assignment",
    features: &[feature::COPY],
    settings: &[ActivitySetting {
        key: "introduction",
        kind: ValueKind::Content { max: 100_000 },
    }],
    hooks: CourseModuleHooks {
        created: Some(|change| KEPT.created(change)),
        updated: Some(|change| KEPT.updated(change)),
        copied: Some(|copy| KEPT.copied(copy)),
        reset: Some(|reset| KEPT.reset(reset)),
        export: Some(|export| KEPT.export(export)),
        import: Some(|import| KEPT.import(import)),
        people: Some(PeopleHooks {
            export: |export| KEPT.export_people(export),
            import: |import| KEPT.import_people(import),
        }),
        ..CourseModuleHooks::NONE
    },
    ..ActivityTypeDeclaration::EMPTY
}];
