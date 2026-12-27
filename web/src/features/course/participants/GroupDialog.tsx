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
 * What a group or a set of groups is called: a new one, or one there is. A group may also say what it is for and who
 * sees it.
 */

import { useState } from "react";

import { SelectField, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { GROUP_VISIBILITIES, type GroupSetView, type GroupView } from "./types";

/** What the dialog is open for: a new group or set when there is none yet, or the one that changes. */
export type Named = { readonly kind: "group"; readonly one?: GroupView } | { readonly kind: "set"; readonly one?: GroupSetView };

/** The words of each kind. */
const WORDS = {
  group: { add: "participants.groups.add", added: "participants.groups.added", edit: "participants.groups.edit.of", saved: "participants.groups.saved" },
  set: { add: "participants.sets.add", added: "participants.sets.added", edit: "participants.sets.edit.of", saved: "participants.sets.saved" },
} as const;

/** `{named ? <GroupDialog key={…} course={id} named={named} onClose={close} /> : null}`: it holds what is written while it is there. */
export function GroupDialog({ course, named, onClose }: { readonly course: string; readonly named: Named; readonly onClose: () => void }) {
  const { t } = useI18n();
  const taken = t("participants.groups.taken");
  const { busy, run, problems, forget } = useAction({
    refresh: true,
    words: { "courses.group_name_taken": taken, "courses.group_set_name_taken": taken },
    stale: t("participants.groups.stale"),
    otherwise: t("participants.groups.failed"),
  });
  const { kind, one } = named;
  const group = named.kind === "group" ? named.one : undefined;
  const [name, setName] = useState(one?.name ?? "");
  const [description, setDescription] = useState(group?.description ?? "");
  const [visibility, setVisibility] = useState<string>(group?.visibility ?? GROUP_VISIBILITIES[0]);
  const words = WORDS[kind];

  const save = () => {
    const fields = { name: name.trim(), code: one?.code ?? null };
    const body = kind === "set" ? fields : { ...fields, description: description.trim() || null, section: group?.section ?? null, visibility };
    const place = kind === "set" ? "group-sets" : "groups";
    void run(
      async () => {
        await (one
          ? browserApi(`/courses/${place}/${one.id}`, { method: "PUT", body, headers: group ? versioned(group.version) : {} })
          : browserApi(`/courses/courses/${course}/${place}`, { method: "POST", body }));
        onClose();
      },
      { done: t(one ? words.saved : words.added) },
    );
  };

  return (
    <FormDialog
      open
      title={one ? t(words.edit, { name: one.name }) : t(words.add)}
      submit={t(one ? "participants.groups.save" : "participants.groups.create")}
      icon={one ? "check" : "add"}
      maxWidth="xs"
      busy={busy}
      ready={Boolean(name.trim())}
      onSubmit={save}
      onClose={onClose}
    >
      <TextField label={t("participants.groups.name")} required autoFocus value={name} error={problems["name"]} onChange={(event) => (forget("name"), setName(event.target.value))} />
      {kind === "group" ? (
        <>
          <TextField label={t("participants.groups.description")} multiline minRows={2} value={description} error={problems["description"]} onChange={(event) => (forget("description"), setDescription(event.target.value))} />
          <SelectField
            label={t("participants.groups.visibility")}
            hint={t("participants.groups.visibility.hint")}
            width="long"
            value={visibility}
            onChange={setVisibility}
            options={GROUP_VISIBILITIES.map((value) => ({ value, label: t(`participants.groups.visibility.${value}`) }))}
          />
        </>
      ) : null}
    </FormDialog>
  );
}
