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


/** A system group of the campus, with its members by name. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../api/server";
import type { Me } from "../../../../../../api/types";
import { GroupMembers, type MemberView } from "../../../../../../features/admin/groups/GroupMembers";
import type { GroupView } from "../../../../../../features/admin/groups/words";
import { signedInAccount } from "../../../../../../features/session/current-account";
import { requestI18n } from "../../../../../../i18n/server";

/** How many accounts are asked for by id at once. */
const BY_IDS = 200;

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.groups")} · ${t("admin.title")}` };
}

/** A system group. */
export default async function GroupPage({ params }: { readonly params: Promise<{ readonly id: string }> }) {
  const { id } = await params;
  const campus = (await signedInAccount()).campus;
  const group = await optional<GroupView | null>(`/users/system-groups/${id}`, null);
  if (!group) notFound();
  const members = await optional<{ readonly account: string; readonly origin: MemberView["origin"] }[]>(`/users/system-groups/${id}/members`, []);
  const ids = [...new Set(members.map((m) => m.account))];
  const pages = await Promise.all(
    Array.from({ length: Math.ceil(ids.length / BY_IDS) }, (_, i) =>
      optional<{ readonly items: readonly Me[] }>(`/identity/campuses/${campus}/accounts?limit=${BY_IDS}&ids=${ids.slice(i * BY_IDS, (i + 1) * BY_IDS).join(",")}`, { items: [] }),
    ),
  );
  const people = new Map(pages.flatMap((page) => page.items).map((person) => [person.id, person]));
  const named = members.map((m) => ({ ...m, person: people.get(m.account) ?? null })).sort((a, b) => (a.person?.username ?? a.account).localeCompare(b.person?.username ?? b.account));
  return <GroupMembers campus={campus} group={group} members={named} />;
}
