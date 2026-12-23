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
 * The scales a place offers to grade with items instead of numbers: those it defines, changed or no longer offered
 * from here, and those that come from above. Changing one makes a new version; what is graded keeps the one it had.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Scale } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";

/** The props of `ScalesEditor`. */
export interface ScalesEditorProps {
  /** Where the scales are defined. */
  readonly scope: string;
  /** The scales offered there, its own and those from above. */
  readonly scales: readonly Scale[];
}

/** `<ScalesEditor scope={course.scope} scales={scales} />` */
export function ScalesEditor({ scope, scales }: ScalesEditorProps) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const [draft, setDraft] = useState<{ readonly code: string | null; readonly name: string; readonly items: string } | null>(null);
  const [removing, setRemoving] = useState<Scale | null>(null);
  const items = (draft?.items ?? "").split("\n").map((item) => item.trim()).filter(Boolean);

  const save = () =>
    run(
      async () => {
        await browserApi(`/records/scopes/${scope}/scales`, { method: "POST", body: { code: draft?.code ?? null, name: draft?.name.trim(), items } });
        setDraft(null);
      },
      { done: t("grades.scales.saved") },
    );
  const withdraw = (scale: Scale) =>
    run(
      async () => {
        await browserApi(`/records/scopes/${scope}/scales/${encodeURIComponent(scale.code)}`, { method: "DELETE" });
        setRemoving(null);
      },
      { done: t("grades.scales.removed") },
    );

  return (
    <SectionCard
      icon="format_list_numbered"
      title={t("grades.scales")}
      lead={t("grades.scales.lead")}
      actions={
        <Button variant="outlined" icon="add" onClick={() => setDraft({ code: null, name: "", items: "" })}>
          {t("grades.scales.add")}
        </Button>
      }
    >
      {scales.length ? (
        <RowList label={t("grades.scales")}>
          {scales.map((scale) => {
            const own = scale.scope === scope;
            return (
              <Row
                key={scale.id}
                icon="format_list_numbered"
                title={scale.name}
                meta={
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                    <span>{scale.items.join(" · ")}</span>
                    {own ? null : <StatusBadge label={t("grades.scales.above")} tone="neutral" />}
                  </Stack>
                }
                actions={
                  <Stack direction="row" spacing={0.5}>
                    <Button variant="text" size="small" icon="edit" aria-label={t(own ? "grades.scales.edit.of" : "grades.scales.adapt.of", { name: scale.name })} onClick={() => setDraft({ code: scale.code, name: scale.name, items: scale.items.join("\n") })}>
                      {t(own ? "participants.edit" : "grades.scales.adapt")}
                    </Button>
                    {own ? (
                      <Button variant="text" size="small" tone="danger" icon="delete" aria-label={t("grades.scales.remove.of", { name: scale.name })} onClick={() => setRemoving(scale)}>
                        {t("grades.scales.remove")}
                      </Button>
                    ) : null}
                  </Stack>
                }
              />
            );
          })}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("grades.scales.none")}</Typography>
      )}
      <FormDialog open={draft !== null} title={draft?.code ? t("grades.scales.edit") : t("grades.scales.add")} lead={draft?.code ? t("grades.scales.edit.lead") : undefined} submit={t("participants.save")} busy={busy} ready={Boolean(draft?.name.trim()) && items.length > 1 && new Set(items).size === items.length} onSubmit={() => void save()} onClose={() => setDraft(null)}>
        <TextField label={t("grades.setup.name")} required autoFocus width="medium" value={draft?.name ?? ""} inputProps={{ maxLength: 60 }} error={problems["name"]} onChange={(event) => (forget("name"), draft && setDraft({ ...draft, name: event.target.value }))} />
        <TextField label={t("grades.scales.items")} hint={t("grades.scales.items.hint")} required multiline minRows={4} value={draft?.items ?? ""} error={problems["items"] ?? (new Set(items).size === items.length ? undefined : t("grades.scales.items.repeated"))} onChange={(event) => (forget("items"), draft && setDraft({ ...draft, items: event.target.value }))} />
      </FormDialog>
      <ConfirmDialog open={removing !== null} title={t("grades.scales.remove.title", { name: removing?.name ?? "" })} confirmLabel={t("grades.scales.remove")} cancelLabel={t("action.cancel")} tone="danger" busy={busy} onConfirm={() => removing && void withdraw(removing)} onClose={() => setRemoving(null)}>
        {t("grades.scales.remove.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
