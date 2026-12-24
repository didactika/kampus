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

//! What the plugin keeps in its tables and how it goes with a course module: copied, started again, taken out and
//! brought in.

use kampus_activity::Identities;
use kampus_activity::rows::{Follows, Holds, Instance, KeptColumn, KeptRows, KeptTable};

/// `checklist`: what teachers prepared.
const CHECKLIST: KeptTable = KeptTable {
    name: "checklist",
    by: "course_module_id",
    people: false,
    columns: &[
        KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
        KeptColumn::of("course_id", Holds::Course),
        KeptColumn::value("name"),
        KeptColumn::value("introduction").optional(),
        KeptColumn::value("updated_at"),
    ],
};

/// `entry`: what teachers prepared.
const ENTRY: KeptTable = KeptTable {
    name: "entry",
    by: "checklist_id",
    people: false,
    columns: &[
        KeptColumn::of("checklist_id", Holds::Row("checklist")),
        KeptColumn::value("label"),
        KeptColumn::value("position"),
    ],
};

/// `tick`: what people did.
const TICK: KeptTable = KeptTable {
    name: "tick",
    by: "entry_id",
    people: true,
    columns: &[
        KeptColumn::of("entry_id", Holds::Row("entry")),
        KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)),
        KeptColumn::value("created_at"),
    ],
};

/// What goes with a course module.
pub const KEPT: KeptRows = KeptRows {
    plugin: crate::module::NAME,
    tables: &[CHECKLIST, ENTRY, TICK],
    instance: Some(Instance {
        table: "checklist",
        follows: &[
            ("name", Follows::Title(255)),
            ("introduction", Follows::Setting("introduction")),
            ("updated_at", Follows::Change),
        ],
        starts: &[],
    }),
};
