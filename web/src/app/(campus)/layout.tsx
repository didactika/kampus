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

/** The pages of a campus: only for a signed-in person, inside the frame of the campus with the main menu it set. */

import type { ReactNode } from "react";

import { optional } from "../../api/server";
import type { Brand, Inbox, Menu, NamedPlace, Profile, ViewAs } from "../../api/types";
import { adminMap } from "../../features/admin/sections";
import { CampusFrame } from "../../features/navigation/CampusFrame";
import { PolicyGate } from "../../features/privacy/PolicyGate";
import type { Policy } from "../../features/privacy/types";
import { abilitiesIn } from "../../features/session/abilities";
import { signedInAccount } from "../../features/session/current-account";
import type { Viewed } from "../../features/view-as/place";
import { ViewingProvider } from "../../features/view-as/Viewing";

/** What the browser sees as another role, if anything. */
async function viewedNow(): Promise<Viewed | null> {
  const view = await optional<ViewAs | null>("/access/view-as", null);
  return view && { view, place: await optional<NamedPlace | null>(`/courses/scopes/${view.scope}`, null) };
}

/**
 * Sends a person who is not signed in to sign in, and frames the page otherwise; while a policy of the campus waits to
 * be accepted, it takes the place of the page.
 */
export default async function CampusLayout({ children }: { readonly children: ReactNode }) {
  const account = await signedInAccount();
  const [menu, footer, profile, inbox, settings, can, brand, policies, viewed] = await Promise.all([
    optional<Menu | null>(`/customise/scopes/${account.campus}/menus/customise.main`, null),
    optional<Menu | null>(`/customise/scopes/${account.campus}/menus/customise.footer`, null),
    optional<Profile | null>("/users/me/profile", null),
    optional<Inbox | null>("/notify/inbox?limit=1", null),
    optional<readonly unknown[]>(`/settings/scopes/${account.campus}`, []),
    abilitiesIn(account.campus),
    optional<Brand | null>(`/customise/scopes/${account.campus}/brand`, null),
    optional<Policy[]>("/privacy/policies/pending", []),
    viewedNow(),
  ]);
  // Seen as another role the pages are other pages: nothing of one stays in the other.
  return (
    <ViewingProvider viewing={viewed !== null}>
      <CampusFrame key={viewed?.view.id ?? "self"} viewed={viewed} account={account} profile={profile} menu={menu?.items ?? []} footer={footer?.items ?? []} waiting={inbox && { unread: inbox.unread, unread_conversations: inbox.unread_conversations }} administers={settings.length > 0 || adminMap([], [...can]).length > 0} help={process.env["KAMPUS_HELP_URL"] ?? null} brand={{ name: brand?.name ?? null, logo: brand?.assets.find((b) => b.kind === "logo")?.url ?? null, mark: brand?.assets.find((b) => b.kind === "mark")?.url ?? null }}>
        {policies.length ? <PolicyGate policies={policies} /> : children}
      </CampusFrame>
    </ViewingProvider>
  );
}
