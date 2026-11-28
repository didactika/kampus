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
 * The custom fields of the campus for each kind of entity (courses, categories…): the fields it adds with their type,
 * whether they are required and who sees them; a field added in a dialog, with its choices for a choice field, and
 * removed with its values after a confirmation.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import FormControlLabel from "@mui/material/FormControlLabel";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, RowList, Row, SectionCard, SelectField, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";

/** A kind of entity fields are added to. */
export interface FieldKind {
  readonly code: string;
  readonly summary: string;
}

/** A custom field as the server answers it. */
export interface FieldView {
  readonly id: string;
  readonly code: string;
  readonly name: string;
  readonly type: string;
  readonly required: boolean;
  readonly visibility: string;
  readonly scope: string;
}

/** The types a field may have, in the order they are offered. */
const TYPES = ["text", "integer", "date", "boolean", "choice", "choices", "account"] as const;

/** `<FieldsEditor scope={campus} kinds={kinds} kind="courses.course" fields={fields} />` */
export function FieldsEditor({ scope, kinds, kind, fields }: { readonly scope: string; readonly kinds: readonly FieldKind[]; readonly kind: string; readonly fields: readonly FieldView[] }) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [open, setOpen] = useState(false);
  const [removing, setRemoving] = useState<FieldView | null>(null);
  const [busy, setBusy] = useState(false);
  const empty = { name: "", code: "", type: "text", required: false, visibility: "public", choices: "" };
  const [draft, setDraft] = useState(empty);
  const kindName = (k: FieldKind) => (t(`${k.code}.fieldkind`) === `${k.code}.fieldkind` ? k.summary : t(`${k.code}.fieldkind`));
  const code = (text: string) => text.trim().toLowerCase().normalize("NFD").replace(/\p{M}/gu, "").replace(/[^a-z0-9]+/g, "_").replace(/^_|_$/g, "");

  async function create() {
    setBusy(true);
    try {
      const choices = draft.type === "choice" || draft.type === "choices" ? draft.choices.split("\n").map((l) => l.trim()).filter(Boolean).map((label) => ({ code: code(label), label })) : [];
      await browserApi(`/customise/scopes/${scope}/fields`, {
        method: "POST",
        body: { kind, code: draft.code.trim() || code(draft.name), name: draft.name.trim(), type: draft.type, required: draft.required, visibility: draft.visibility, choices },
      });
      toast(t("admin.fields.added"), "success");
      setOpen(false);
      setDraft(empty);
      router.refresh();
    } catch {
      toast(t("admin.fields.failed"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function remove(field: FieldView) {
    setBusy(true);
    try {
      await browserApi(`/customise/fields/${field.id}`, { method: "DELETE" });
      toast(t("admin.fields.removed"), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
      setRemoving(null);
    }
  }

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.fields")}
        lead={t("admin.page.fields.lead")}
        actions={
          <Button variant="filled" icon="add" onClick={() => setOpen(true)}>
            {t("admin.fields.add")}
          </Button>
        }
      />
      <Tabs value={kind} aria-label={t("admin.fields.kinds")}>
        {kinds.map((k) => (
          <Tab key={k.code} value={k.code} component={Link} href={`?kind=${k.code}`} label={kindName(k)} />
        ))}
      </Tabs>
      <SectionCard title={t("admin.fields.list")}>
        {fields.length ? (
          <RowList label={t("admin.fields.list")}>
            {fields.map((field) => (
              <Row
                key={field.id}
                icon="edit_note"
                title={field.name}
                meta={
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                    <span>{t(`admin.fields.type.${field.type}`)}</span>
                    {field.required ? <StatusBadge label={t("admin.fields.required")} tone="info" /> : null}
                    {field.visibility === "private" ? <StatusBadge label={t("admin.fields.private")} tone="neutral" /> : null}
                    {field.scope !== scope ? <StatusBadge label={t("admin.origin.above")} tone="info" /> : null}
                  </Stack>
                }
                actions={
                  field.scope === scope ? (
                    <Tooltip title={t("admin.fields.remove")}>
                      <IconButton aria-label={t("admin.fields.remove.of", { name: field.name })} onClick={() => setRemoving(field)}>
                        <Icon name="delete" size="small" />
                      </IconButton>
                    </Tooltip>
                  ) : undefined
                }
              />
            ))}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("admin.fields.none")}</Typography>
        )}
      </SectionCard>
      <Dialog open={open} onClose={() => setOpen(false)} fullWidth maxWidth="sm">
        <DialogTitle>{t("admin.fields.add")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <TextField label={t("admin.fields.name")} required autoFocus value={draft.name} onChange={(event) => setDraft({ ...draft, name: event.target.value })} />
            <TextField label={t("admin.fields.code")} hint={t("admin.fields.code.hint")} width="medium" value={draft.code} placeholder={code(draft.name)} onChange={(event) => setDraft({ ...draft, code: event.target.value })} />
            <SelectField label={t("admin.fields.type")} width="medium" value={draft.type} onChange={(type) => setDraft({ ...draft, type })} options={TYPES.map((type) => ({ value: type, label: t(`admin.fields.type.${type}`) }))} />
            {draft.type === "choice" || draft.type === "choices" ? (
              <TextField label={t("admin.fields.choices")} hint={t("admin.fields.choices.hint")} multiline minRows={3} value={draft.choices} onChange={(event) => setDraft({ ...draft, choices: event.target.value })} />
            ) : null}
            <SelectField
              label={t("admin.fields.visibility")}
              width="medium"
              value={draft.visibility}
              onChange={(visibility) => setDraft({ ...draft, visibility })}
              options={[
                { value: "public", label: t("admin.fields.visibility.public") },
                { value: "private", label: t("admin.fields.visibility.private") },
              ]}
            />
            <FormControlLabel control={<Switch checked={draft.required} onChange={(event) => setDraft({ ...draft, required: event.target.checked })} />} label={t("admin.fields.required.ask")} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" onClick={() => setOpen(false)}>
            {t("changes.discard")}
          </Button>
          <Button variant="filled" icon="add" busy={busy} disabled={!draft.name.trim()} onClick={() => void create()}>
            {t("admin.fields.add")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("admin.fields.remove.title", { name: removing?.name ?? "" })}
        confirmLabel={t("admin.fields.remove")}
        cancelLabel={t("changes.discard")}
        busy={busy}
        onConfirm={() => removing && void remove(removing)}
        onClose={() => setRemoving(null)}
      >
        {t("admin.fields.remove.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
