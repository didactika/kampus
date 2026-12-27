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
 * The letters of a place: from which percentage up a grade is each letter. A place without letters of its own takes
 * those from above, which are shown and may be adapted here.
 */

import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, SectionCard, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { LetterSet } from "../../../api/types";
import { decimalOf } from "../../../i18n/decimals";
import { useI18n } from "../../../i18n/I18nProvider";
import { DecimalField } from "../../shell/DecimalField";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";

/** The letters a place starts from when none are set above it. */
const USUAL: readonly Band[] = [
  { letter: "A", from: "90" },
  { letter: "B", from: "80" },
  { letter: "C", from: "70" },
  { letter: "D", from: "60" },
  { letter: "F", from: "0" },
];

/** The most letters a place may have. */
const MOST = 20;

/** A band while it is written. */
interface Band {
  readonly letter: string;
  readonly from: string;
}

/** The percentage of a band as a number; NaN while it is not one. */
const percent = (band: Band) => (band.from.trim() === "" ? Number.NaN : Number(decimalOf(band.from)));

/** What is wrong with some bands, as the key of its message; null when they can be saved. */
export function bandsProblem(bands: readonly Band[]): string | null {
  const values = bands.map(percent);
  if (bands.length === 0 || bands.some((band) => !band.letter.trim())) return "grades.letters.problem.empty";
  if (values.some((value) => Number.isNaN(value) || value < 0 || value > 100)) return "grades.letters.problem.percent";
  if (new Set(values).size !== values.length) return "grades.letters.problem.repeated";
  if (!values.includes(0)) return "grades.letters.problem.zero";
  return null;
}

/** The props of `LettersEditor`. */
export interface LettersEditorProps {
  /** Where the letters are defined. */
  readonly scope: string;
  /** The letters that apply there, its own or those from above. */
  readonly letters: LetterSet | null;
}

/** `<LettersEditor scope={course.scope} letters={letters} />` */
export function LettersEditor({ scope, letters }: LettersEditorProps) {
  const { t, number } = useI18n();
  const { busy, run } = useAction({ refresh: true });
  const [bands, setBands] = useState<readonly Band[] | null>(null);
  const [clearing, setClearing] = useState(false);
  const own = letters?.scope === scope;
  const problem = bands ? bandsProblem(bands) : null;
  const change = (index: number, band: Partial<Band>) => setBands((list) => list?.map((known, i) => (i === index ? { ...known, ...band } : known)) ?? null);

  const save = () =>
    run(
      async () => {
        const body = { bands: [...(bands ?? [])].sort((a, b) => percent(b) - percent(a)).map((band) => ({ letter: band.letter.trim(), min_percent: String(percent(band)) })) };
        await browserApi(`/records/scopes/${scope}/letters`, { method: "POST", body });
        setBands(null);
      },
      { done: t("grades.letters.saved") },
    );
  const clear = () =>
    run(
      async () => {
        await browserApi(`/records/scopes/${scope}/letters`, { method: "DELETE" });
        setClearing(false);
      },
      { done: t("grades.letters.removed") },
    );

  return (
    <SectionCard
      icon="text_fields"
      title={t("grades.letters")}
      lead={t("grades.letters.lead")}
      actions={
        <Stack direction="row" spacing={1}>
          {own ? (
            <Button variant="text" tone="danger" icon="delete" onClick={() => setClearing(true)}>
              {t("grades.letters.remove")}
            </Button>
          ) : null}
          <Button variant="outlined" icon="edit" onClick={() => setBands(letters ? letters.bands.map((band) => ({ letter: band.letter, from: String(Number(band.min_percent)) })) : USUAL)}>
            {letters ? t(own ? "grades.letters.edit" : "grades.scales.adapt") : t("grades.letters.add")}
          </Button>
        </Stack>
      }
    >
      {letters ? (
        <Stack direction="row" useFlexGap component="ul" aria-label={t("grades.letters")} sx={{ m: 0, p: 0, listStyle: "none", flexWrap: "wrap", gap: 1, alignItems: "center" }}>
          {letters.bands.map((band) => (
            <Stack key={band.letter} component="li" direction="row" spacing={1} sx={{ alignItems: "baseline", px: 1.5, py: 0.75, border: 1, borderColor: "divider", borderRadius: "var(--k-shape-small)" }}>
              <Typography component="span" sx={{ fontWeight: 700 }}>
                {band.letter}
              </Typography>
              <Typography component="span" variant="body2" color="text.secondary">
                {t("grades.letters.from", { value: number(band.min_percent) })}
              </Typography>
            </Stack>
          ))}
          {own ? null : (
            <li>
              <StatusBadge label={t("grades.scales.above")} tone="neutral" />
            </li>
          )}
        </Stack>
      ) : (
        <Typography color="text.secondary">{t("grades.letters.none")}</Typography>
      )}
      <FormDialog open={bands !== null} title={t("grades.letters")} lead={t("grades.letters.edit.lead")} submit={t("participants.save")} busy={busy} maxWidth="xs" ready={problem === null} onSubmit={() => void save()} onClose={() => setBands(null)}>
        {(bands ?? []).map((band, index) => (
          <Stack key={index} direction="row" spacing={1.5} sx={{ alignItems: "flex-end" }}>
            <TextField label={t("grades.letters.letter")} width="short" value={band.letter} inputProps={{ maxLength: 60 }} onChange={(event) => change(index, { letter: event.target.value })} />
            <DecimalField label={t("grades.letters.percent")} value={band.from} onChange={(from) => change(index, { from })} />
            <IconButton aria-label={t("grades.letters.band.remove", { letter: band.letter || String(index + 1) })} disabled={(bands?.length ?? 0) < 2} onClick={() => setBands((list) => list?.filter((_, i) => i !== index) ?? null)}>
              <Icon name="delete" size="small" />
            </IconButton>
          </Stack>
        ))}
        <div>
          <Button variant="text" icon="add" disabled={(bands?.length ?? 0) >= MOST} onClick={() => setBands((list) => [...(list ?? []), { letter: "", from: "" }])}>
            {t("grades.letters.band.add")}
          </Button>
        </div>
        <Typography role="status" variant="body2" color="text.secondary">
          {problem ? t(problem) : ""}
        </Typography>
      </FormDialog>
      <ConfirmDialog open={clearing} title={t("grades.letters.remove.title")} confirmLabel={t("grades.letters.remove")} cancelLabel={t("action.cancel")} tone="danger" busy={busy} onConfirm={() => void clear()} onClose={() => setClearing(false)}>
        {t("grades.letters.remove.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
