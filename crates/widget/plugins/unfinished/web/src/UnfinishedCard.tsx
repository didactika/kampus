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
// @package   @kampus/widget-unfinished
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The activities a person has not done yet as a card, each with the way to it, when it is due and whether it is late. */

import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemButton from "@mui/material/ListItemButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";

import type { Schema } from "@kampus/sdk";
import { Icon, StatusBadge } from "@kampus/ui";
import { activityHref, EmptyState, SideCard, useI18n } from "@kampus/web/host/client";

/** The props of `UnfinishedCard`. */
export interface UnfinishedCardProps {
  readonly left: Schema<"Unfinished">;
  /** The icon of each type of activity, by its code. */
  readonly icons: Readonly<Record<string, string>>;
  /** The name of each course, when they are of several. */
  readonly places?: Readonly<Record<string, string>>;
}

/** `<UnfinishedCard left={…} icons={…} />` */
export function UnfinishedCard({ left, icons, places }: UnfinishedCardProps) {
  const { t, date } = useI18n();
  const more = left.total - left.activities.length;
  return (
    <SideCard fallback={t("widget_unfinished.name")} icon="checklist">
      {left.activities.length === 0 ? (
        <EmptyState compact icon="check_circle" message={t("widget_unfinished.none")} />
      ) : (
        <List dense disablePadding>
          {left.activities.map(({ course, course_module, type, title, due_at }) => (
            <ListItem key={course_module} disablePadding>
              <ListItemButton component={Link} href={activityHref(course, course_module)} disableGutters>
                <ListItemIcon sx={{ minInlineSize: 40, color: "primary.main" }}>
                  <Icon name={icons[type] ?? "description"} />
                </ListItemIcon>
                <ListItemText
                  primary={title}
                  secondary={
                    <>
                      {places?.[course]}
                      {places?.[course] && due_at ? " · " : null}
                      {due_at ? (
                        <Stack component="span" direction="row" spacing={1} sx={{ alignItems: "center", display: "inline-flex" }} suppressHydrationWarning>
                          <span>
                            {t("widget_unfinished.due")} <time dateTime={due_at}>{date(due_at)}</time>
                          </span>
                          {new Date(due_at).getTime() < Date.now() ? <StatusBadge tone="warning" label={t("widget_unfinished.late")} /> : null}
                        </Stack>
                      ) : null}
                    </>
                  }
                  slotProps={{ secondary: { component: "div" } }}
                />
              </ListItemButton>
            </ListItem>
          ))}
        </List>
      )}
      {more > 0 ? (
        <Typography variant="body2" color="text.secondary">
          {t("widget_unfinished.more", { n: more })}
        </Typography>
      ) : null}
    </SideCard>
  );
}
