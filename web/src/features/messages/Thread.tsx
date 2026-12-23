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
 * when the conversation says it has any; what the reader may do with it (silence it, leave it, block the other
 * person); and where they write.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import useMediaQuery from "@mui/material/useMediaQuery";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";

import { Button, Icon, Loading } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";
import { Failure } from "../shell/Failure";
import { useAction } from "../shell/useAction";
import { Composer, type Written } from "./Composer";
import { MessageBubble } from "./MessageBubble";
import { useNames } from "./people";
import { hasNewer, inOrder, withEarlier, withNewest, type ThreadState } from "./thread-state";
import { nameOf, titleOf, type Conversation, type Message, type Names, type Page } from "./types";

/** How many messages a page reads. */
const PAGE = 30;

/** How near the end, in pixels, the reader is when new messages keep the end in sight. */
const NEAR = 120;

/** Where the thread and the list of conversations do not fit side by side. */
const NARROW = "(max-width: 899.95px)";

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
  /** What was being written in it when it was last open. */
  readonly written: Written | undefined;
  readonly onWrite: (written: Written) => void;
  /** Tells the list that something of the conversation changed. */
  readonly onChanged: () => void;
  /** The reader left the conversation. */
  readonly onLeft: () => void;
  /** Blocks or unblocks the other person of a direct conversation. */
  readonly onBlock: (account: string, block: boolean) => void;
  /** Goes back to the list, where the list and the conversation do not fit side by side. */
  readonly onBack: () => void;
}

/** `<Thread conversation={conversation} me={me} names={names} campus={campus} blocked={false} … />` */
export function Thread({ conversation, me, names, campus, blocked, written, onWrite, onChanged, onLeft, onBlock, onBack }: ThreadProps) {
  const { t } = useI18n();
  const { busy, run } = useAction();
  const [state, setState] = useState<ThreadState | null>(null);
  const [failure, setFailure] = useState<Error | null>(null);
  const [turn, setTurn] = useState(0);
  const [reading, setReading] = useState(false);
  const [menu, setMenu] = useState<HTMLElement | null>(null);
  const [closed, setClosed] = useState(false);
  const log = useRef<HTMLDivElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  /** Whether the end stays in sight as messages arrive, and how far from it the reader is when earlier ones come. */
  const follow = useRef(true);
  const fromEnd = useRef<number | null>(null);
  const narrow = useMediaQuery(NARROW, { noSsr: true });
  const { id, last_message_at: lastAt, unread } = conversation;
  const other = conversation.kind === "direct" ? (conversation.members.find((member) => member !== me) ?? null) : null;
  const title = titleOf(conversation, me, names, t);
  const page = useCallback((after: string | null) => browserApi<Page<Message>>(`/notify/conversations/${id}/messages?limit=${PAGE}${after ? `&after=${encodeURIComponent(after)}` : ""}`), [id]);

  const known = useRef<ThreadState | null>(null);
  known.current = state;
  const changed = useRef(onChanged);
  changed.current = onChanged;

  // The messages are read when the conversation opens and each time the list says it holds a newer one.
  useEffect(() => {
    let current = true;
    void (async () => {
      try {
        if (hasNewer(known.current, lastAt)) {
          const newest = await page(null);
          if (!current) return;
          setState((before) => withNewest(before, newest));
          setFailure(null);
        }
        if (unread > 0) {
          await browserApi(`/notify/conversations/${id}/read`, { method: "POST" });
          if (current) changed.current();
        }
      } catch (error) {
        if (current && !known.current) setFailure(error as Error);
      }
    })();
    return () => {
      current = false;
    };
  }, [id, lastAt, unread, page, turn]);

  // Where the list is no longer in sight, the focus goes on to the conversation that took its place.
  useEffect(() => {
    if (narrow) heading.current?.focus();
  }, [narrow]);

  const ordered = useMemo(() => inOrder(state?.messages.values() ?? []), [state]);
  useLayoutEffect(() => {
    const box = log.current;
    if (!box) return;
    if (fromEnd.current !== null) box.scrollTop = box.scrollHeight - fromEnd.current;
    else if (follow.current) box.scrollTop = box.scrollHeight;
    fromEnd.current = null;
  }, [ordered]);

  const authors = useMemo(() => ordered.map((message) => message.author).filter((author) => !names.has(author)), [ordered, names]);
  const { names: extra } = useNames(authors);
  const all: Names = useMemo(() => new Map([...extra, ...names]), [extra, names]);

  async function readEarlier() {
    if (!state?.earlier) return;
    setReading(true);
    await run(async () => {
      const older = await page(state.earlier);
      const box = log.current;
      fromEnd.current = box ? box.scrollHeight - box.scrollTop : null;
      setState((before) => (before ? withEarlier(before, older) : before));
    });
    setReading(false);
  }

  const send = (body: string, files: readonly string[]) =>
    run(
      async () => {
        try {
          const sent = await browserApi<Message>(`/notify/conversations/${id}/messages`, { method: "POST", body: { body, files } });
          follow.current = true;
          setState((before) => ({ messages: new Map([...(before?.messages ?? []), [sent.id, sent]]), earlier: before?.earlier ?? null }));
          onChanged();
        } catch (error) {
          if (error instanceof ApiError && error.code === "notify.message_not_allowed") setClosed(true);
          throw error;
        }
      },
      { words: { "notify.message_not_allowed": t("messages.not.allowed"), "notify.message_invalid": t("messages.invalid") } },
    );

  /** Runs what the menu of the conversation offers. */
  const act = (change: () => Promise<unknown>, done: string) => {
    setMenu(null);
    void run(
      async () => {
        await change();
        onChanged();
      },
      { done },
    );
  };

  const remove = useCallback(
    (message: Message) =>
      void run(async () => {
        await browserApi(`/notify/messages/${message.id}`, { method: "DELETE" });
        setState((before) => (before ? { ...before, messages: new Map([...before.messages].filter(([one]) => one !== message.id)) } : before));
        changed.current();
      }),
    [run],
  );

  return (
    <Stack sx={{ blockSize: "100%", minBlockSize: 0 }}>
      <Stack direction="row" spacing={1} sx={{ alignItems: "center", p: 1.5, borderBlockEnd: 1, borderColor: "divider" }}>
        <Tooltip title={t("messages.back")}>
          <IconButton aria-label={t("messages.back")} onClick={onBack} sx={{ display: { md: "none" } }}>
            <Icon name="arrow_back" />
          </IconButton>
        </Tooltip>
        <Box sx={{ flex: 1, minInlineSize: 0 }}>
          <Typography ref={heading} tabIndex={-1} component="h2" variant="h6" noWrap sx={{ outline: "none" }}>
            {title}
          </Typography>
          {conversation.kind === "direct" ? null : (
            <Typography variant="caption" color="text.secondary" component="p" noWrap>
              {conversation.members.map((member) => (member === me ? t("messages.you") : nameOf(member, all, t))).join(", ")}
            </Typography>
          )}
        </Box>
        <Tooltip title={t("messages.options")}>
          <IconButton aria-label={t("messages.options")} aria-haspopup="menu" aria-expanded={menu ? true : undefined} disabled={busy} onClick={(event) => setMenu(event.currentTarget)}>
            <Icon name="more_vert" />
          </IconButton>
        </Tooltip>
        <Menu anchorEl={menu} open={menu !== null} onClose={() => setMenu(null)}>
          <MenuItem onClick={() => act(() => browserApi(`/notify/conversations/${id}/mute`, { method: "PUT", body: { muted: !conversation.muted } }), conversation.muted ? t("messages.unmuted") : t("messages.muted.done"))}>
            <ListItemIcon>
              <Icon name={conversation.muted ? "notifications_active" : "notifications_off"} size="small" />
            </ListItemIcon>
            {conversation.muted ? t("messages.unmute") : t("messages.mute")}
          </MenuItem>
          {other ? (
            <MenuItem
              onClick={() => {
                setMenu(null);
                onBlock(other, !blocked);
              }}
            >
              <ListItemIcon>
                <Icon name={blocked ? "person" : "person_off"} size="small" />
              </ListItemIcon>
              {blocked ? t("messages.unblock") : t("messages.block")}
            </MenuItem>
          ) : null}
          {conversation.kind === "group" ? (
            <MenuItem
              onClick={() =>
                act(async () => {
                  await browserApi(`/notify/conversations/${id}/membership`, { method: "DELETE" });
                  onLeft();
                }, t("messages.left"))
              }
            >
              <ListItemIcon>
                <Icon name="logout" size="small" />
              </ListItemIcon>
              {t("messages.leave")}
            </MenuItem>
          ) : null}
        </Menu>
      </Stack>
      <Box
        ref={log}
        sx={{ flex: 1, minBlockSize: 0, overflowY: "auto", p: 2 }}
        tabIndex={0}
        role="log"
        aria-label={t("messages.of", { title })}
        aria-busy={state === null || reading}
        onScroll={({ currentTarget: box }) => {
          follow.current = box.scrollHeight - box.scrollTop - box.clientHeight < NEAR;
        }}
      >
        {state === null ? (
          <Box sx={{ display: "grid", placeItems: "center", blockSize: "100%" }}>{failure ? <Failure error={failure} onRetry={() => (setFailure(null), setTurn((n) => n + 1))} /> : <Loading label={t("messages.loading")} />}</Box>
        ) : (
          <>
            {state.earlier ? (
              <Box sx={{ textAlign: "center", mb: 1.5 }}>
                <Button variant="text" size="small" busy={reading} onClick={() => void readEarlier()}>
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
                  <MessageBubble key={message.id} message={message} mine={message.author === me} author={conversation.kind !== "direct" && message.author !== me ? nameOf(message.author, all, t) : null} onDelete={remove} />
                ))}
              </Stack>
            )}
          </>
        )}
      </Box>
      <Composer scope={campus} closed={blocked ? t("messages.blocked.closed") : closed ? t("messages.not.allowed") : null} written={written} onWrite={onWrite} onSend={send} />
    </Stack>
  );
}
