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

/** Enrols people by hand through an instance of the course: they are found one by one, then enrolled together, each with its answer. */

import Chip from "@mui/material/Chip";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, SelectField, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { AccountPicker } from "../../admin/roles/AccountPicker";
import type { InstanceView } from "./types";

/** `<EnrolDialog campus={campus} instances={manual} open={open} onClose={close} onDone={refresh} />` */
export function EnrolDialog({ campus, instances, open, onClose, onDone }: { readonly campus: string; readonly instances: readonly InstanceView[]; readonly open: boolean; readonly onClose: () => void; readonly onDone: () => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const [instance, setInstance] = useState(instances[0]?.id ?? "");
  const [people, setPeople] = useState<readonly Me[]>([]);
  const [ends, setEnds] = useState("");
  const [busy, setBusy] = useState(false);

  async function enrol() {
    setBusy(true);
    try {
      const answers = await browserApi<{ readonly error: string | null }[]>(`/enrol/enrolment-instances/${instance}/enrolments`, {
        method: "POST",
        body: { accounts: people.map((p) => p.id), ends_at: ends ? new Date(`${ends}T23:59:59Z`).toISOString() : null },
      });
      const failed = answers.filter((a) => a.error).length;
      toast(failed ? t("participants.enrol.partial", { n: failed }) : t("participants.enrol.done", { n: answers.length }), failed ? "danger" : "success");
      setPeople([]);
      onDone();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog open={open} onClose={() => !busy && onClose()} fullWidth maxWidth="sm">
      <DialogTitle>{t("participants.enrol")}</DialogTitle>
      <DialogContent>
        <Stack spacing={2} sx={{ pt: 1 }}>
          {instances.length ? (
            <>
              <SelectField label={t("participants.enrol.through")} width="medium" value={instance} onChange={setInstance} options={instances.map((i) => ({ value: i.id, label: i.name }))} />
              <AccountPicker campus={campus} value={null} onChange={(person) => person && !people.some((p) => p.id === person.id) && setPeople([...people, person])} label={t("participants.enrol.find")} />
              {people.length ? (
                <Stack direction="row" useFlexGap spacing={1} sx={{ flexWrap: "wrap" }} aria-label={t("participants.enrol.chosen")}>
                  {people.map((person) => (
                    <Chip key={person.id} label={person.username ?? person.email ?? person.id} onDelete={() => setPeople(people.filter((p) => p.id !== person.id))} />
                  ))}
                </Stack>
              ) : null}
              <TextField label={t("participants.enrol.until")} hint={t("participants.enrol.until.hint")} type="date" width="short" value={ends} onChange={(event) => setEnds(event.target.value)} />
            </>
          ) : (
            <Typography color="text.secondary">{t("participants.enrol.no_manual")}</Typography>
          )}
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="text" disabled={busy} onClick={onClose}>
          {t("changes.discard")}
        </Button>
        <Button variant="filled" icon="person_add" busy={busy} disabled={!instance || !people.length} onClick={() => void enrol()}>
          {t("participants.enrol.do", { n: people.length })}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
