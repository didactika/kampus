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

/** The scales and letters every course of the campus may use, and how grades are shown where a course says nothing else. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { LetterSet, Scale, ScopeSetting } from "../../../../../api/types";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { GradingPanel } from "../../../../../features/course/grades/GradingPanel";
import { showsGrades } from "../../../../../features/course/grades/show";
import { signedInAccount } from "../../../../../features/session/current-account";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";
import INSTALLED from "../../../../../plugins/installed.generated.json";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.grading")} · ${t("admin.title")}` };
}

/** The page. */
export default async function Page() {
  await openAdmin("/admin/courses/grading");
  const [{ t }, { campus }] = await Promise.all([requestI18n(), signedInAccount()]);
  const [scales, letters, settings] = await Promise.all([
    optional<Scale[] | null>(`/records/scopes/${campus}/scales`, null),
    optional<LetterSet | null>(`/records/scopes/${campus}/letters`, null),
    optional<ScopeSetting[]>(`/settings/scopes/${campus}`, []),
  ]);
  if (!scales) notFound();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.grading")} lead={t("admin.page.grading.lead")} />
      <GradingPanel scope={campus} name={t("admin.page.grading")} scales={scales} letters={letters} settings={settings.filter(showsGrades)} installed={INSTALLED} />
    </Stack>
  );
}
