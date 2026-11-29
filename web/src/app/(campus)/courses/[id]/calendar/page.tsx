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

/** The calendar of a course: its entries and the dates of its activities, as they apply to whoever reads it. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { CourseWithOwners } from "../../../../../api/types";
import { Calendar } from "../../../../../features/calendar/Calendar";
import type { Subscription } from "../../../../../features/calendar/types";
import { signedInAccount } from "../../../../../features/session/current-account";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface CourseCalendarProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: CourseCalendarProps): Promise<Metadata> {
  const { t } = await requestI18n();
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${(await params).id}`, null);
  return { title: `${t("course.calendar")} · ${course?.full_name ?? ""}` };
}

/** One value of the address. */
const one = (value: string | string[] | undefined) => (typeof value === "string" ? value : undefined);

/** The calendar of a course. */
export default async function CourseCalendarPage({ params, searchParams }: CourseCalendarProps) {
  const { id } = await params;
  await signedInAccount();
  const { t } = await requestI18n();
  const asked = await searchParams;
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${id}`, null);
  if (!course) notFound();
  // Only whoever manages the calendar of the course reads what it subscribes to.
  const managed = await optional<Subscription[] | null>(`/calendar/scopes/${course.scope}/subscriptions`, null);
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("course.calendar")} lead={course.full_name} back={{ href: `/courses/${course.id}`, label: t("builder.back") }} />
      <Calendar initial={{ view: one(asked["view"]), day: one(asked["day"]) }} course={{ id: course.id, scope: course.scope, name: course.full_name, manages: managed !== null }} />
    </Stack>
  );
}
