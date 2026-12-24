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

/** Puts participants of a course in one of its groups: they are found by name, chosen one by one and added together. */

import Checkbox from "@mui/material/Checkbox";
import Chip from "@mui/material/Chip";
import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Icon, TextField } from "@kampus/ui";

import { explain } from "../../../api/explain";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useRead, useSettled } from "../../shell/useRead";
import { EVERYONE, type GroupView, once, peopleAddress, type PeoplePage } from "./types";

/** How many people a search lists. */
const SHOWN = 25;

/** The props of `MembersDialog`. */
export interface MembersDialogProps {
  readonly course: string;
  /** The group they are added to, or null while closed. */
  readonly group: GroupView | null;
  readonly busy: boolean;
  readonly onAdd: (group: GroupView, accounts: readonly string[]) => void;
  readonly onClose: () => void;
}

/** `<MembersDialog course={id} group={group} busy={busy} onAdd={join} onClose={close} />` */
export function MembersDialog({ course, group, busy, onAdd, onClose }: MembersDialogProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const [chosen, setChosen] = useState<ReadonlyMap<string, string>>(new Map());
  const asked = useSettled(query);
  const { data, failure } = useRead<PeoplePage>(group ? peopleAddress(course, { ...EVERYONE, q: asked })(SHOWN) : null);
  const inside = new Set(group?.members.map((member) => member.account));
  const found = once(data?.items ?? []).filter((person) => !inside.has(person.account));
  const toggle = (account: string, name: string) =>
    setChosen((now) => {
      const next = new Map(now);
      if (!next.delete(account)) next.set(account, name);
      return next;
    });
  const close = () => {
    setQuery("");
    setChosen(new Map());
    onClose();
  };
  return (
    <FormDialog
      open={group !== null}
      title={t("participants.groups.add.to", { name: group?.name ?? "" })}
      submit={t("participants.groups.add.do", { n: chosen.size })}
      icon="group_add"
      busy={busy}
      ready={chosen.size > 0}
      onSubmit={() => {
        if (group) onAdd(group, [...chosen.keys()]);
        close();
      }}
      onClose={close}
    >
      <TextField label={t("participants.search")} type="search" width="long" autoFocus value={query} onChange={(event) => setQuery(event.target.value)} />
      {chosen.size ? (
        <Stack direction="row" useFlexGap spacing={1} role="group" aria-label={t("participants.enrol.chosen")} sx={{ flexWrap: "wrap" }}>
          {[...chosen].map(([account, name]) => (
            <Chip key={account} label={name} onDelete={() => toggle(account, name)} deleteIcon={<Icon name="close" size="small" label={t("list.remove.of", { name })} />} />
          ))}
        </Stack>
      ) : null}
      <Stack component="ul" aria-label={t("participants.groups.people")} sx={{ listStyle: "none", m: 0, p: 0, maxBlockSize: 320, overflow: "auto" }}>
        {found.map((person) => (
          <li key={person.account}>
            <FormControlLabel control={<Checkbox checked={chosen.has(person.account)} onChange={() => toggle(person.account, person.name)} />} label={person.name} />
          </li>
        ))}
      </Stack>
      {data && !found.length ? <Typography color="text.secondary" role="status">{t("participants.none.found")}</Typography> : null}
      {failure ? <Typography color="error" role="alert">{explain(t, failure)}</Typography> : null}
      {data && data.total > SHOWN ? <Typography variant="body2" color="text.secondary">{t("participants.groups.more", { n: data.total })}</Typography> : null}
    </FormDialog>
  );
}
