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

import { useState } from "react";

import { TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { FormDialog } from "../shell/FormDialog";
import { PeopleChooser } from "../shell/PeopleChooser";
import { useAction } from "../shell/useAction";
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
  const [chosen, setChosen] = useState<readonly Person[]>([]);
  const [title, setTitle] = useState("");

  // Each time it opens it starts empty, before anything can be written in it.
  const [was, setWas] = useState(open);
  if (open !== was) {
    setWas(open);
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

  return (
    <FormDialog open={open} title={t("messages.new")} submit={t("messages.new.open")} icon="forum" busy={busy} ready={chosen.length > 0 && (chosen.length === 1 || Boolean(title.trim()))} onSubmit={() => void create()} onClose={onClose}>
      <PeopleChooser
        chosen={chosen}
        onChoose={setChosen}
        find={(words) => `/notify/recipients?limit=20&q=${encodeURIComponent(words)}`}
        label={t("messages.new.find")}
        hint={t("messages.new.find.hint")}
        nobody={t("messages.new.nobody")}
        before={t("messages.new.type")}
        autoFocus
      >
        {chosen.length > 1 ? <TextField label={t("messages.new.title")} required value={title} inputProps={{ maxLength: 200 }} onChange={(event) => setTitle(event.target.value)} /> : null}
      </PeopleChooser>
    </FormDialog>
  );
}
