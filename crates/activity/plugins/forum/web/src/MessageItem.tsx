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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * A message of a discussion: whoever wrote it and when, what it says, its files, and what the person may do with it. One that
 * was deleted keeps its place for the answers it had.
 */

import Avatar from "@mui/material/Avatar";
import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import type { ReactNode, Ref } from "react";

import { Button, Icon, StatusBadge } from "@kampus/ui";
import { ItemMenu, RichText, useI18n, useViewing } from "@kampus/web/host/client";

import type { Message } from "./forum";
import { MessageFiles } from "./MessageFiles";

/** The props of `MessageItem`. */
export interface MessageItemProps {
  readonly message: Message;
  /** Its title, for the one that starts a discussion. */
  readonly title?: ReactNode;
  /** Whether it hangs from another. */
  readonly under?: boolean;
  /** Whether the person was sent to it. */
  readonly sent?: boolean;
  /** What is told when its end has been seen. */
  readonly end?: Ref<HTMLElement>;
  /** Whether what it was before may be read. */
  readonly versioned: boolean;
  readonly onAnswer?: () => void;
  readonly onEdit: () => void;
  readonly onDelete: () => void;
  readonly onVersions: () => void;
  readonly onLink: () => void;
  /** What goes under it, such as the answer being written to it. */
  readonly children?: ReactNode;
}

/** The first letters of a name. */
const initials = (name: string): string =>
  name
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => [...word][0]?.toUpperCase() ?? "")
    .join("");

/** `<MessageItem message={message} onAnswer={…} onEdit={…} onDelete={…} … />` */
export function MessageItem({ message, title, under = false, sent = false, end, versioned, onAnswer, onEdit, onDelete, onVersions, onLink, children }: MessageItemProps) {
  const { t, date } = useI18n();
  const viewing = useViewing();
  const { deleted } = message;
  const name = message.author?.name ?? t("activity_forum.nobody");
  return (
    <Box
      component="article"
      id={`message-${message.id}`}
      tabIndex={-1}
      aria-label={t("activity_forum.message.of", { name })}
      sx={{
        display: "grid",
        gridTemplateColumns: "auto minmax(0, 1fr)",
        columnGap: 1.5,
        scrollMarginBlockStart: 96,
        borderRadius: "var(--k-shape-large)",
        p: 1.5,
        marginInlineStart: under ? { xs: 2, sm: 6 } : 0,
        borderInlineStart: under ? 2 : 0,
        borderColor: "divider",
        ...(sent ? { bgcolor: "color-mix(in srgb, var(--k-palette-primary-main) 8%, transparent)" } : {}),
        "&:focus-visible": { outline: "2px solid var(--k-palette-primary-main)" },
      }}
    >
      <Avatar aria-hidden sx={{ inlineSize: 36, blockSize: 36, fontSize: "0.85rem", bgcolor: "secondary.container", color: "secondary.onContainer" }}>
        {message.author?.name ? initials(message.author.name) : <Icon name="person" size="small" />}
      </Avatar>
      <Stack spacing={1} sx={{ minInlineSize: 0 }}>
        <Stack direction="row" sx={{ alignItems: "flex-start", gap: 1 }}>
          <Box sx={{ flex: 1, minInlineSize: 0 }}>
            {title}
            <Stack direction="row" sx={{ alignItems: "center", flexWrap: "wrap", columnGap: 1, rowGap: 0.25 }}>
              <Typography variant="body2" sx={{ fontWeight: 700, overflowWrap: "anywhere" }}>
                {name}
              </Typography>
              {message.answers_to ? (
                <Typography variant="caption" color="text.secondary" sx={{ overflowWrap: "anywhere" }}>
                  {t("activity_forum.answers.to", { name: message.answers_to.name ?? t("activity_forum.nobody") })}
                </Typography>
              ) : null}
              <Typography variant="caption" color="text.secondary" component="time" dateTime={message.created_at} suppressHydrationWarning>
                {date(message.created_at)}
              </Typography>
              {message.edited_at && !deleted ? (
                <Typography variant="caption" color="text.secondary" title={date(message.edited_at)} suppressHydrationWarning>
                  {message.edited_by ? t("activity_forum.edited.by", { name: message.edited_by.name ?? t("activity_forum.nobody") }) : t("activity_forum.edited")}
                </Typography>
              ) : null}
              {message.unread ? <StatusBadge tone="primary" label={t("activity_forum.new")} /> : null}
              {message.private ? <StatusBadge tone="warning" label={message.mine || !message.private_to ? t("activity_forum.private.to", { name: message.private_to?.name ?? t("activity_forum.nobody") }) : t("activity_forum.private")} /> : null}
            </Stack>
          </Box>
          <ItemMenu
            label={t("activity_forum.message.actions", { name })}
            actions={[
              { label: t("activity_forum.link"), icon: "link", onSelect: onLink },
              !viewing && message.may_edit && { label: t("activity_forum.edit"), icon: "edit", onSelect: onEdit },
              versioned && !deleted && message.edited_at != null && { label: t("activity_forum.versions"), icon: "history", onSelect: onVersions },
              !viewing && message.may_delete && { label: t("activity_forum.delete"), icon: "delete", danger: true, onSelect: onDelete },
            ]}
          />
        </Stack>
        {deleted ? (
          <Typography variant="body2" color="text.secondary" sx={{ fontStyle: "italic" }}>
            {t("activity_forum.deleted")}
          </Typography>
        ) : (
          <RichText html={message.body} sx={{ overflowWrap: "anywhere", maxInlineSize: "75ch" }} />
        )}
        {message.files.length ? <MessageFiles label={t("activity_forum.files")} files={message.files} /> : null}
        <Box ref={end} data-message={message.id} sx={{ minBlockSize: "1px" }}>
          {onAnswer ? (
            <Button variant="text" size="small" icon="subdirectory_arrow_right" onClick={onAnswer} aria-label={t("activity_forum.answer.to", { name })} sx={{ marginInlineStart: -1 }}>
              {t("activity_forum.answer")}
            </Button>
          ) : null}
        </Box>
        {children}
      </Stack>
    </Box>
  );
}
