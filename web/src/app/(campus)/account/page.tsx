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


/** The account of the person, with the tab asked with `?tab=`: its profile, its security, its ways in or its personal data. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";

import { optional, serverApi } from "../../../api/server";
import type { Me, Profile, SecondFactor, SessionSummary } from "../../../api/types";
import { AccountTabs } from "../../../features/account/AccountTabs";
import { initialsOf } from "../../../features/account/names";
import { PictureEditor } from "../../../features/account/PictureEditor";
import { ProfileForm } from "../../../features/account/ProfileForm";
import { type Quota, QuotaOf } from "../../../features/files/QuotaOf";
import { SecurityPanel } from "../../../features/account/SecurityPanel";
import { AccessPanel } from "../../../features/account/AccessPanel";
import type { IdentityLink } from "../../../features/account/IdentityLinks";
import { PrivacyPanel } from "../../../features/account/PrivacyPanel";
import { ACCOUNT_TABS, type AccountTab } from "../../../features/account/tabs";
import type { TokenView } from "../../../features/admin/people/TokensOf";
import type { Policy, PrivacyRequest } from "../../../features/privacy/types";
import { abilityList } from "../../../features/session/abilities";
import type { SignInOptions } from "../../../features/session/ProviderButtons";
import { signedInAccount } from "../../../features/session/current-account";
import { requestI18n } from "../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: t("account.title") };
}

/** The props of the page. */
interface AccountProps {
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** What a tab shows, reading only what it needs. */
async function panelOf(tab: AccountTab, account: Me, profile: Profile) {
  switch (tab) {
    case "security": {
      const [sessions, factors] = await Promise.all([optional<SessionSummary[]>("/identity/me/sessions", []), optional<SecondFactor[]>("/identity/me/second-factors", [])]);
      return <SecurityPanel sessions={sessions} factors={factors} />;
    }
    case "access": {
      const [links, options, tokens, permissions] = await Promise.all([
        optional<IdentityLink[]>("/identity/me/identity-links", []),
        optional<SignInOptions>("/identity/auth/options", { self_sign_up: false, providers: [] }),
        optional<TokenView[]>("/identity/me/tokens", []),
        abilityList(account.scope),
      ]);
      return <AccessPanel account={account} links={links} providers={options.providers} tokens={tokens} permissions={permissions} />;
    }
    case "privacy": {
      const [requests, policies, preferences] = await Promise.all([
        optional<PrivacyRequest[]>("/privacy/requests", []),
        optional<Policy[]>("/privacy/policies", []),
        optional<Readonly<Record<string, unknown>>>("/users/me/preferences", {}),
      ]);
      const online = preferences["activities.shown_online"];
      return <PrivacyPanel me={account.id} requests={requests} policies={policies} online={typeof online === "boolean" ? online : undefined} />;
    }
    default: {
      const quota = await optional<Quota | null>(`/files/people/${account.id}/quota`, null);
      return (
        <Stack spacing={3}>
          <PictureEditor account={account.id} campus={account.campus} initials={initialsOf(profile, account)} />
          <ProfileForm account={account} profile={profile} />
          {quota ? <QuotaOf account={account.id} quota={quota} /> : null}
        </Stack>
      );
    }
  }
}

/** The account of the person, read on the server. */
export default async function AccountPage({ searchParams }: AccountProps) {
  const asked = (await searchParams)["tab"];
  const tab = ACCOUNT_TABS.find((t) => t === asked) ?? "profile";
  const [account, profile] = await Promise.all([signedInAccount(), serverApi<Profile>("/users/me/profile")]);
  return (
    <AccountTabs account={account} profile={profile} tab={tab}>
      {await panelOf(tab, account, profile)}
    </AccountTabs>
  );
}
