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

/**
 * One conversation: its messages in the order they were sent, the earlier ones read when asked for and the new ones
 * as they arrive; what the reader may do with it (silence it, leave it, block the other person); and where they write.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { Button, Icon, Loading, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";
import { Composer } from "./Composer";
import { MessageBubble } from "./MessageBubble";
import { nameOf, namesOf, titleOf, type Conversation, type Message, type Names, type Page } from "./types";

/** How many messages a page reads, and every how long new ones are looked for. */
const PAGE = 30;
const EVERY = 10_000;

/** The props of `Thread`. */
export interface ThreadProps {
  readonly conversation: Conversation;
  /** The account of the reader. */
  readonly me: string;
  readonly names: Names;
  /** The campus of the reader, which the files of messages are uploaded for. */
  readonly campus: string;
  /** Whether the reader blocked the other person of a direct conversation. */
  readonly blocked: boolean;
  /** Tells the list that something of the conversation changed. */
  readonly onChanged: () => void;
  /** The reader left the conversation. */
  readonly onLeft: () => void;
  /** Blocks or unblocks the other person of a direct conversation. */
  readonly onBlock: (account: string, block: boolean) => Promise<void>;
  /** Goes back to the list, where the list and the conversation do not fit side by side. */
  readonly onBack: () => void;
}

/** `<Thread conversation={conversation} me={me} names={names} campus={campus} blocked={false} … />` */
export function Thread({ conversation, me, names, campus, blocked, onChanged, onLeft, onBlock, onBack }: ThreadProps) {
  const { t } = useI18n();
  const toast = useToast();
  const [messages, setMessages] = useState<ReadonlyMap<string, Message> | null>(null);
  const [earlier, setEarlier] = useState<string | null>(null);
  const [extra, setExtra] = useState<Names>(new Map());
  const [menu, setMenu] = useState<HTMLElement | null>(null);
  const [busy, setBusy] = useState(false);
  const [closed, setClosed] = useState(false);
  const end = useRef<HTMLDivElement>(null);
  const id = conversation.id;
  const other = conversation.kind === "direct" ? (conversation.members.find((member) => member !== me) ?? null) : null;
  const title = titleOf(conversation, me, names, t);

  const read = useCallback(
    async (after: string | null) => {
      const page = await browserApi<Page<Message>>(`/notify/conversations/${id}/messages?limit=${PAGE}${after ? `&after=${encodeURIComponent(after)}` : ""}`);
      let fresh = false;
      setMessages((known) => {
        const merged = new Map(known ?? []);
        for (const message of page.items) {
          if (!merged.has(message.id) && message.author !== me) fresh = true;
          merged.set(message.id, message);
        }
        return merged;
      });
      return { page, fresh };
    },
    [id, me],
  );

  useEffect(() => {
    let stale = false;
    const first = () =>
      read(null)
        .then(({ page }) => {
          if (stale) return;
          setEarlier(page.next);
          return browserApi(`/notify/conversations/${id}/read`, { method: "POST" }).then(onChanged);
        })
        .catch(() => {
          if (!stale) setMessages((known) => known ?? new Map());
        });
    void first();
    const timer = window.setInterval(() => {
      if (document.visibilityState !== "visible") return;
      read(null)
        .then(({ fresh }) => (fresh && !stale ? browserApi(`/notify/conversations/${id}/read`, { method: "POST" }).then(onChanged) : undefined))
        .catch(() => undefined);
    }, EVERY);
    return () => {
      stale = true;
      window.clearInterval(timer);
    };
  }, [id, read, onChanged]);

  const ordered = useMemo(() => [...(messages?.values() ?? [])].sort((a, b) => (a.sent_at < b.sent_at ? -1 : a.sent_at > b.sent_at ? 1 : a.id < b.id ? -1 : 1)), [messages]);
  const last = ordered.at(-1)?.id;
  useEffect(() => {
    end.current?.scrollIntoView({ block: "end" });
  }, [last]);

  const unknown = useMemo(() => [...new Set(ordered.map((message) => message.author))].filter((author) => !names.has(author) && !extra.has(author)), [ordered, names, extra]);
  useEffect(() => {
    if (unknown.length === 0) return undefined;
    let stale = false;
    namesOf(unknown)
      .then((found) => {
        if (stale) return;
        setExtra((known) => {
          const merged = new Map(known);
          for (const author of unknown) merged.set(author, found.get(author) ?? "");
          return merged;
        });
      })
      .catch(() => undefined);
    return () => {
      stale = true;
    };
  }, [unknown]);
  const all: Names = useMemo(() => new Map([...extra, ...names]), [extra, names]);

  async function send(body: string, files: readonly string[]): Promise<boolean> {
    try {
      const sent = await browserApi<Message>(`/notify/conversations/${id}/messages`, { method: "POST", body: { body, files } });
      setMessages((known) => new Map(known ?? []).set(sent.id, sent));
      onChanged();
      return true;
    } catch (error) {
      const code = error instanceof ApiError ? error.code : "";
      if (code === "notify.message_not_allowed") setClosed(true);
      toast(code === "notify.message_not_allowed" ? t("messages.not.allowed") : code === "notify.message_invalid" ? t("messages.invalid") : t("error.generic"), "danger");
      return false;
    }
  }

  async function act(run: () => Promise<unknown>, done: string, then?: () => void) {
    setMenu(null);
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      onChanged();
      then?.();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function remove(message: Message) {
    try {
      await browserApi(`/notify/messages/${message.id}`, { method: "DELETE" });
      setMessages((known) => {
        const kept = new Map(known ?? []);
        kept.delete(message.id);
        return kept;
      });
      onChanged();
    } catch {
      toast(t("error.generic"), "danger");
    }
  }

  return (
    <Stack sx={{ blockSize: "100%", minBlockSize: 0 }}>
      <Stack direction="row" spacing={1} sx={{ alignItems: "center", p: 1.5, borderBlockEnd: 1, borderColor: "divider" }}>
        <Tooltip title={t("messages.back")}>
          <IconButton aria-label={t("messages.back")} onClick={onBack} sx={{ display: { md: "none" } }}>
            <Icon name="arrow_back" />
          </IconButton>
        </Tooltip>
        <Box sx={{ flex: 1, minInlineSize: 0 }}>
          <Typography component="h2" variant="h6" noWrap>
            {title}
          </Typography>
          {conversation.kind === "direct" ? null : (
            <Typography variant="caption" color="text.secondary" component="p" noWrap>
              {conversation.members.map((member) => (member === me ? t("messages.you") : nameOf(member, all, t))).join(", ")}
            </Typography>
          )}
        </Box>
        <Tooltip title={t("messages.options")}>
          <IconButton aria-label={t("messages.options")} aria-haspopup="menu" disabled={busy} onClick={(event) => setMenu(event.currentTarget)}>
            <Icon name="more_vert" />
          </IconButton>
        </Tooltip>
        <Menu anchorEl={menu} open={menu !== null} onClose={() => setMenu(null)}>
          <MenuItem onClick={() => void act(() => browserApi(`/notify/conversations/${id}/mute`, { method: "PUT", body: { muted: !conversation.muted } }), conversation.muted ? t("messages.unmuted") : t("messages.muted.done"))}>
            <ListItemIcon>
              <Icon name={conversation.muted ? "notifications_active" : "notifications_off"} size="small" />
            </ListItemIcon>
            {conversation.muted ? t("messages.unmute") : t("messages.mute")}
          </MenuItem>
          {other ? (
            <MenuItem
              onClick={() => {
                setMenu(null);
                void onBlock(other, !blocked);
              }}
            >
              <ListItemIcon>
                <Icon name={blocked ? "person" : "person_off"} size="small" />
              </ListItemIcon>
              {blocked ? t("messages.unblock") : t("messages.block")}
            </MenuItem>
          ) : null}
          {conversation.kind === "group" ? (
            <MenuItem onClick={() => void act(() => browserApi(`/notify/conversations/${id}/membership`, { method: "DELETE" }), t("messages.left"), onLeft)}>
              <ListItemIcon>
                <Icon name="logout" size="small" />
              </ListItemIcon>
              {t("messages.leave")}
            </MenuItem>
          ) : null}
        </Menu>
      </Stack>
      <Box sx={{ flex: 1, minBlockSize: 0, overflowY: "auto", p: 2 }} tabIndex={0} role="log" aria-label={t("messages.of", { title })}>
        {messages === null ? (
          <Box sx={{ display: "grid", placeItems: "center", blockSize: "100%" }}>
            <Loading label={t("messages.loading")} />
          </Box>
        ) : (
          <>
            {earlier ? (
              <Box sx={{ textAlign: "center", mb: 1.5 }}>
                <Button
                  variant="text"
                  size="small"
                  onClick={() =>
                    void read(earlier)
                      .then(({ page }) => setEarlier(page.next))
                      .catch(() => toast(t("error.generic"), "danger"))
                  }
                >
                  {t("messages.earlier")}
                </Button>
              </Box>
            ) : null}
            {ordered.length === 0 ? (
              <Typography color="text.secondary" sx={{ textAlign: "center", mt: 4 }}>
                {t("messages.empty")}
              </Typography>
            ) : (
              <Stack component="ol" spacing={1} sx={{ m: 0, p: 0 }}>
                {ordered.map((message) => (
                  <MessageBubble key={message.id} message={message} mine={message.author === me} author={conversation.kind !== "direct" && message.author !== me ? nameOf(message.author, all, t) : null} onDelete={(found) => void remove(found)} />
                ))}
              </Stack>
            )}
            <div ref={end} />
          </>
        )}
      </Box>
      <Composer scope={campus} closed={blocked ? t("messages.blocked.closed") : closed ? t("messages.not.allowed") : null} onSend={send} />
    </Stack>
  );
}
