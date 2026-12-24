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

/** The policies of the campus, for whoever publishes them. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { PoliciesDesk } from "../../../../../features/admin/privacy/PoliciesDesk";
import type { Policy } from "../../../../../features/privacy/types";
import { signedInAccount } from "../../../../../features/session/current-account";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.privacy.policies")} · ${t("admin.title")}` };
}

/** The page. */
export default async function Page() {
  await openAdmin("/admin/privacy/policies");
  const [{ campus }, { t }, policies] = await Promise.all([signedInAccount(), requestI18n(), optional<Policy[]>("/privacy/policies", [])]);
  // Everyone reads the policies; this page is for whoever publishes them.
  if (!(await abilitiesIn(campus)).has("privacy.policy.manage")) notFound();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.privacy.policies")} lead={t("admin.privacy.policies.page")} />
      <PoliciesDesk policies={policies} />
    </Stack>
  );
}
