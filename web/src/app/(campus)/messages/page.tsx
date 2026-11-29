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

/** The messages of the person: their conversations, and the one the address asks for with `?c=`. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";

import { optional } from "../../../api/server";
import { Messages } from "../../../features/messages/Messages";
import type { Conversation, Page } from "../../../features/messages/types";
import { signedInAccount } from "../../../features/session/current-account";
import { PageHeader } from "../../../features/shell/PageHeader";
import { requestI18n } from "../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: t("nav.messages") };
}

/** The props of the page. */
interface MessagesPageProps {
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The messages of the person. */
export default async function MessagesPage({ searchParams }: MessagesPageProps) {
  const account = await signedInAccount();
  const { t } = await requestI18n();
  const asked = (await searchParams)["c"];
  const [conversations, blocked] = await Promise.all([optional<Page<Conversation>>("/notify/conversations?limit=30", { items: [], next: null }), optional<string[]>("/notify/blocks", [])]);
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("nav.messages")} lead={t("messages.lead")} />
      <Messages me={account.id} campus={account.campus} initial={conversations} blocked={blocked} open={typeof asked === "string" ? asked : undefined} />
    </Stack>
  );
}
