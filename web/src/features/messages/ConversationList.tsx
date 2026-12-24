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

"use client";

/** The conversations of a person, the most recently active first: who each is with, when, and what is unread. */

import Avatar from "@mui/material/Avatar";
import Badge from "@mui/material/Badge";
import Box from "@mui/material/Box";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemAvatar from "@mui/material/ListItemAvatar";
import ListItemButton from "@mui/material/ListItemButton";
import ListItemText from "@mui/material/ListItemText";
import Typography from "@mui/material/Typography";

import { Icon } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { initialsOf, titleOf, type Conversation, type Names } from "./types";

/** The props of `ConversationList`. */
export interface ConversationListProps {
  readonly conversations: readonly Conversation[];
  /** The account of the reader. */
  readonly me: string;
  readonly names: Names;
  /** The conversation that is open. */
  readonly open: string | null;
  readonly onOpen: (conversation: Conversation) => void;
}

/** `<ConversationList conversations={list} me={me} names={names} open={id} onOpen={open} />` */
export function ConversationList({ conversations, me, names, open, onOpen }: ConversationListProps) {
  const { t, relative } = useI18n();
  return (
    <List aria-label={t("messages.conversations")} disablePadding>
      {conversations.map((conversation) => {
        const title = titleOf(conversation, me, names, t);
        return (
          <ListItem key={conversation.id} disablePadding sx={{ mb: 0.25 }}>
            <ListItemButton selected={conversation.id === open} aria-current={conversation.id === open ? "true" : undefined} onClick={() => onOpen(conversation)} sx={{ borderRadius: "var(--k-shape-borderRadius)", alignItems: "flex-start" }}>
              <ListItemAvatar sx={{ minInlineSize: 52 }}>
                <Badge color="error" badgeContent={conversation.unread} max={99} overlap="circular" slotProps={{ badge: { "aria-hidden": true } }}>
                  <Avatar sx={{ bgcolor: "primary.main", color: "primary.contrastText", inlineSize: 40, blockSize: 40, fontSize: "0.95rem" }}>{conversation.kind === "direct" ? initialsOf(title) : <Icon name="groups" size="small" />}</Avatar>
                </Badge>
              </ListItemAvatar>
              <ListItemText
                primary={
                  <Box sx={{ display: "flex", alignItems: "center", gap: 0.5 }}>
                    <Typography component="span" variant="body1" noWrap sx={{ fontWeight: conversation.unread ? 700 : 500, minInlineSize: 0 }}>
                      {title}
                    </Typography>
                    {conversation.muted ? <Icon name="notifications_off" size="small" label={t("messages.muted")} /> : null}
                  </Box>
                }
                secondary={
                  <span suppressHydrationWarning>
                    {conversation.unread ? `${t("messages.unread", { n: conversation.unread })} · ` : ""}
                    {conversation.last_message_at ? relative(conversation.last_message_at) : t("messages.nothing.yet")}
                  </span>
                }
              />
            </ListItemButton>
          </ListItem>
        );
      })}
    </List>
  );
}
