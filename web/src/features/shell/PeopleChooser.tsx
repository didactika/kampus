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
 * People found by name and chosen, for a form: those chosen as chips that are taken away again, and a field that finds
 * the others. Who may be found is what the address it reads answers.
 */

import Chip from "@mui/material/Chip";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemButton from "@mui/material/ListItemButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { type ReactNode, useState } from "react";

import { Icon, TextField } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { useRead, useSettled } from "./useRead";

/** Somebody who may be chosen. */
export interface Choosable {
  readonly account: string;
  readonly name: string;
}

/** The props of `PeopleChooser`. */
export interface PeopleChooserProps<P extends Choosable> {
  readonly chosen: readonly P[];
  readonly onChoose: (people: readonly P[]) => void;
  /** Where the people of some words are read, or nothing while they are not looked for. */
  readonly find: (words: string) => string | null;
  /** What the field that finds them is for, and who is found. */
  readonly label: string;
  readonly hint?: string;
  /** What is said when nobody has the name written, and before anything is written when nobody is found then. */
  readonly nobody: string;
  readonly before?: string;
  readonly error?: string;
  readonly autoFocus?: boolean;
  /** What stands between those chosen and the field. */
  readonly children?: ReactNode;
}

/** `<PeopleChooser chosen={people} onChoose={setPeople} find={(words) => address(words)} label="Find a person" nobody="Nobody has that name." />` */
export function PeopleChooser<P extends Choosable>({ chosen, onChoose, find, label, hint, nobody, before, error, autoFocus = false, children }: PeopleChooserProps<P>) {
  const { t } = useI18n();
  const [words, setWords] = useState("");
  const asked = useSettled(words.trim());
  const { data: found, reading } = useRead<P[]>(find(asked));
  const nameOf = (person: P) => person.name || t("messages.unnamed");
  const listed = (found ?? []).filter((person) => !chosen.some((one) => one.account === person.account));
  const choose = (person: P) => {
    onChoose([...chosen, person]);
    setWords("");
  };
  return (
    <>
      {chosen.length ? (
        <Stack direction="row" spacing={0.75} role="group" aria-label={t("people.chosen")} sx={{ flexWrap: "wrap", rowGap: 0.75 }}>
          {chosen.map((person) => (
            <Chip key={person.account} label={nameOf(person)} onDelete={() => onChoose(chosen.filter((one) => one.account !== person.account))} deleteIcon={<Icon name="close" size="small" label={t("people.remove", { name: nameOf(person) })} />} />
          ))}
        </Stack>
      ) : null}
      {children}
      <TextField
        label={label}
        hint={hint}
        error={error}
        autoFocus={autoFocus}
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
        <List aria-label={t("people.found")} dense disablePadding sx={{ maxBlockSize: 260, overflowY: "auto", border: 1, borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)" }}>
          {listed.map((person) => (
            <ListItem key={person.account} disablePadding>
              <ListItemButton onClick={() => choose(person)}>
                <ListItemIcon sx={{ minInlineSize: 36 }}>
                  <Icon name="person_add" size="small" />
                </ListItemIcon>
                <ListItemText primary={nameOf(person)} />
              </ListItemButton>
            </ListItem>
          ))}
        </List>
      ) : (
        <Typography color="text.secondary" variant="body2" role="status">
          {asked ? nobody : chosen.length ? "" : before}
        </Typography>
      )}
    </>
  );
}
