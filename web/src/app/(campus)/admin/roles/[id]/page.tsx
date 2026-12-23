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

/** A role of the campus with the value it gives each permission, read on the server. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { GrantView, PermissionInfo, RoleView } from "../../../../../api/types";
import { accountsById, NOBODY } from "../../../../../features/admin/people/by-id";
import { RoleEditor } from "../../../../../features/admin/roles/RoleEditor";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface RoleProps {
  readonly params: Promise<{ readonly id: string }>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.roles")} · ${t("admin.title")}` };
}

/** A role of the campus. */
export default async function RolePage({ params }: RoleProps) {
  const { id } = await params;
  const campus = (await signedInAccount()).campus;
  const [role, permissions, granted] = await Promise.all([
    optional<RoleView | null>(`/access/roles/${id}`, null),
    optional<PermissionInfo[]>(`/access/scopes/${campus}/permissions`, []),
    optional<GrantView[]>(`/access/scopes/${campus}/grants`, []),
  ]);
  if (!role) notFound();
  const grants = granted.filter((g) => g.role === role.id);
  const accounts = await accountsById(campus, grants.map((g) => g.principal), (address) => optional(address, NOBODY));
  const held = grants.map((grant) => ({ grant, account: accounts.get(grant.principal) ?? null }));
  return <RoleEditor campus={campus} role={role} permissions={permissions} held={held} />;
}
