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

/** The permissions a section of a course changes for a role. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../../api/server";
import type { Section } from "../../../../../../../api/types";
import { ItemPermissions } from "../../../../../../../features/course/ItemPermissions";
import { PageHeader } from "../../../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../../../i18n/server";

/** The props of the page. */
interface SectionPermissionsProps {
  readonly params: Promise<{ readonly id: string; readonly section: string }>;
}

/** The section asked for, when it is of the course and the person sees it. */
async function sectionOf({ params }: SectionPermissionsProps): Promise<Section | undefined> {
  const { id, section } = await params;
  return (await optional<Section[]>(`/courses/courses/${id}/sections`, [])).find((one) => one.id === section);
}

/** The title of the page, in the language of the request. */
export async function generateMetadata(props: SectionPermissionsProps): Promise<Metadata> {
  const [{ t }, section] = await Promise.all([requestI18n(), sectionOf(props)]);
  return { title: `${t("builder.permissions")} · ${section?.title ?? t("builder.section.untitled")}` };
}

/** The permissions changed in a section. */
export default async function SectionPermissionsPage(props: SectionPermissionsProps) {
  const [{ t }, section] = await Promise.all([requestI18n(), sectionOf(props)]);
  if (!section) notFound();
  const permissions = await ItemPermissions({ scope: section.scope, kind: "section" });
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("builder.permissions")} lead={section.title ?? t("builder.section.untitled")} />
      {permissions}
    </Stack>
  );
}
