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
// @package   web
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** What the installation does by itself every so often, for whoever administers every campus of it. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { JobType, Schedule } from "../../../../../api/types";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { EveryCampus } from "../../../../../features/admin/system/EveryCampus";
import { SchedulesDesk } from "../../../../../features/admin/system/SchedulesDesk";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { signedInAccount } from "../../../../../features/session/current-account";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.schedules")} · ${t("admin.title")}` };
}

/** Each task that repeats, with when it is done. */
export default async function SchedulesPage() {
  await openAdmin("/admin/system/schedules");
  const [{ campus }, { t }] = await Promise.all([signedInAccount(), requestI18n()]);
  if (!(await abilitiesIn(campus)).has("tasks.job.manage")) notFound();
  const [types, schedules] = await Promise.all([optional<JobType[]>("/tasks/job-types", []), optional<Schedule[] | null>("/tasks/schedules", null)]);
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.schedules")} lead={t("admin.page.schedules.lead")} />
      {schedules ? <SchedulesDesk schedules={schedules} types={types} /> : <EveryCampus />}
    </Stack>
  );
}
