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
 * The enrolment keys of a way people take into a course by themselves: one for the whole course, and one for each
 * group that has its own, whose key also puts people in it. A key is written or removed, never shown again.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Switch from "@mui/material/Switch";
import { useState } from "react";

import { SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { useRead } from "../../shell/useRead";
import type { InstanceView } from "./types";

/** The props of `KeysDialog`. */
export interface KeysDialogProps {
  readonly course: string;
  /** The way in; closed without one. */
  readonly instance: InstanceView | null;
  readonly onClose: () => void;
}

/** `<KeysDialog course={id} instance={instance} onClose={close} />` */
export function KeysDialog({ course, instance, onClose }: KeysDialogProps) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const groups = useRead<readonly { readonly id: string; readonly name: string }[]>(instance ? `/courses/courses/${course}/groups` : null);
  const [draft, setDraft] = useState({ group: "", key: "", remove: false });

  const close = () => {
    setDraft({ group: "", key: "", remove: false });
    forget("key");
    onClose();
  };
  const save = () =>
    run(
      async () => {
        await browserApi(`/enrol/enrolment-instances/${instance?.id}/keys`, { method: "PUT", body: { group: draft.group || null, key: draft.remove ? null : draft.key.trim() } });
        close();
      },
      { done: t(draft.remove ? "participants.keys.removed" : "participants.keys.saved") },
    );

  return (
    <FormDialog open={instance !== null} title={t("participants.keys")} lead={t("participants.keys.lead")} submit={t("participants.save")} busy={busy} maxWidth="xs" ready={draft.remove || Boolean(draft.key.trim())} onSubmit={() => void save()} onClose={close}>
      <SelectField
        label={t("participants.keys.for")}
        value={draft.group}
        onChange={(group) => setDraft({ ...draft, group })}
        options={[{ value: "", label: t("participants.keys.course") }, ...(groups.data ?? []).map((group) => ({ value: group.id, label: group.name }))]}
      />
      <TextField label={t("participants.keys.new")} hint={t("participants.keys.hint")} autoComplete="off" disabled={draft.remove} value={draft.key} error={problems["key"]} onChange={(event) => (forget("key"), setDraft({ ...draft, key: event.target.value }))} />
      <FormControlLabel control={<Switch checked={draft.remove} onChange={(event) => setDraft({ ...draft, remove: event.target.checked })} />} label={t("participants.keys.remove")} />
    </FormDialog>
  );
}
