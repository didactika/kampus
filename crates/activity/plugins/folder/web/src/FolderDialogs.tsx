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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The dialogs of whoever keeps the files of a folder: adding files, naming a file or a folder, and choosing its place. */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import { useEffect, useId, useState } from "react";

import { Button, SelectField, TextField } from "@kampus/ui";
import { FormDialog, UploadField, useI18n } from "@kampus/web/host/client";

import type { Entry } from "./tree";

/** The area where the files of a folder are sent. */
const AREA = "activity_folder.files";

/** The folders to choose from, by their path. */
function usePlaces(paths: readonly string[]) {
  const { t } = useI18n();
  return paths.map((path) => ({ value: path, label: path ? path.split("/").join(" / ") : t("activity_folder.first") }));
}

/** The props of `AddFiles`. */
export interface AddFilesProps {
  readonly open: boolean;
  readonly entries: readonly Entry[];
  /** Where the files go, until another place is chosen. */
  readonly folder: string;
  readonly scope: string;
  readonly onAdded: (folder: string, file: string) => void;
  readonly onClose: () => void;
}

/** Files are added as soon as each arrives, to the folder chosen then. */
export function AddFiles({ open, entries, folder, scope, onAdded, onClose }: AddFilesProps) {
  const { t } = useI18n();
  const heading = useId();
  const [place, setPlace] = useState(folder);
  useEffect(() => {
    if (open) setPlace(folder);
  }, [open, folder]);
  const places = usePlaces(["", ...entries.filter((one) => !one.file).map((one) => one.path)]);
  return (
    <Dialog open={open} onClose={onClose} aria-labelledby={heading} fullWidth maxWidth="sm">
      <DialogTitle id={heading}>{t("activity_folder.add")}</DialogTitle>
      <DialogContent>
        <Stack spacing={2} sx={{ pt: 1 }}>
          {places.length > 1 ? <SelectField label={t("activity_folder.place")} value={place} options={places} onChange={setPlace} /> : null}
          <UploadField area={AREA} scope={scope} label={t("activity_folder.add")} multiple onUploaded={(file) => onAdded(place, file.id)} />
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="filled" onClick={onClose}>
          {t("activity_folder.add.done")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}

/** The props of `NameDialog`. */
export interface NameDialogProps {
  readonly open: boolean;
  readonly title: string;
  /** The name it has now. */
  readonly name: string;
  readonly submit: string;
  /** What is wrong with the name sent. */
  readonly problem?: string;
  readonly busy: boolean;
  readonly onChange: () => void;
  readonly onName: (name: string) => void;
  readonly onClose: () => void;
}

/** Writes the name of a file or a folder. */
export function NameDialog({ open, title, name, submit, problem, busy, onChange, onName, onClose }: NameDialogProps) {
  const { t } = useI18n();
  const [draft, setDraft] = useState(name);
  useEffect(() => {
    if (open) setDraft(name);
  }, [open, name]);
  const written = draft.trim();
  return (
    <FormDialog open={open} title={title} submit={submit} busy={busy} ready={written !== "" && written !== name} onSubmit={() => onName(written)} onClose={onClose}>
      <TextField
        label={t("activity_folder.name.label")}
        value={draft}
        error={problem ? t("activity_folder.name.refused") : undefined}
        autoFocus
        onChange={(event) => {
          setDraft(event.target.value);
          onChange();
        }}
      />
    </FormDialog>
  );
}

/** The props of `PlaceDialog`. */
export interface PlaceDialogProps {
  readonly open: boolean;
  readonly title: string;
  readonly places: readonly string[];
  readonly busy: boolean;
  readonly onPlace: (folder: string) => void;
  readonly onClose: () => void;
}

/** Chooses the folder something goes to. */
export function PlaceDialog({ open, title, places, busy, onPlace, onClose }: PlaceDialogProps) {
  const { t } = useI18n();
  const first = places[0] ?? "";
  const [place, setPlace] = useState(first);
  useEffect(() => {
    if (open) setPlace(first);
  }, [open, first]);
  return (
    <FormDialog open={open} title={title} submit={t("activity_folder.move.submit")} icon="drive_file_move" busy={busy} onSubmit={() => onPlace(place)} onClose={onClose}>
      <SelectField label={t("activity_folder.place")} value={place} options={usePlaces(places)} onChange={setPlace} />
    </FormDialog>
  );
}
