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

/** The permissions an activity changes for a role, inside the frame of the activity. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../../../api/server";
import type { CourseModule } from "../../../../../../../../api/types";
import { ActivityFrame } from "../../../../../../../../features/course/activity/ActivityFrame";
import { openActivity } from "../../../../../../../../features/course/activity/open-activity";
import { ItemPermissions } from "../../../../../../../../features/course/ItemPermissions";
import { requestI18n } from "../../../../../../../../i18n/server";

/** The props of the page. */
interface ActivityPermissionsProps {
  readonly params: Promise<{ readonly id: string; readonly module: string }>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: ActivityPermissionsProps): Promise<Metadata> {
  const [{ t }, module] = await Promise.all([requestI18n(), optional<CourseModule | null>(`/activities/course-modules/${(await params).module}`, null)]);
  return { title: `${t("builder.permissions")} · ${module?.title ?? ""}` };
}

/** The permissions changed in an activity. */
export default async function ActivityPermissionsPage({ params }: ActivityPermissionsProps) {
  const { id, module } = await params;
  const open = await openActivity(id, module);
  if (!open) notFound();
  const permissions = await ItemPermissions({ scope: open.data.module.scope, kind: "activity" });
  return (
    <ActivityFrame {...open.data.frame} pages={open.pages.map(({ code, label, icon }) => ({ code, label, icon }))} page="permissions">
      {permissions}
    </ActivityFrame>
  );
}
