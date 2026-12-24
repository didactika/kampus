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
 * The messages of a person: their conversations at one side and the one that is open at the other, or one at a time
 * where both do not fit; a new conversation is opened from here, and the people they blocked are listed. The
 * conversation open is in the address, so going back leaves it before leaving the page.
 */

import Box from "@mui/material/Box";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Paper from "@mui/material/Paper";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useSearchParams } from "next/navigation";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { Button, Row, RowList } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { useUnread } from "../notifications/Unread";
import { EmptyState } from "../shell/EmptyState";
import { useAction } from "../shell/useAction";
import { usePolling } from "../shell/usePolling";
import type { Written } from "./Composer";
import { ConversationList } from "./ConversationList";
import { NewConversation } from "./NewConversation";
import { useNames } from "./people";
import { Thread } from "./Thread";
import { nameOf, type Conversation, type Page } from "./types";

/**
 * How many conversations a page reads, and every how long the list is read again, in milliseconds. The list says which
 * conversations hold something new, so the messages of the one open are read only then.
 */
const PAGE = 30;
const EVERY = 10_000;

/** The parameter of the address that holds the conversation open. */
const OPEN = "c";

/** The props of `Messages`. */
export interface MessagesProps {
  /** The account of the reader and their campus. */
  readonly me: string;
  readonly campus: string;
  /** The first conversations, read on the server. */
  readonly initial: Page<Conversation>;
  /** The people the reader blocked. */
  readonly blocked: readonly string[];
}

/** `<Messages me={account.id} campus={account.campus} initial={page} blocked={blocks} />` */
export function Messages({ me, campus, initial, blocked: blockedAtFirst }: MessagesProps) {
  const { t } = useI18n();
  const { busy, run } = useAction();
  const open = useSearchParams().get(OPEN);
  const [conversations, setConversations] = useState<readonly Conversation[]>(initial.items);
  const [next, setNext] = useState<string | null>(initial.next);
  const [blocked, setBlocked] = useState<readonly string[]>(blockedAtFirst);
  const [adding, setAdding] = useState(false);
  const [listing, setListing] = useState(false);
  /** What is being written in each conversation, kept while the page is open. */
  const written = useRef(new Map<string, Written>());

  const reload = useCallback(async () => {
    const page = await browserApi<Page<Conversation>>(`/notify/conversations?limit=${PAGE}`);
    const fresh = new Set(page.items.map((c) => c.id));
    setConversations((known) => [...page.items, ...known.filter((c) => !fresh.has(c.id))]);
  }, []);
  usePolling(reload, EVERY);
  const { look } = useUnread();
  const changed = useCallback(() => {
    look();
    void reload().catch(() => undefined);
  }, [look, reload]);

  const show = useCallback(
    (id: string | null) => {
      const address = id ? `?${OPEN}=${id}` : window.location.pathname;
      // Opening one from the list is a step the person goes back from; changing from one to another is not.
      if (id && !open) window.history.pushState(null, "", address);
      else window.history.replaceState(null, "", address);
    },
    [open],
  );

  // The conversation the address asks for may be older than those read.
  const missing = open !== null && !conversations.some((c) => c.id === open) ? open : null;
  useEffect(() => {
    if (!missing) return undefined;
    let current = true;
    browserApi<Conversation>(`/notify/conversations/${missing}`).then(
      (found) => current && setConversations((known) => (known.some((c) => c.id === found.id) ? known : [...known, found])),
      () => current && show(null),
    );
    return () => {
      current = false;
    };
  }, [missing, show]);

  const accounts = useMemo(() => [...conversations.flatMap((c) => c.members), ...blocked], [conversations, blocked]);
  const { names, add } = useNames(accounts);

  const block = (account: string, on: boolean) =>
    void run(
      async () => {
        await browserApi(`/notify/blocks/${account}`, { method: on ? "PUT" : "DELETE" });
        setBlocked((list) => [...list.filter((a) => a !== account), ...(on ? [account] : [])]);
      },
      { done: on ? t("messages.blocked.done") : t("messages.unblocked") },
    );

  const more = () =>
    run(async () => {
      const page = await browserApi<Page<Conversation>>(`/notify/conversations?limit=${PAGE}&after=${encodeURIComponent(next ?? "")}`);
      setConversations((known) => [...known, ...page.items.filter((c) => !known.some((k) => k.id === c.id))]);
      setNext(page.next);
    });

  const current = conversations.find((c) => c.id === open) ?? null;
  const other = current?.kind === "direct" ? current.members.find((member) => member !== me) : undefined;
  return (
    <>
      <Paper variant="outlined" sx={{ borderRadius: "var(--k-shape-large)", overflow: "hidden", display: "grid", gridTemplateColumns: { xs: "minmax(0, 1fr)", md: "minmax(260px, 340px) minmax(0, 1fr)" }, blockSize: { xs: "calc(100dvh - 220px)", md: "calc(100dvh - 260px)" }, minBlockSize: 420 }}>
        <Stack sx={{ display: { xs: current ? "none" : "flex", md: "flex" }, minBlockSize: 0, borderInlineEnd: { md: 1 }, borderColor: { md: "divider" } }}>
          <Stack direction="row" spacing={1} sx={{ p: 1.5, alignItems: "center", flexWrap: "wrap", rowGap: 1 }}>
            <Button variant="filled" icon="add" onClick={() => setAdding(true)}>
              {t("messages.new")}
            </Button>
            {blocked.length ? (
              <Button variant="text" icon="person_off" onClick={() => setListing(true)}>
                {t("messages.blocked", { n: blocked.length })}
              </Button>
            ) : null}
          </Stack>
          <Box sx={{ flex: 1, minBlockSize: 0, overflowY: "auto", px: 1, pb: 1 }}>
            {conversations.length ? (
              <>
                <ConversationList conversations={conversations} me={me} names={names} open={open} onOpen={(conversation) => show(conversation.id)} />
                {next ? (
                  <Box sx={{ textAlign: "center", py: 1 }}>
                    <Button variant="text" size="small" busy={busy} onClick={() => void more()}>
                      {t("messages.more")}
                    </Button>
                  </Box>
                ) : null}
              </>
            ) : (
              <Box sx={{ display: { md: "none" } }}>
                <EmptyState compact icon="forum" message={t("messages.none")} />
              </Box>
            )}
          </Box>
        </Stack>
        <Box sx={{ display: { xs: current ? "block" : "none", md: "block" }, minBlockSize: 0, minInlineSize: 0 }}>
          {current ? (
            <Thread
              key={current.id}
              conversation={current}
              me={me}
              names={names}
              campus={campus}
              blocked={other ? blocked.includes(other) : false}
              written={written.current.get(current.id)}
              onWrite={(draft) => written.current.set(current.id, draft)}
              onChanged={changed}
              onLeft={() => {
                setConversations((known) => known.filter((c) => c.id !== current.id));
                show(null);
              }}
              onBlock={block}
              onBack={() => show(null)}
            />
          ) : (
            <Box sx={{ display: "grid", placeItems: "center", blockSize: "100%", p: 3 }}>
              <EmptyState icon="forum" message={conversations.length ? t("messages.choose") : t("messages.none")} />
            </Box>
          )}
        </Box>
      </Paper>
      <NewConversation
        open={adding}
        onClose={() => setAdding(false)}
        onOpened={(conversation, people) => {
          add(new Map(people.map((person) => [person.account, person.name])));
          setConversations((known) => [conversation, ...known.filter((c) => c.id !== conversation.id)]);
          setAdding(false);
          show(conversation.id);
        }}
      />
      <Dialog open={listing && blocked.length > 0} onClose={() => setListing(false)} fullWidth maxWidth="xs">
        <DialogTitle>{t("messages.blocked.title")}</DialogTitle>
        <DialogContent>
          <Typography color="text.secondary" variant="body2" sx={{ mb: 1.5 }}>
            {t("messages.blocked.lead")}
          </Typography>
          <RowList label={t("messages.blocked.title")}>
            {blocked.map((account) => (
              <Row
                key={account}
                icon="person_off"
                title={nameOf(account, names, t)}
                actions={
                  <Button variant="text" size="small" disabled={busy} aria-label={t("messages.unblock.of", { name: nameOf(account, names, t) })} onClick={() => block(account, false)}>
                    {t("messages.unblock")}
                  </Button>
                }
              />
            ))}
          </RowList>
        </DialogContent>
        <DialogActions>
          <Button variant="text" onClick={() => setListing(false)}>
            {t("action.close")}
          </Button>
        </DialogActions>
      </Dialog>
    </>
  );
}
