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
// @package   @kampus/widget-online
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The people who are in a course now as a card: how many they are and the first of them by name. */

import Avatar from "@mui/material/Avatar";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemAvatar from "@mui/material/ListItemAvatar";
import ListItemText from "@mui/material/ListItemText";
import Typography from "@mui/material/Typography";

import type { Schema } from "@kampus/sdk";
import { EmptyState, SideCard, useI18n } from "@kampus/web/host/client";

/** The first letter of a name. */
const initial = (name: string) => [...name.trim()][0]?.toUpperCase() ?? "";

/** `<OnlineCard online={…} />` */
export function OnlineCard({ online }: { readonly online: Schema<"Online"> }) {
  const { t } = useI18n();
  const more = online.total - online.people.length;
  return (
    <SideCard fallback={t("widget_online.name")} icon="group">
      <Typography variant="caption" color="text.secondary">
        {t("widget_online.within", { n: online.minutes })}
      </Typography>
      {online.people.length === 0 ? (
        <EmptyState compact icon="group" message={t("widget_online.none")} />
      ) : (
        <List dense disablePadding>
          {online.people.map((person) => (
            <ListItem key={person.account} disableGutters>
              <ListItemAvatar sx={{ minInlineSize: 44 }}>
                <Avatar aria-hidden sx={{ inlineSize: 32, blockSize: 32, fontSize: "0.8125rem", bgcolor: "primary.main", color: "primary.contrastText" }}>
                  {initial(person.name)}
                </Avatar>
              </ListItemAvatar>
              <ListItemText primary={person.name} />
            </ListItem>
          ))}
        </List>
      )}
      {more > 0 ? (
        <Typography variant="body2" color="text.secondary">
          {t("widget_online.more", { n: more })}
        </Typography>
      ) : null}
    </SideCard>
  );
}
