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
 * Adds a way into a course, or changes one: by hand, by the people themselves (with a key, an approval, a capacity and
 * a window), or following a system group of the campus; each gives a role, and an enrolment may last some days, with
 * what happens when it ends. A course may also be open to guests, who read it without enrolling, for as long as told.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Radio from "@mui/material/Radio";
import RadioGroup from "@mui/material/RadioGroup";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { SelectField, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { dayEnd, dayInput, dayStart } from "../../../i18n/moments";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { EXPIRY_ACTIONS, type InstanceView, type RoleChoice } from "./types";

/** The props of `InstanceDialog`. */
export interface InstanceDialogProps {
  readonly course: string;
  /** The instance changed, or null to add one; undefined while closed. */
  readonly instance: InstanceView | null | undefined;
  readonly roles: readonly RoleChoice[];
  readonly groups: readonly { readonly id: string; readonly name: string }[];
  readonly onClose: () => void;
  readonly onDone: () => void;
}

/** `<InstanceDialog course={id} instance={null} roles={roles} groups={groups} onClose={close} onDone={refresh} />` */
export function InstanceDialog({ course, instance, roles, groups, onClose, onDone }: InstanceDialogProps) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ words: { "access.no_allowance": t("participants.method.role.denied") }, otherwise: t("participants.method.failed") });
  const empty = { method: "manual" as InstanceView["method"], name: "", role: roles[0]?.id ?? "", enabled: true, approval: false, capacity: "", days: "", expiry: "suspend" as InstanceView["expiry_action"], from: "", until: "", source: groups[0]?.id ?? "", key: "" };
  const [draft, setDraft] = useState(empty);

  useEffect(() => {
    if (instance === undefined) return;
    setDraft(
      instance
        ? { method: instance.method, name: instance.name, role: instance.role, enabled: instance.enabled, approval: instance.requires_approval, capacity: instance.capacity === null ? "" : String(instance.capacity), days: instance.default_days === null ? "" : String(instance.default_days), expiry: instance.expiry_action, from: dayInput(instance.open_from), until: dayInput(instance.open_until), source: instance.source ?? "", key: "" }
        : empty,
    );
    forget();
    // Only another way in starts the form again: the page read again meanwhile keeps what is written.
  }, [instance?.id, instance === null]);

  const guests = draft.method === "guest";
  const windowed = guests || draft.method === "self";

  function save() {
    const common = {
      name: draft.name.trim(),
      role: guests ? null : draft.role,
      enabled: draft.enabled,
      capacity: draft.capacity && !guests ? Number(draft.capacity) : null,
      default_days: draft.days && !guests ? Number(draft.days) : null,
      expiry_action: draft.expiry,
      requires_approval: draft.method === "self" && draft.approval,
      open_from: windowed ? dayStart(draft.from) : null,
      open_until: windowed ? dayEnd(draft.until) : null,
    };
    void run(
      async () => {
        if (instance) await browserApi(`/enrol/enrolment-instances/${instance.id}`, { method: "PUT", headers: versioned(instance.version), body: common });
        else await browserApi(`/enrol/courses/${course}/enrolment-instances`, { method: "POST", body: { ...common, method: draft.method, source: draft.method === "system_group" ? draft.source : null, key: draft.method === "self" && draft.key.trim() ? draft.key.trim() : null } });
        onDone();
      },
      { done: instance ? t("participants.method.saved") : t("participants.method.added") },
    );
  }

  return (
    <FormDialog
      open={instance !== undefined}
      title={instance ? t("participants.method.edit", { name: instance.name }) : t("participants.method.add")}
      submit={instance ? t("participants.save") : t("participants.method.create")}
      busy={busy}
      ready={Boolean(draft.name.trim() && (guests || draft.role))}
      onSubmit={save}
      onClose={onClose}
    >
      {instance ? null : (
        <RadioGroup value={draft.method} onChange={(event) => setDraft({ ...draft, method: event.target.value as InstanceView["method"] })} aria-label={t("participants.method.how")}>
          <FormControlLabel value="manual" control={<Radio />} label={t("participants.method.manual")} />
          <FormControlLabel value="self" control={<Radio />} label={t("participants.method.self")} />
          <FormControlLabel value="system_group" control={<Radio />} label={t("participants.method.system_group")} disabled={!groups.length} />
          <FormControlLabel value="guest" control={<Radio />} label={t("participants.method.guest")} />
        </RadioGroup>
      )}
      {guests ? <Typography color="text.secondary">{t("participants.method.guest.lead")}</Typography> : null}
      <TextField label={t("participants.method.name")} required width="long" value={draft.name} error={problems["name"]} onChange={(event) => (forget("name"), setDraft({ ...draft, name: event.target.value }))} />
      {guests ? null : <SelectField label={t("participants.method.role")} width="medium" value={draft.role} onChange={(role) => setDraft({ ...draft, role })} options={roles.map((r) => ({ value: r.id, label: r.name }))} />}
      {draft.method === "system_group" && !instance ? <SelectField label={t("participants.method.source")} width="medium" value={draft.source} onChange={(source) => setDraft({ ...draft, source })} options={groups.map((g) => ({ value: g.id, label: g.name }))} /> : null}
      {draft.method === "self" ? (
        <>
          {instance ? null : <TextField label={t("participants.method.key")} hint={t("participants.method.key.hint")} width="medium" value={draft.key} onChange={(event) => setDraft({ ...draft, key: event.target.value })} />}
          <FormControlLabel control={<Switch checked={draft.approval} onChange={(event) => setDraft({ ...draft, approval: event.target.checked })} />} label={t("participants.method.approval")} />
        </>
      ) : null}
      {windowed ? (
        <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
          <TextField label={t("participants.method.from")} type="date" width="short" value={draft.from} onChange={(event) => setDraft({ ...draft, from: event.target.value })} />
          <TextField label={t("participants.method.until")} type="date" width="short" value={draft.until} error={problems["open_until"]} onChange={(event) => setDraft({ ...draft, until: event.target.value })} />
        </Stack>
      ) : null}
      {guests ? null : (
        <>
          <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
            <TextField label={t("participants.method.capacity")} hint={t("participants.method.capacity.hint")} type="number" width="number" value={draft.capacity} error={problems["capacity"]} onChange={(event) => setDraft({ ...draft, capacity: event.target.value })} />
            <TextField label={t("participants.method.days")} hint={t("participants.method.days.hint")} type="number" width="number" value={draft.days} error={problems["default_days"]} onChange={(event) => setDraft({ ...draft, days: event.target.value })} />
          </Stack>
          <SelectField label={t("participants.method.expiry")} hint={t(`participants.method.expiry.${draft.expiry}.hint`)} width="long" value={draft.expiry} onChange={(expiry) => setDraft({ ...draft, expiry: expiry as InstanceView["expiry_action"] })} options={EXPIRY_ACTIONS.map((value) => ({ value, label: t(`participants.method.expiry.${value}`) }))} />
        </>
      )}
      <FormControlLabel control={<Switch checked={draft.enabled} onChange={(event) => setDraft({ ...draft, enabled: event.target.checked })} />} label={t("participants.method.enabled")} />
    </FormDialog>
  );
}
