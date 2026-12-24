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

/** An account of the campus, with the tab asked with `?tab=`, read on the server. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { GrantView, Me, PermissionInfo, Profile, RoleView, SecondFactor, SessionSummary } from "../../../../../api/types";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { AccountView, type Reference } from "../../../../../features/admin/people/AccountView";
import type { TokenView } from "../../../../../features/admin/people/TokensOf";
import type { Quota } from "../../../../../features/files/QuotaOf";
import { ACCOUNT_TABS } from "../../../../../features/admin/people/words";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface AccountProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.people")} · ${t("admin.title")}` };
}

/** An account of the campus. */
export default async function AccountPage({ params, searchParams }: AccountProps) {
  await openAdmin("/admin/people");
  const { id } = await params;
  const asked = (await searchParams)["tab"];
  const tab = ACCOUNT_TABS.find((name) => name === asked) ?? "profile";
  const { campus, id: self } = await signedInAccount();
  const account = await optional<Me | null>(`/identity/accounts/${id}`, null);
  if (!account) notFound();
  const service = account.kind === "service";
  const [profile, grants, roles, references, sessions, tokens, permissions, quota, factors, can] = await Promise.all([
    optional<Profile | null>(`/users/accounts/${id}/profile`, null),
    optional<GrantView[] | null>(`/access/principals/${id}/grants`, null),
    optional<RoleView[]>(`/access/scopes/${campus}/roles`, []),
    optional<Reference[]>(`/identity/accounts/${id}/references`, []),
    tab === "sessions" && !service ? optional<SessionSummary[] | null>(`/identity/accounts/${id}/sessions`, null) : Promise.resolve(null),
    tab === "tokens" && service ? optional<TokenView[] | null>(`/identity/accounts/${id}/tokens`, null) : Promise.resolve(null),
    tab === "tokens" && service ? optional<PermissionInfo[]>(`/access/scopes/${campus}/permissions`, []) : Promise.resolve([] as PermissionInfo[]),
    tab === "profile" && !service ? optional<Quota | null>(`/files/people/${id}/quota`, null) : Promise.resolve(null),
    tab === "sessions" && !service ? optional<SecondFactor[] | null>(`/identity/accounts/${id}/second-factors`, null) : Promise.resolve(null),
    abilitiesIn(campus),
  ]);
  return <AccountView campus={campus} account={account} profile={profile} grants={grants} roles={roles} references={references} sessions={sessions} factors={factors} resets={id !== self && can.has("identity.second_factor.reset")} tokens={tokens} permissions={permissions} quota={quota} tab={tab} />;
}
