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

/** The notifications of the campus: what it turns on for its people, and the words it writes for them. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import { Defaults } from "../../../../../features/admin/notifications/Defaults";
import { Templates } from "../../../../../features/admin/notifications/Templates";
import type { CampusDefault, NotificationTemplate, TypeChannel } from "../../../../../features/admin/notifications/types";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { signedInAccount } from "../../../../../features/session/current-account";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.notifications")} · ${t("admin.title")}` };
}

/** The notifications of the campus, for whoever manages its defaults or its templates. */
export default async function NotificationsAdminPage() {
  await openAdmin("/admin/communication/notifications");
  const campus = (await signedInAccount()).campus;
  const { t } = await requestI18n();
  const [types, defaults, templates] = await Promise.all([
    optional<TypeChannel[]>("/notify/preferences", []),
    optional<CampusDefault[] | null>(`/notify/campuses/${campus}/defaults`, null),
    optional<NotificationTemplate[] | null>(`/notify/campuses/${campus}/templates`, null),
  ]);
  if (!defaults && !templates) notFound();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.notifications")} lead={t("admin.notifications.lead")} />
      {defaults ? <Defaults campus={campus} types={types} defaults={defaults} /> : null}
      {templates ? <Templates campus={campus} types={types} templates={templates} /> : null}
    </Stack>
  );
}
