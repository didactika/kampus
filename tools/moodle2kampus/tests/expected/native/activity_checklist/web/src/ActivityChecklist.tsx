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

/** Checklist. */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";

import { EmptyState, requestI18n } from "@kampus/web/host";

/** It says what the plugin is until somebody writes what it shows. */
export async function ActivityChecklist() {
  const { t } = await requestI18n();
  return (
    <Card>
      <CardContent>
        <EmptyState icon="assignment" message={t("activity_checklist.about")} />
      </CardContent>
    </Card>
  );
}
