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

/** One message of a conversation: who wrote it, what it says, its files and when, with a way to take it out of sight. */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { memo } from "react";

import { Button, Icon } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { RichText } from "../editor/RichText";
import { useAction } from "../shell/useAction";
import { useRead } from "../shell/useRead";
import type { Message } from "./types";

/** The props of `MessageBubble`. */
export interface MessageBubbleProps {
  readonly message: Message;
  /** Whether the reader wrote it. */
  readonly mine: boolean;
  /** Who wrote it, told when the conversation has several people. */
  readonly author: string | null;
  readonly onDelete: (message: Message) => void;
}

/** The names of files read in this page: a message drawn again does not ask for them again. */
const named = new Map<string, Promise<string>>();

/** The name of a file, asked for once. */
function nameOfFile(file: string): Promise<string> {
  const known = named.get(file);
  if (known) return known;
  const asked = browserApi<{ readonly name: string }>(`/files/files/${file}`).then((found) => found.name);
  named.set(file, asked);
  asked.catch(() => named.delete(file));
  return asked;
}

/** A file attached to a message: its name, and its content when asked for. */
function Attached({ file }: { readonly file: string }) {
  const { t } = useI18n();
  const { busy, run } = useAction();
  const { data: name } = useRead(file, nameOfFile);
  const open = () =>
    run(async () => {
      const signed = await browserApi<{ readonly url: string }>(`/files/files/${file}/url`, { method: "POST" });
      window.open(signed.url, "_blank", "noopener");
    });
  return (
    <Button variant="outlined" size="small" icon="download" busy={busy} onClick={() => void open()} sx={{ maxInlineSize: "100%", bgcolor: "background.paper" }}>
      <Box component="span" sx={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
        {name ?? t("messages.file")}
      </Box>
    </Button>
  );
}

/** `<MessageBubble message={message} mine author="Lea" onDelete={remove} />`: drawn again only when it changes. */
export const MessageBubble = memo(function MessageBubble({ message, mine, author, onDelete }: MessageBubbleProps) {
  const { t, date } = useI18n();
  return (
    <Stack component="li" direction="row" spacing={0.5} sx={{ listStyle: "none", justifyContent: mine ? "flex-end" : "flex-start", alignItems: "flex-end", "&:hover .message-delete, &:focus-within .message-delete": { opacity: 1 } }}>
      <Box sx={{ order: mine ? 1 : 0, maxInlineSize: { xs: "86%", md: "70%" }, minInlineSize: 0, px: 1.5, py: 1, borderRadius: "var(--k-shape-large)", bgcolor: mine ? "primary.container" : "action.hover", color: mine ? "primary.onContainer" : "text.primary" }}>
        {author ? (
          <Typography variant="caption" component="p" sx={{ fontWeight: 700 }}>
            {author}
          </Typography>
        ) : null}
        {message.body ? <RichText html={message.body} sx={{ typography: "body2", overflowWrap: "anywhere" }} /> : null}
        {message.files.length ? (
          <Stack spacing={0.5} sx={{ mt: message.body ? 0.75 : 0, alignItems: "flex-start" }}>
            {message.files.map((file) => (
              <Attached key={file} file={file} />
            ))}
          </Stack>
        ) : null}
        <Typography variant="caption" component="p" sx={{ mt: 0.25, opacity: 0.8 }} suppressHydrationWarning>
          <time dateTime={message.sent_at}>{date(message.sent_at)}</time>
        </Typography>
      </Box>
      <Tooltip title={t("messages.delete")}>
        <IconButton className="message-delete" size="small" aria-label={t("messages.delete")} onClick={() => onDelete(message)} sx={{ opacity: { xs: 1, md: 0 }, order: mine ? 0 : 1 }}>
          <Icon name="delete" size="small" />
        </IconButton>
      </Tooltip>
    </Stack>
  );
});
