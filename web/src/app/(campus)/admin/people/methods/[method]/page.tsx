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

/** An access method of the campus with its own settings, or its identity providers, read on the server. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../api/server";
import { type Provider, Providers } from "../../../../../../features/admin/methods/Providers";
import { openAdmin } from "../../../../../../features/admin/open-admin";
import { leveled } from "../../../../../../features/admin/settings/levels";
import { ModuleSettings } from "../../../../../../features/admin/settings/ModuleSettings";
import { METHOD } from "../../../../../../features/admin/sections";
import { signedInAccount } from "../../../../../../features/session/current-account";
import { requestI18n } from "../../../../../../i18n/server";

/** The props of the page. */
interface MethodProps {
  readonly params: Promise<{ readonly method: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: MethodProps): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t(`admin.method.${(await params).method}`)} · ${t("admin.title")}` };
}

/** An access method. */
export default async function MethodPage({ params, searchParams }: MethodProps) {
  await openAdmin("/admin/people/methods");
  const { method } = await params;
  const campus = (await signedInAccount()).campus;
  const { t } = await requestI18n();
  if (method === "providers") {
    return <Providers campus={campus} providers={await optional<Provider[]>(`/identity/campuses/${campus}/identity-providers`, [])} />;
  }
  const found = await leveled(campus, "identity", (await searchParams)["level"]);
  const group = `${METHOD}${method}`;
  if (!found || !found.settings.some((s) => s.group === group)) notFound();
  return (
    <ModuleSettings
      key={found.level.kind}
      module="identity"
      {...found}
      only={{ group, title: t(`admin.method.${method}`), lead: t(`admin.method.${method}.lead`), back: { href: "/admin/people/methods", label: t("admin.page.methods") } }}
    />
  );
}
