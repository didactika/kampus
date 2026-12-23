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
 * The form of an entry: its title, where it goes, when it starts and ends, whether it lasts whole days and how it
 * repeats. One occurrence of an entry that repeats only takes another title and other moments.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";

import { Button, SelectField, type SelectOption, TextField } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { FormDialog } from "../shell/FormDialog";
import { REPEATS, type Repeat } from "./dates";
import { complete, momentsOf, withAllDay, type Draft } from "./draft";

/** The props of `EntryDialog`. */
export interface EntryDialogProps {
  /** What is being written; none when the form is closed. */
  readonly draft: Draft | null;
  /** The calendars a new entry may go in: the person's own and those they manage. */
  readonly calendars: readonly SelectOption[];
  readonly busy: boolean;
  /** What the server said is wrong with each field, by its name in the request, and how to forget it. */
  readonly problems?: Readonly<Record<string, string>>;
  readonly onForget?: (field: string) => void;
  readonly onChange: (draft: Draft) => void;
  readonly onSave: (draft: Draft) => void;
  readonly onClose: () => void;
}

/** `<EntryDialog draft={draft} calendars={options} busy={busy} onChange={setDraft} onSave={save} onClose={close} />` */
export function EntryDialog({ draft, calendars, busy, problems = {}, onForget, onChange, onSave, onClose }: EntryDialogProps) {
  const { t } = useI18n();
  const title = draft?.kind === "new" ? t("calendar.entry.add") : draft?.kind === "occurrence" ? t("calendar.occurrence.change") : t("calendar.entry.change");
  const moments = draft ? momentsOf(draft) : null;
  const backwards = moments !== null && moments.ends.getTime() <= moments.starts.getTime();
  const whole = draft?.kind !== "occurrence";
  return (
    <FormDialog
      open={draft !== null}
      title={title}
      lead={draft?.kind === "occurrence" ? t("calendar.occurrence.lead") : undefined}
      submit={t("calendar.entry.save")}
      busy={busy}
      ready={draft !== null && complete(draft)}
      onSubmit={() => draft && onSave(draft)}
      onClose={onClose}
    >
      {draft ? (
        <>
          <TextField label={t("calendar.entry.title")} required autoFocus value={draft.title} inputProps={{ maxLength: 255 }} error={problems["title"]} onChange={(event) => (onForget?.("title"), onChange({ ...draft, title: event.target.value }))} />
          {draft.kind === "new" && calendars.length > 1 ? <SelectField label={t("calendar.entry.calendar")} width="long" value={draft.calendar} onChange={(value) => onChange({ ...draft, calendar: value })} options={calendars} /> : null}
          {whole ? <FormControlLabel control={<Switch checked={draft.allDay} onChange={(event) => onChange(withAllDay(draft, event.target.checked))} />} label={t("calendar.entry.allday")} /> : null}
          <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
            <TextField label={t("calendar.entry.starts")} required width="medium" type={draft.allDay ? "date" : "datetime-local"} value={draft.starts} onChange={(event) => onChange({ ...draft, starts: event.target.value })} />
            <TextField
              label={draft.allDay ? t("calendar.entry.ends.day") : t("calendar.entry.ends")}
              required
              width="medium"
              type={draft.allDay ? "date" : "datetime-local"}
              value={draft.ends}
              error={backwards ? t("calendar.entry.backwards") : problems["ends_at"]}
              onChange={(event) => onChange({ ...draft, ends: event.target.value })}
            />
          </Stack>
          {whole ? (
            draft.rule ? (
              <Stack spacing={1}>
                <Typography color="text.secondary">{t("calendar.entry.rule.kept")}</Typography>
                <div>
                  <Button variant="text" icon="event_busy" onClick={() => onChange({ ...draft, rule: null, repeat: "", until: "" })}>
                    {t("calendar.entry.rule.drop")}
                  </Button>
                </div>
              </Stack>
            ) : (
              <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
                <SelectField label={t("calendar.entry.repeat")} width="medium" value={draft.repeat} onChange={(value) => onChange({ ...draft, repeat: value as Repeat, until: value ? draft.until : "" })} options={REPEATS.map((repeat) => ({ value: repeat, label: t(`calendar.repeat.${repeat || "never"}`) }))} />
                {draft.repeat ? <TextField label={t("calendar.entry.until")} hint={t("calendar.entry.until.hint")} width="medium" type="date" value={draft.until} onChange={(event) => onChange({ ...draft, until: event.target.value })} /> : null}
              </Stack>
            )
          ) : null}
          {whole ? <TextField label={t("calendar.entry.description")} multiline minRows={2} value={draft.description} inputProps={{ maxLength: 2000 }} onChange={(event) => onChange({ ...draft, description: event.target.value })} /> : null}
        </>
      ) : null}
    </FormDialog>
  );
}
