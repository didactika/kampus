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

/** The recycle bin of a course, for whoever manages its activities. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import { RecycleBin } from "../../../../../features/course/builder/RecycleBin";
import type { BinItem } from "../../../../../features/course/builder/types";
import { courseTitle } from "../../../../../features/course/frame/course-title";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface BinProps {
  readonly params: Promise<{ readonly id: string }>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: BinProps): Promise<Metadata> {
  return courseTitle((await params).id, "course.page.bin");
}

/** What was deleted from a course and may be restored. */
export default async function BinPage({ params }: BinProps) {
  const [{ t }, bin] = await Promise.all([requestI18n(), optional<BinItem[] | null>(`/activities/courses/${(await params).id}/bin`, null)]);
  if (!bin) notFound();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("course.page.bin")} lead={t("builder.bin.lead")} />
      <RecycleBin items={bin} />
    </Stack>
  );
}
