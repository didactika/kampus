// This file is part of widget_notice, a plugin of Kampus.
//
// Converted from block_notice 2.0 (2026040100) with moodle2kampus on 2026-12-24, which changed it.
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

//! The widget this plugin offers: its icon, the sizes it takes on each kind of page and its settings.

use kampus_widget::{Cells, Resize, ValueKind, WidgetDeclaration, WidgetSetting, WidgetSize};

/// The widget of this plugin.
pub const WIDGETS: &[WidgetDeclaration] = &[WidgetDeclaration {
    code: crate::module::NAME,
    summary: "Notice",
    icon: "widgets",
    single: true,
    required: false,
    sizes: &[
        WidgetSize {
            page_kind: "customise.dashboard",
            min: Cells::new(2, 2),
            default: Cells::new(4, 2),
            max: Cells::new(12, 2),
            resize: Resize::Horizontal,
            bands: &[],
            grows: true,
        },
        WidgetSize {
            page_kind: "courses.course",
            min: Cells::new(2, 2),
            default: Cells::new(4, 2),
            max: Cells::new(12, 2),
            resize: Resize::Horizontal,
            bands: &[],
            grows: true,
        },
    ],
    settings: &[WidgetSetting {
        key: "text",
        kind: ValueKind::Text {
            max: 10_000,
            default: "",
        },
        required: false,
        translatable: true,
    }],
}];
