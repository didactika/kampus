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

/** The tasks done behind every campus of the installation, for whoever administers them all. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { JobPage, JobType } from "../../../../../api/types";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { EveryCampus } from "../../../../../features/admin/system/EveryCampus";
import type { Asked } from "../../../../../features/admin/system/log-data";
import { EVERY_TASK, tasksAddress } from "../../../../../features/admin/system/tasks";
import { TasksDesk } from "../../../../../features/admin/system/TasksDesk";
import { askedOf } from "../../../../../features/lists/address";
import { TABLE_SIZE } from "../../../../../features/lists/pages";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { signedInAccount } from "../../../../../features/session/current-account";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.tasks")} · ${t("admin.title")}` };
}

/** The tasks, kept by `?type=` and `?state=`. */
export default async function TasksPage({ searchParams }: { readonly searchParams: Promise<Asked> }) {
  await openAdmin("/admin/system/tasks");
  const [{ campus }, { t }, asked] = await Promise.all([signedInAccount(), requestI18n(), searchParams]);
  if (!(await abilitiesIn(campus)).has("tasks.job.manage")) notFound();
  const address = tasksAddress(askedOf(EVERY_TASK, asked))(TABLE_SIZE);
  const [types, first] = await Promise.all([optional<JobType[]>("/tasks/job-types", []), optional<JobPage | null>(address, null)]);
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.tasks")} lead={t("admin.page.tasks.lead")} />
      {first ? <TasksDesk types={types} address={address} first={first} /> : <EveryCampus />}
    </Stack>
  );
}
