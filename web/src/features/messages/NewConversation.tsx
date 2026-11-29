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
 * A new conversation: the people the reader may write to are found by name and chosen; one of them opens the
 * conversation with that person, several a group that needs a title.
 */

import Chip from "@mui/material/Chip";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import List from "@mui/material/List";
import ListItemButton from "@mui/material/ListItemButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Button, Icon, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";
import type { Conversation, Person } from "./types";

/** The props of `NewConversation`. */
export interface NewConversationProps {
  readonly open: boolean;
  /** The conversation that was opened, with the people chosen for it. */
  readonly onOpened: (conversation: Conversation, people: readonly Person[]) => void;
  readonly onClose: () => void;
}

/** `<NewConversation open={adding} onOpened={show} onClose={close} />` */
export function NewConversation({ open, onOpened, onClose }: NewConversationProps) {
  const { t } = useI18n();
  const toast = useToast();
  const [words, setWords] = useState("");
  const [found, setFound] = useState<readonly Person[] | null>(null);
  const [chosen, setChosen] = useState<readonly Person[]>([]);
  const [title, setTitle] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!open) return undefined;
    let stale = false;
    const timer = window.setTimeout(
      () => {
        browserApi<Person[]>(`/notify/recipients?limit=20&q=${encodeURIComponent(words.trim())}`)
          .then((people) => {
            if (!stale) setFound(people);
          })
          .catch(() => {
            if (!stale) setFound([]);
          });
      },
      words ? 250 : 0,
    );
    return () => {
      stale = true;
      window.clearTimeout(timer);
    };
  }, [open, words]);

  function close() {
    if (busy) return;
    setWords("");
    setChosen([]);
    setTitle("");
    setFound(null);
    onClose();
  }

  async function create() {
    const first = chosen[0];
    if (!first) return;
    setBusy(true);
    try {
      const body = chosen.length === 1 ? { kind: "direct", account: first.account } : { kind: "group", title: title.trim(), members: chosen.map((person) => person.account) };
      const opened = await browserApi<Conversation>("/notify/conversations", { method: "POST", body });
      setBusy(false);
      onOpened(opened, chosen);
      setWords("");
      setChosen([]);
      setTitle("");
      setFound(null);
    } catch (error) {
      const code = error instanceof ApiError ? error.code : "";
      toast(code === "notify.message_not_allowed" ? t("messages.not.allowed") : code === "notify.conversation_invalid" ? t("messages.new.invalid") : t("error.generic"), "danger");
      setBusy(false);
    }
  }

  const listed = (found ?? []).filter((person) => !chosen.some((c) => c.account === person.account));
  return (
    <Dialog open={open} onClose={close} fullWidth maxWidth="sm">
      <DialogTitle>{t("messages.new")}</DialogTitle>
      <DialogContent>
        <Stack spacing={2} sx={{ pt: 1 }}>
          {chosen.length ? (
            <Stack direction="row" spacing={0.75} role="group" aria-label={t("messages.new.chosen")} sx={{ flexWrap: "wrap", rowGap: 0.75 }}>
              {chosen.map((person) => (
                <Chip key={person.account} label={person.name || t("messages.unnamed")} onDelete={() => setChosen(chosen.filter((c) => c.account !== person.account))} deleteIcon={<Icon name="close" size="small" label={t("messages.new.remove", { name: person.name || t("messages.unnamed") })} />} />
              ))}
            </Stack>
          ) : null}
          {chosen.length > 1 ? <TextField label={t("messages.new.title")} required value={title} inputProps={{ maxLength: 200 }} onChange={(event) => setTitle(event.target.value)} /> : null}
          <TextField label={t("messages.new.find")} hint={t("messages.new.find.hint")} autoFocus value={words} onChange={(event) => setWords(event.target.value)} />
          {found === null ? null : listed.length ? (
            <List aria-label={t("messages.new.people")} dense disablePadding sx={{ maxBlockSize: 260, overflowY: "auto", border: 1, borderColor: "divider", borderRadius: 2 }}>
              {listed.map((person) => (
                <ListItemButton key={person.account} onClick={() => setChosen([...chosen, person])}>
                  <ListItemIcon sx={{ minInlineSize: 36 }}>
                    <Icon name="person_add" size="small" />
                  </ListItemIcon>
                  <ListItemText primary={person.name || t("messages.unnamed")} />
                </ListItemButton>
              ))}
            </List>
          ) : (
            <Typography color="text.secondary" variant="body2" role="status">
              {words.trim() ? t("messages.new.nobody") : chosen.length ? "" : t("messages.new.type")}
            </Typography>
          )}
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="text" disabled={busy} onClick={close}>
          {t("changes.discard")}
        </Button>
        <Button variant="filled" icon="forum" busy={busy} disabled={chosen.length === 0 || (chosen.length > 1 && !title.trim())} onClick={() => void create()}>
          {t("messages.new.open")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
