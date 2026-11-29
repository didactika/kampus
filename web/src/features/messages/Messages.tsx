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
 * where both do not fit; a new conversation is opened from here, and the people they blocked are listed.
 */

import Box from "@mui/material/Box";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Paper from "@mui/material/Paper";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useCallback, useEffect, useMemo, useState } from "react";

import { Button, Row, RowList, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { EmptyState } from "../shell/EmptyState";
import { ConversationList } from "./ConversationList";
import { NewConversation } from "./NewConversation";
import { Thread } from "./Thread";
import { nameOf, namesOf, type Conversation, type Names, type Page } from "./types";

/** How many conversations a page reads, and every how long the list is read again. */
const PAGE = 30;
const EVERY = 20_000;

/** The props of `Messages`. */
export interface MessagesProps {
  /** The account of the reader and their campus. */
  readonly me: string;
  readonly campus: string;
  /** The first conversations, read on the server. */
  readonly initial: Page<Conversation>;
  /** The people the reader blocked. */
  readonly blocked: readonly string[];
  /** The conversation the address asks for. */
  readonly open?: string;
}

/** `<Messages me={account.id} campus={account.campus} initial={page} blocked={blocks} />` */
export function Messages({ me, campus, initial, blocked: blockedAtFirst, open: asked }: MessagesProps) {
  const { t } = useI18n();
  const toast = useToast();
  const [conversations, setConversations] = useState<readonly Conversation[]>(initial.items);
  const [next, setNext] = useState<string | null>(initial.next);
  const [names, setNames] = useState<Names>(new Map());
  const [blocked, setBlocked] = useState<readonly string[]>(blockedAtFirst);
  const [open, setOpen] = useState<string | null>(asked ?? null);
  const [adding, setAdding] = useState(false);
  const [listing, setListing] = useState(false);

  const reload = useCallback(() => {
    browserApi<Page<Conversation>>(`/notify/conversations?limit=${PAGE}`)
      .then((page) => {
        setConversations((known) => {
          const fresh = new Set(page.items.map((c) => c.id));
          return [...page.items, ...known.filter((c) => !fresh.has(c.id))];
        });
      })
      .catch(() => undefined);
  }, []);

  useEffect(() => {
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") reload();
    }, EVERY);
    return () => window.clearInterval(timer);
  }, [reload]);

  // The conversation the address asks for may be older than the first ones read.
  useEffect(() => {
    if (!asked || initial.items.some((c) => c.id === asked)) return undefined;
    let stale = false;
    browserApi<Conversation>(`/notify/conversations/${asked}`)
      .then((found) => {
        if (!stale) setConversations((known) => (known.some((c) => c.id === found.id) ? known : [...known, found]));
      })
      .catch(() => {
        if (!stale) setOpen(null);
      });
    return () => {
      stale = true;
    };
  }, [asked, initial]);

  const unnamed = useMemo(() => [...new Set([...conversations.flatMap((c) => c.members), ...blocked])].filter((account) => !names.has(account)), [conversations, blocked, names]);
  useEffect(() => {
    if (unnamed.length === 0) return undefined;
    let stale = false;
    namesOf(unnamed)
      .then((found) => {
        if (stale) return;
        setNames((known) => {
          const merged = new Map(known);
          for (const account of unnamed) merged.set(account, found.get(account) ?? "");
          return merged;
        });
      })
      .catch(() => undefined);
    return () => {
      stale = true;
    };
  }, [unnamed]);

  function show(id: string | null) {
    setOpen(id);
    window.history.replaceState(null, "", id ? `?c=${id}` : window.location.pathname);
  }

  const block = useCallback(
    async (account: string, on: boolean) => {
      try {
        await browserApi(`/notify/blocks/${account}`, { method: on ? "PUT" : "DELETE" });
        setBlocked((list) => (on ? [...list.filter((a) => a !== account), account] : list.filter((a) => a !== account)));
        toast(on ? t("messages.blocked.done") : t("messages.unblocked"), "success");
      } catch {
        toast(t("error.generic"), "danger");
      }
    },
    [t, toast],
  );

  const current = conversations.find((c) => c.id === open) ?? null;
  const other = current?.kind === "direct" ? current.members.find((member) => member !== me) : undefined;
  return (
    <>
      <Paper variant="outlined" sx={{ borderRadius: 3, overflow: "hidden", display: "grid", gridTemplateColumns: { xs: "1fr", md: "minmax(260px, 340px) 1fr" }, blockSize: { xs: "calc(100dvh - 220px)", md: "calc(100dvh - 260px)" }, minBlockSize: 420 }}>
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
                    <Button
                      variant="text"
                      size="small"
                      onClick={() =>
                        void browserApi<Page<Conversation>>(`/notify/conversations?limit=${PAGE}&after=${encodeURIComponent(next)}`)
                          .then((page) => {
                            setConversations((known) => [...known, ...page.items.filter((c) => !known.some((k) => k.id === c.id))]);
                            setNext(page.next);
                          })
                          .catch(() => toast(t("error.generic"), "danger"))
                      }
                    >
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
              onChanged={reload}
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
          setNames((known) => {
            const merged = new Map(known);
            for (const person of people) merged.set(person.account, person.name);
            return merged;
          });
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
                  <Button variant="text" size="small" aria-label={t("messages.unblock.of", { name: nameOf(account, names, t) })} onClick={() => void block(account, false)}>
                    {t("messages.unblock")}
                  </Button>
                }
              />
            ))}
          </RowList>
        </DialogContent>
        <DialogActions>
          <Button variant="text" onClick={() => setListing(false)}>
            {t("calendar.close")}
          </Button>
        </DialogActions>
      </Dialog>
    </>
  );
}
