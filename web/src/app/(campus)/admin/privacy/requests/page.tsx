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

/** The privacy requests of the campus, for whoever handles or approves them. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { RequestsDesk, type RequestsPage } from "../../../../../features/admin/privacy/RequestsDesk";
import { REQUEST_KINDS, REQUEST_STATES } from "../../../../../features/privacy/types";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { signedInAccount } from "../../../../../features/session/current-account";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.privacy.requests")} · ${t("admin.title")}` };
}

/** The requests, kept by `?kind=` and `?state=`. */
export default async function PrivacyRequestsPage({ searchParams }: { readonly searchParams: Promise<Record<string, string | string[] | undefined>> }) {
  await openAdmin("/admin/privacy/requests");
  const [{ campus }, { t }, asked] = await Promise.all([signedInAccount(), requestI18n(), searchParams]);
  const kind = REQUEST_KINDS.find((k) => k === asked["kind"]) ?? "";
  const state = REQUEST_STATES.find((s) => s === asked["state"]) ?? "";
  const query = new URLSearchParams({ limit: "50", ...(kind ? { kind } : {}), ...(state ? { state } : {}) });
  const [first, can] = await Promise.all([optional<RequestsPage | null>(`/privacy/campuses/${campus}/requests?${query.toString()}`, null), abilitiesIn(campus)]);
  if (!first) notFound();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.privacy.requests")} lead={t("admin.privacy.requests.page")} />
      <RequestsDesk key={`${kind}/${state}`} campus={campus} first={first} kind={kind} state={state} decides={can.has("privacy.request.approve")} />
    </Stack>
  );
}
