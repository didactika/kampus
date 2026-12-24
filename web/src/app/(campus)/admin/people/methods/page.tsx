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

/** The ways people join and sign in to the campus, read on the server. */

import type { Metadata } from "next";

import { optional } from "../../../../../api/server";
import type { RoleView, ScopeSetting } from "../../../../../api/types";
import { type AccessMethod, AccessMethods } from "../../../../../features/admin/methods/AccessMethods";
import type { Provider } from "../../../../../features/admin/methods/Providers";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { METHOD } from "../../../../../features/admin/sections";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.methods")} · ${t("admin.title")}` };
}

/** The access methods of the campus. */
export default async function MethodsPage() {
  await openAdmin("/admin/people/methods");
  const campus = (await signedInAccount()).campus;
  const { t } = await requestI18n();
  const [settings, providers, roles] = await Promise.all([
    optional<ScopeSetting[]>(`/settings/scopes/${campus}`, []),
    optional<Provider[]>(`/identity/campuses/${campus}/identity-providers`, []),
    optional<RoleView[]>(`/access/scopes/${campus}/roles`, []),
  ]);
  const open = settings.find((s) => s.key === "identity.self_sign_up")?.value === true;
  const guest = roles.find((r) => r.template === "guest" || r.short_name === "guest");
  const methods: AccessMethod[] = [
    { code: "self_registration", icon: "person", href: "/admin/people/methods/self_registration", state: open ? { tone: "success", label: t("admin.on") } : { tone: "neutral", label: t("admin.off") } },
    { code: "invitation", icon: "mail", href: "/admin/people/methods/invitation", state: { tone: "success", label: t("admin.method.always") } },
    { code: "providers", icon: "key", href: "/admin/people/methods/providers", state: providers.length ? { tone: "success", label: t("admin.method.count", { n: providers.length }) } : { tone: "neutral", label: t("admin.method.none") } },
    ...(guest ? [{ code: "guest", icon: "public", href: `/admin/roles/${guest.id}`, state: { tone: "info" as const, label: t("admin.method.by.role") } }] : []),
  ];
  // A method another module declares, by giving its settings a group of their own, joins the list.
  const known = new Set(methods.map((m) => m.code));
  for (const group of new Set(settings.map((s) => s.group).filter((g) => g.startsWith(METHOD)))) {
    const code = group.slice(METHOD.length);
    if (!known.has(code)) methods.push({ code, icon: "key", href: `/admin/people/methods/${code}`, state: { tone: "info", label: t("admin.method.settings") } });
  }
  return <AccessMethods methods={methods} />;
}
