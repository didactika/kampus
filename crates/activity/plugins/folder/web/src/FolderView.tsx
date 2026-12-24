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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** What a folder shows inside the page the campus gives it: what its teacher says of it, and its files in folders. */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";

import type { Schema } from "@kampus/sdk";
import { type ActivityProps, Content, serverApi } from "@kampus/web/host";

import { FolderFiles } from "./FolderFiles";

/** Reads the folder as the person finds it. */
export async function FolderView({ module, settings }: ActivityProps) {
  const folder = await serverApi<Schema<"ActivityFolderFolder">>(`/activity_folder/folders/${module.id}`);
  const about = typeof settings["about"] === "string" ? settings["about"].trim() : "";
  return (
    <Stack spacing={2}>
      {about ? (
        <Card>
          <CardContent sx={{ p: { xs: 2.5, md: 4 }, "&:last-child": { pb: { xs: 2.5, md: 4 } } }}>
            <Content html={about} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} />
          </CardContent>
        </Card>
      ) : null}
      <FolderFiles module={module.id} scope={module.scope} folder={folder} />
    </Stack>
  );
}
