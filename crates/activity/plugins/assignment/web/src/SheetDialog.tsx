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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
"use client";

/**
 * Brings a sheet of grades back: the person chooses the file, sees what it would change and what is wrong with it, and
 * only then the grades are saved.
 */

import Alert from "@mui/material/Alert";
import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import { type ReactNode, useState } from "react";

import type { Schema } from "@kampus/sdk";
import { Button, ScrollRegion, useToast } from "@kampus/ui";
import { browserApi, FormDialog, useAction, useI18n } from "@kampus/web/host/client";

import { giveGrades, type Refused } from "./grades";

/** What a sheet would change. */
type Preview = Schema<"ActivityAssignmentPreview">;

/** How many lines are shown of each kind, whatever the sheet has. */
const SHOWN = 100;

/** Some lines of a table, and how many more there are. */
function Lines({ label, columns, rows, more }: { readonly label: string; readonly columns: readonly string[]; readonly rows: readonly (readonly ReactNode[])[]; readonly more: string | null }) {
  return (
    <Stack spacing={0.5}>
      <Typography variant="subtitle2">{label}</Typography>
      <ScrollRegion framed label={label} tall={256}>
        <Table size="small" stickyHeader aria-label={label}>
          <TableHead>
            <TableRow>
              {columns.map((column) => (
                <TableCell key={column}>{column}</TableCell>
              ))}
            </TableRow>
          </TableHead>
          <TableBody>
            {rows.map((cells, row) => (
              <TableRow key={row}>
                {cells.map((cell, place) => (
                  <TableCell key={columns[place]}>{cell}</TableCell>
                ))}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </ScrollRegion>
      {more ? (
        <Typography variant="caption" color="text.secondary">
          {more}
        </Typography>
      ) : null}
    </Stack>
  );
}

/** `<SheetDialog module={id} max="10" open={open} onClose={close} />` */
export function SheetDialog({ module, max, open, onClose }: { readonly module: string; readonly max: string | number; readonly open: boolean; readonly onClose: () => void }) {
  const { t, number } = useI18n();
  const toast = useToast();
  const [file, setFile] = useState("");
  const [preview, setPreview] = useState<Preview | null>(null);
  const [refused, setRefused] = useState<ReadonlyMap<string, Refused>>(new Map());
  const [sent, setSent] = useState(0);
  const { busy, run } = useAction({ words: { "activity_assignment.sheet_invalid": t("activity_assignment.sheet.invalid") } });
  const changes = preview?.changes ?? [];
  const problems = preview?.problems ?? [];
  const more = (all: number) => (all > SHOWN ? t("activity_assignment.sheet.more", { n: all - SHOWN }) : null);

  const close = () => {
    setPreview(null);
    setRefused(new Map());
    setFile("");
    onClose();
  };
  const read = (chosen: File) =>
    run(async () => {
      setPreview(null);
      setRefused(new Map());
      setFile(chosen.name);
      setPreview(await browserApi<Preview>(`/activity_assignment/assignments/${module}/submissions/sheet`, { method: "POST", body: { sheet: await chosen.text() } }));
    });
  const save = () =>
    run(
      async () => {
        setSent(0);
        const grades = changes.map(({ key, work_version, version, after }) => ({ key, work_version, version, value: after }));
        const failed = await giveGrades(module, grades, setSent);
        const kept = grades.length - failed.size;
        if (kept) toast(t("activity_assignment.quick.saved", { n: kept }), "success");
        setRefused(failed);
        if (failed.size) setPreview((now) => now && { ...now, changes: now.changes.filter((one) => failed.has(one.key)) });
        else close();
      },
      { refresh: true },
    );
  const grade = (value: string | null | undefined) => (value ? number(value) : t("activity_assignment.sheet.nothing"));

  return (
    <FormDialog
      open={open}
      title={t("activity_assignment.sheet.in")}
      lead={t("activity_assignment.sheet.lead")}
      submit={t("activity_assignment.sheet.save", { n: changes.length })}
      icon="save"
      busy={busy}
      ready={changes.length > 0 && refused.size === 0}
      onSubmit={() => void save()}
      onClose={close}
    >
      <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1.5, alignItems: "center" }}>
        <Button variant={preview ? "outlined" : "tonal"} icon="upload_file" component="label" disabled={busy}>
          {t(preview ? "activity_assignment.sheet.other" : "activity_assignment.sheet.choose")}
          <input
            hidden
            type="file"
            accept=".csv,text/csv"
            onChange={(event) => {
              const [chosen] = event.target.files ?? [];
              // Emptied, so the same file corrected may be chosen again.
              event.target.value = "";
              if (chosen) void read(chosen);
            }}
          />
        </Button>
        <Typography variant="body2" color="text.secondary" sx={{ overflowWrap: "anywhere" }}>
          {file}
        </Typography>
      </Stack>
      {busy && preview ? <LinearProgress variant="determinate" value={(sent / Math.max(changes.length, 1)) * 100} aria-label={t("activity_assignment.sheet.saving")} /> : null}
      {refused.size ? <Alert severity="warning">{t("activity_assignment.sheet.refused", { n: refused.size })}</Alert> : null}
      {preview && !changes.length ? <Alert severity="info">{t("activity_assignment.sheet.none")}</Alert> : null}
      {changes.length ? (
        <Lines
          label={t("activity_assignment.sheet.changes", { n: changes.length })}
          columns={[t("activity_assignment.person"), t("activity_assignment.sheet.before"), t(refused.size ? "activity_assignment.sheet.why" : "activity_assignment.sheet.after")]}
          rows={changes.slice(0, SHOWN).map(({ key, name, before, after }) => {
            const why = refused.get(key);
            return [name, grade(before), why ? t(`activity_assignment.refused.${why}`, { max: number(max) }) : grade(after)];
          })}
          more={more(changes.length)}
        />
      ) : null}
      {problems.length ? (
        <Lines
          label={t("activity_assignment.sheet.problems", { n: problems.length })}
          columns={[t("activity_assignment.sheet.line"), t("activity_assignment.person"), t("activity_assignment.sheet.why")]}
          rows={problems.slice(0, SHOWN).map(({ line, name, what, written }) => [number(line), name, t(`activity_assignment.wrong.${what}`, { written, max: number(max) })])}
          more={more(problems.length)}
        />
      ) : null}
      {preview?.same ? (
        <Typography variant="body2" color="text.secondary">
          {t("activity_assignment.sheet.same", { n: preview.same })}
        </Typography>
      ) : null}
    </FormDialog>
  );
}
