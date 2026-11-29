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

/** The calendar of the person: what they see across the calendars they follow, and the feeds other applications read. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";

import { optional } from "../../../api/server";
import { Calendar } from "../../../features/calendar/Calendar";
import { Feeds } from "../../../features/calendar/Feeds";
import type { Feed } from "../../../features/calendar/types";
import { signedInAccount } from "../../../features/session/current-account";
import { PageHeader } from "../../../features/shell/PageHeader";
import { requestI18n } from "../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: t("nav.calendar") };
}

/** The props of the page. */
interface CalendarPageProps {
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** One value of the address. */
const one = (value: string | string[] | undefined) => (typeof value === "string" ? value : undefined);

/** The calendar of the person. */
export default async function CalendarPage({ searchParams }: CalendarPageProps) {
  await signedInAccount();
  const { t } = await requestI18n();
  const asked = await searchParams;
  const feeds = await optional<Feed[]>("/calendar/feeds", []);
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("nav.calendar")} lead={t("calendar.lead")} />
      <Calendar initial={{ view: one(asked["view"]), day: one(asked["day"]) }} />
      <Feeds feeds={feeds.filter((feed) => !feed.revoked_at)} />
    </Stack>
  );
}
