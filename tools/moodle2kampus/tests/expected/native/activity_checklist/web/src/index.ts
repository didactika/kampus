/*
 * This file is part of activity_checklist, a plugin of Kampus.
 *
 * Converted from mod_checklist 2026010100 with moodle2kampus on 2026-12-24, which changed it.
 *
 * Copyright 2026 Example Workshop <workshop@example.org>
 *
 * This program is free software: you can redistribute it and/or modify it under the terms of the
 * GNU General Public License as published by the Free Software Foundation, version 3 of
 * the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
 * warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
 * <https://www.gnu.org/licenses/>.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/** What the plugin gives the web client: its code and how it renders. */

import type { ActivityPlugin } from "@kampus/web/host";

import { ActivityChecklist } from "./ActivityChecklist";

/** The activity of this plugin. */
export const activity: ActivityPlugin = { code: "activity_checklist", render: ActivityChecklist };
