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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** A page of its own of an activity, such as what people handed in, inside the frame of the activity. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { ActivityFrame } from "../../../../../../../../features/course/activity/ActivityFrame";
import { openActivity } from "../../../../../../../../features/course/activity/open-activity";
import { renderActivityPage } from "../../../../../../../../features/course/activity/render-activity";
import { requestI18n } from "../../../../../../../../i18n/server";

/** The props of the page. */
interface ActivityOwnPageProps {
  readonly params: Promise<{ readonly id: string; readonly module: string; readonly page: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The page asked for, when the activity offers it to the person. */
async function pageAsked({ params }: ActivityOwnPageProps) {
  const { id, module, page } = await params;
  const open = await openActivity(id, module);
  const asked = open?.pages.find((one) => one.code === page);
  return open && asked ? { ...open, page: asked } : null;
}

/** The title of the page: its name and the title of the activity. */
export async function generateMetadata(props: ActivityOwnPageProps): Promise<Metadata> {
  const [found, { t }] = await Promise.all([pageAsked(props), requestI18n()]);
  return { title: found ? `${t(found.page.label)} · ${found.data.module.title}` : "" };
}

/** A page of its own of an activity. */
export default async function ActivityOwnPage(asked: ActivityOwnPageProps) {
  const [found, { t }, search] = await Promise.all([pageAsked(asked), requestI18n(), asked.searchParams]);
  if (!found) notFound();
  const { data, props, pages, page } = found;
  return (
    <ActivityFrame {...data.frame} pages={pages.map(({ code, label, icon }) => ({ code, label, icon }))} page={page.code}>
      {await renderActivityPage(page, { ...props, asked: search }, t)}
    </ActivityFrame>
  );
}
