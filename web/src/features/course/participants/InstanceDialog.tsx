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
 * a window), or following a system group of the campus; each gives a role, and an enrolment may last some days.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import FormControlLabel from "@mui/material/FormControlLabel";
import Radio from "@mui/material/Radio";
import RadioGroup from "@mui/material/RadioGroup";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import { useEffect, useState } from "react";

import { Button, SelectField, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import type { InstanceView, RoleChoice } from "./types";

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

/** A day as a field of a date takes it, and back. */
const day = (iso: string | null) => (iso ? iso.slice(0, 10) : "");
const instant = (value: string, end = false) => (value ? new Date(`${value}T${end ? "23:59:59" : "00:00:00"}Z`).toISOString() : null);

/** `<InstanceDialog course={id} instance={null} roles={roles} groups={groups} onClose={close} onDone={refresh} />` */
export function InstanceDialog({ course, instance, roles, groups, onClose, onDone }: InstanceDialogProps) {
  const { t } = useI18n();
  const toast = useToast();
  const empty = { method: "manual" as InstanceView["method"], name: "", role: roles[0]?.id ?? "", enabled: true, approval: false, capacity: "", days: "", from: "", until: "", source: groups[0]?.id ?? "", key: "" };
  const [draft, setDraft] = useState(empty);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (instance === undefined) return;
    setDraft(
      instance
        ? { method: instance.method, name: instance.name, role: instance.role, enabled: instance.enabled, approval: instance.requires_approval, capacity: instance.capacity === null ? "" : String(instance.capacity), days: instance.default_days === null ? "" : String(instance.default_days), from: day(instance.open_from), until: day(instance.open_until), source: instance.source ?? "", key: "" }
        : empty,
    );
  }, [instance?.id, instance === null]);

  async function save() {
    setBusy(true);
    const common = {
      name: draft.name.trim(),
      role: draft.role,
      enabled: draft.enabled,
      capacity: draft.capacity ? Number(draft.capacity) : null,
      default_days: draft.days ? Number(draft.days) : null,
      requires_approval: draft.method === "self" && draft.approval,
      open_from: draft.method === "self" ? instant(draft.from) : null,
      open_until: draft.method === "self" ? instant(draft.until, true) : null,
    };
    try {
      if (instance) {
        await browserApi(`/enrol/enrolment-instances/${instance.id}`, { method: "PUT", headers: { "If-Match": `"${instance.version}"` }, body: { ...common, expiry_action: instance.expiry_action } });
      } else {
        await browserApi(`/enrol/courses/${course}/enrolment-instances`, {
          method: "POST",
          body: { ...common, method: draft.method, source: draft.method === "system_group" ? draft.source : null, key: draft.method === "self" && draft.key.trim() ? draft.key.trim() : null },
        });
      }
      toast(instance ? t("participants.method.saved") : t("participants.method.added"), "success");
      onDone();
    } catch (error) {
      toast(error instanceof ApiError && error.code === "access.no_allowance" ? t("participants.method.role.denied") : t("participants.method.failed"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog open={instance !== undefined} onClose={() => !busy && onClose()} fullWidth maxWidth="sm">
      <DialogTitle>{instance ? t("participants.method.edit", { name: instance.name }) : t("participants.method.add")}</DialogTitle>
      <DialogContent>
        <Stack spacing={2} sx={{ pt: 1 }}>
          {instance ? null : (
            <RadioGroup value={draft.method} onChange={(event) => setDraft({ ...draft, method: event.target.value as InstanceView["method"] })} aria-label={t("participants.method.how")}>
              <FormControlLabel value="manual" control={<Radio />} label={t("participants.method.manual")} />
              <FormControlLabel value="self" control={<Radio />} label={t("participants.method.self")} />
              <FormControlLabel value="system_group" control={<Radio />} label={t("participants.method.system_group")} disabled={!groups.length} />
            </RadioGroup>
          )}
          <TextField label={t("participants.method.name")} required width="long" value={draft.name} onChange={(event) => setDraft({ ...draft, name: event.target.value })} />
          <SelectField label={t("participants.method.role")} width="medium" value={draft.role} onChange={(role) => setDraft({ ...draft, role })} options={roles.map((r) => ({ value: r.id, label: r.name }))} />
          {draft.method === "system_group" && !instance ? <SelectField label={t("participants.method.source")} width="medium" value={draft.source} onChange={(source) => setDraft({ ...draft, source })} options={groups.map((g) => ({ value: g.id, label: g.name }))} /> : null}
          {draft.method === "self" ? (
            <>
              {instance ? null : <TextField label={t("participants.method.key")} hint={t("participants.method.key.hint")} width="medium" value={draft.key} onChange={(event) => setDraft({ ...draft, key: event.target.value })} />}
              <FormControlLabel control={<Switch checked={draft.approval} onChange={(event) => setDraft({ ...draft, approval: event.target.checked })} />} label={t("participants.method.approval")} />
              <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
                <TextField label={t("participants.method.from")} type="date" width="short" value={draft.from} onChange={(event) => setDraft({ ...draft, from: event.target.value })} />
                <TextField label={t("participants.method.until")} type="date" width="short" value={draft.until} onChange={(event) => setDraft({ ...draft, until: event.target.value })} />
              </Stack>
            </>
          ) : null}
          <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
            <TextField label={t("participants.method.capacity")} hint={t("participants.method.capacity.hint")} type="number" width="number" value={draft.capacity} onChange={(event) => setDraft({ ...draft, capacity: event.target.value })} />
            <TextField label={t("participants.method.days")} hint={t("participants.method.days.hint")} type="number" width="number" value={draft.days} onChange={(event) => setDraft({ ...draft, days: event.target.value })} />
          </Stack>
          <FormControlLabel control={<Switch checked={draft.enabled} onChange={(event) => setDraft({ ...draft, enabled: event.target.checked })} />} label={t("participants.method.enabled")} />
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="text" disabled={busy} onClick={onClose}>
          {t("changes.discard")}
        </Button>
        <Button variant="filled" icon="check" busy={busy} disabled={!draft.name.trim() || !draft.role} onClick={() => void save()}>
          {instance ? t("participants.save") : t("participants.method.create")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
