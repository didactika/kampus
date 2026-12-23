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

/**
 * The materials of the core, shown as any type of activity a plugin brings: a page of text and a file. The text of a
 * page is plain, so its lines are kept as they were written.
 */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Typography from "@mui/material/Typography";

import { optional } from "../../../api/server";
import type { ActivityPlugin, ActivityProps } from "../../../host/activity";
import { requestI18n } from "../../../i18n/server";
import { EmptyState } from "../../shell/EmptyState";
import type { FileView } from "../../files/upload";
import { FileMaterial } from "./FileMaterial";

/** A page of text. */
async function PageText({ settings }: ActivityProps) {
  const { t } = await requestI18n();
  const content = typeof settings["content"] === "string" ? settings["content"].trim() : "";
  if (!content) return <EmptyState icon="description" message={t("activity.page.empty")} />;
  return (
    <Card>
      <CardContent sx={{ p: { xs: 2.5, md: 4 } }}>
        <Typography component="div" sx={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere", maxInlineSize: "75ch" }}>
          {content}
        </Typography>
      </CardContent>
    </Card>
  );
}

/** A file to open. */
async function File({ module }: ActivityProps) {
  const [{ t }, material] = await Promise.all([requestI18n(), optional<{ readonly file: string } | null>(`/activities/course-modules/${module.id}/file`, null)]);
  const file = material ? await optional<FileView | null>(`/files/files/${material.file}`, null) : null;
  return file ? <FileMaterial file={file} /> : <EmptyState icon="attach_file" message={t("activity.file.none")} />;
}

/** The types of the core, by code. */
export const MATERIALS: Readonly<Record<string, ActivityPlugin>> = {
  "activities.page": { code: "activities.page", render: PageText },
  "activities.file": { code: "activities.file", render: File },
};
