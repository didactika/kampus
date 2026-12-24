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
// @package   kampus-activity-link
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * What a link shows inside the page the campus gives it: what its teacher says of it, and the way to it, in a new tab,
 * in this one or seen here when the campus allows its site. It never leaves the campus on its own, so whoever opens it
 * reads first where it leads.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import type { Schema } from "@kampus/sdk";
import { Button } from "@kampus/ui";
import { type ActivityProps, Content, requestI18n, serverApi } from "@kampus/web/host";

/** Reads the link as the person finds it, and shows the way to it. */
export async function LinkView({ module, settings }: ActivityProps) {
  const [{ t }, link] = await Promise.all([requestI18n(), serverApi<Schema<"ActivityLinkLink">>(`/activity_link/links/${module.id}`)]);
  const about = typeof settings["about"] === "string" ? settings["about"].trim() : "";
  const inside = link.opens === "inside";
  const apart = link.opens !== "same_tab" && link.site !== null;
  return (
    <Stack spacing={2}>
      {link.refused ? <Alert severity="info">{t("activity_link.refused", { site: link.site ?? "" })}</Alert> : null}
      <Card>
        <CardContent sx={{ p: { xs: 2.5, md: 4 }, "&:last-child": { pb: { xs: 2.5, md: 4 } } }}>
          <Stack spacing={2.5} sx={{ alignItems: "flex-start" }}>
            {about ? <Content html={about} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : null}
            <Stack direction="row" sx={{ alignItems: "center", flexWrap: "wrap", gap: 1.5, maxInlineSize: "100%" }}>
              <Button href={link.address} variant={inside ? "outlined" : "filled"} icon={apart ? "open_in_new" : "link"} {...(apart ? { target: "_blank", rel: "noopener noreferrer" } : {})}>
                {t(apart ? "activity_link.open.apart" : "activity_link.open")}
              </Button>
              <Typography variant="body2" color="text.secondary" sx={{ minInlineSize: 0, overflowWrap: "anywhere" }}>
                {link.site ?? link.address.replace(/^[a-z]+:/, "")}
              </Typography>
            </Stack>
          </Stack>
        </CardContent>
      </Card>
      {inside ? (
        <Card sx={{ overflow: "hidden" }}>
          <Box component="iframe" src={`/api/v1/activity_link/links/${module.id}/frame`} title={module.title} loading="lazy" allow="fullscreen; encrypted-media; picture-in-picture" sx={{ display: "block", border: 0, inlineSize: "100%", blockSize: { xs: "60vh", md: "70vh" } }} />
        </Card>
      ) : null}
    </Stack>
  );
}
