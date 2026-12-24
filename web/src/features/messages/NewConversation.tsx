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
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemButton from "@mui/material/ListItemButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Icon, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { FormDialog } from "../shell/FormDialog";
import { useAction } from "../shell/useAction";
import { useRead, useSettled } from "../shell/useRead";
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
  const { busy, run } = useAction();
  const [words, setWords] = useState("");
  const [chosen, setChosen] = useState<readonly Person[]>([]);
  const [title, setTitle] = useState("");
  const asked = useSettled(words.trim());
  const { data: found, reading } = useRead<Person[]>(open ? `/notify/recipients?limit=20&q=${encodeURIComponent(asked)}` : null);

  // Each time it opens it starts empty, before anything can be written in it.
  const [was, setWas] = useState(open);
  if (open !== was) {
    setWas(open);
    setWords("");
    setChosen([]);
    setTitle("");
  }

  const create = () =>
    run(
      async () => {
        const [first] = chosen;
        const body = chosen.length === 1 ? { kind: "direct", account: first?.account } : { kind: "group", title: title.trim(), members: chosen.map((person) => person.account) };
        onOpened(await browserApi<Conversation>("/notify/conversations", { method: "POST", body }), chosen);
      },
      { words: { "notify.message_not_allowed": t("messages.not.allowed"), "notify.conversation_invalid": t("messages.new.invalid") } },
    );

  const listed = (found ?? []).filter((person) => !chosen.some((c) => c.account === person.account));
  const choose = (person: Person) => {
    setChosen([...chosen, person]);
    setWords("");
  };
  return (
    <FormDialog open={open} title={t("messages.new")} submit={t("messages.new.open")} icon="forum" busy={busy} ready={chosen.length > 0 && (chosen.length === 1 || Boolean(title.trim()))} onSubmit={() => void create()} onClose={onClose}>
      {chosen.length ? (
        <Stack direction="row" spacing={0.75} role="group" aria-label={t("messages.new.chosen")} sx={{ flexWrap: "wrap", rowGap: 0.75 }}>
          {chosen.map((person) => (
            <Chip key={person.account} label={person.name || t("messages.unnamed")} onDelete={() => setChosen(chosen.filter((c) => c.account !== person.account))} deleteIcon={<Icon name="close" size="small" label={t("messages.new.remove", { name: person.name || t("messages.unnamed") })} />} />
          ))}
        </Stack>
      ) : null}
      {chosen.length > 1 ? <TextField label={t("messages.new.title")} required value={title} inputProps={{ maxLength: 200 }} onChange={(event) => setTitle(event.target.value)} /> : null}
      <TextField
        label={t("messages.new.find")}
        hint={t("messages.new.find.hint")}
        autoFocus
        value={words}
        onChange={(event) => setWords(event.target.value)}
        onKeyDown={(event) => {
          // While looking for someone, Enter takes the first person found rather than sending the form.
          if (event.key !== "Enter" || !words.trim()) return;
          event.preventDefault();
          if (!reading && asked === words.trim() && listed[0]) choose(listed[0]);
        }}
      />
      {found === undefined ? null : listed.length ? (
        <List aria-label={t("messages.new.people")} dense disablePadding sx={{ maxBlockSize: 260, overflowY: "auto", border: 1, borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)" }}>
          {listed.map((person) => (
            <ListItem key={person.account} disablePadding>
              <ListItemButton onClick={() => choose(person)}>
                <ListItemIcon sx={{ minInlineSize: 36 }}>
                  <Icon name="person_add" size="small" />
                </ListItemIcon>
                <ListItemText primary={person.name || t("messages.unnamed")} />
              </ListItemButton>
            </ListItem>
          ))}
        </List>
      ) : (
        <Typography color="text.secondary" variant="body2" role="status">
          {asked ? t("messages.new.nobody") : chosen.length ? "" : t("messages.new.type")}
        </Typography>
      )}
    </FormDialog>
  );
}
