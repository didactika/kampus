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
 * The grader report of a course: a participant per row, with or without grades yet, then those who no longer take
 * part; a grade record per column in the order of the tree, the totals computed by the course; grades written in
 * place, overridden, locked, hidden, left out of the totals and read with their history; people found by name.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, Row, RowList, ScrollRegion, SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAddress } from "../../lists/useAddress";
import { type Served, usePagedRead } from "../../lists/usePagedRead";
import { Failure } from "../../shell/Failure";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { useSettled } from "../../shell/useRead";
import { GRADED, gradesAddress } from "../reports";
import { WhoSelect } from "../WhoSelect";
import { GradeCell } from "./GradeCell";
import { gradeText, scaleItems, type Showing } from "./show";
import type { GradeView, RecordView, ReportPage } from "./types";

/** A far date, for a grade hidden until it is shown again by hand. */
const HIDDEN_UNTIL = "2999-12-31T00:00:00Z";

/** The grades a record gave a person, newest first. */
interface History {
  readonly title: string;
  readonly record: RecordView;
  readonly entries: readonly { readonly id: string; readonly at: string; readonly raw: string | null; readonly text?: string | null; readonly source: string; readonly feedback: string | null }[];
}

/** The props of `GraderReport`. */
export interface GraderReportProps {
  /** The records in the order of the tree. */
  readonly records: readonly RecordView[];
  readonly course: string;
  /** The first page of the people the address asks for, and where the server read it. */
  readonly people: Served<ReportPage>;
  /** How the course shows its grades. */
  readonly showing: Showing;
}

/** `<GraderReport course={id} records={ordered} people={{ address, page }} showing={tree} />` */
export function GraderReport({ course, records, people, showing }: GraderReportProps) {
  const { t, number, relative } = useI18n();
  const { busy, run } = useAction({ refresh: true, words: { "422": t("grades.invalid"), "records.locked": t("grades.locked") } });
  const [asked, ask] = useAddress(GRADED);
  const { page, reading, failure, again, pager } = usePagedRead(gradesAddress(course, { ...asked, q: useSettled(asked.q) }), people);
  const [overriding, setOverriding] = useState<{ readonly record: RecordView; readonly grade: GradeView } | null>(null);
  const [override, setOverride] = useState({ value: "", feedback: "" });
  const [history, setHistory] = useState<History | null>(null);
  const path = (record: string, account: string, what: string) => `/records/records/${record}/grades/${account}/${what}`;

  /** The items the overridden grade is chosen among, when its record grades with a scale. */
  const items = overriding ? scaleItems(overriding.record, showing) : [];

  /** Changes the grade that stands in the place of the one of a record, and closes its form. */
  const saveOverride = (request: { readonly method: string; readonly body?: unknown }, done: string) =>
    run(
      async () => {
        if (!overriding) return;
        await browserApi(path(overriding.record.id, overriding.grade.account, "override"), request);
        setOverriding(null);
      },
      { done },
    );

  return (
    <Stack spacing={2}>
      <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" }, flexWrap: "wrap" }}>
        <TextField label={t("grades.search")} type="search" width="medium" value={asked.q} onChange={(event) => ask({ q: event.target.value })} />
        <WhoSelect value={asked.who} onChange={(who) => ask({ who })} />
        <Typography variant="body2" color="text.secondary">
          {t("grades.hint")}
        </Typography>
      </Stack>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <ScrollRegion framed tall label={t("grades.report")} busy={reading}>
        <Table size="small" stickyHeader aria-label={t("grades.report")}>
          <TableHead>
            <TableRow>
              <TableCell sx={{ position: "sticky", insetInlineStart: 0, zIndex: 3, bgcolor: "background.paper", minInlineSize: 200 }}>{t("grades.person")}</TableCell>
              {records.map((record) => (
                <TableCell key={record.id} align="right" sx={{ minInlineSize: 120, fontWeight: record.kind.endsWith("total") ? 700 : 500 }}>
                  {record.kind === "course_total" ? t("grades.course.total") : record.title}
                </TableCell>
              ))}
            </TableRow>
          </TableHead>
          <TableBody>
            {page.rows.map((row) => {
              const { name } = row;
              const grades = new Map(row.grades.map((g) => [g.record, g]));
              return (
                <TableRow key={row.account} hover sx={{ opacity: row.active ? 1 : 0.6 }}>
                  <TableCell component="th" scope="row" sx={{ position: "sticky", insetInlineStart: 0, zIndex: 1, bgcolor: "background.paper", fontWeight: 600 }}>
                    {name}
                  </TableCell>
                  {records.map((record) => {
                    const grade = grades.get(record.id);
                    return (
                      <TableCell key={record.id} align="right" sx={{ bgcolor: record.kind.endsWith("total") ? "action.hover" : undefined }}>
                        <GradeCell
                          record={record}
                          grade={grade}
                          name={name}
                          showing={showing}
                          onSet={(value) => run(() => browserApi(`/records/records/${record.id}/grades`, { method: "PUT", body: { grades: [{ account: row.account, [record.grade_type === "text" ? "text" : "raw"]: value }], source: "teacher" } }), { done: t("grades.saved") })}
                          onOverride={() => {
                            if (!grade) return;
                            setOverride({ value: grade.final ? String(Number(grade.final)) : "", feedback: "" });
                            setOverriding({ record, grade });
                          }}
                          onToggle={(what, on) => {
                            const url = path(record.id, row.account, what);
                            void run(() => browserApi(url, on ? { method: "PUT", body: what === "hidden" ? { until: HIDDEN_UNTIL } : undefined } : { method: "DELETE" }), { done: t(`grades.done.${what}.${on ? "on" : "off"}`) });
                          }}
                          onHistory={() =>
                            void run(
                              async () => {
                                const found = await browserApi<{ readonly entries: History["entries"] }>(`/records/records/${record.id}/grades/${row.account}`);
                                setHistory({ record, title: t("grades.history.of", { name, record: record.title }), entries: found.entries });
                              },
                              { refresh: false },
                            )
                          }
                        />
                      </TableCell>
                    );
                  })}
                </TableRow>
              );
            })}
            {page.rows.length === 0 ? (
              <TableRow>
                <TableCell colSpan={records.length + 1}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {asked.q.trim() || asked.who !== GRADED.who ? t("grades.none.found") : t("grades.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </ScrollRegion>
      {pager}
      <FormDialog
        open={overriding !== null}
        title={t("grades.override")}
        lead={t("grades.override.lead")}
        submit={t("grades.override.save")}
        busy={busy}
        maxWidth="xs"
        ready={Boolean(override.value.trim())}
        onSubmit={() => void saveOverride({ method: "PUT", body: { value: override.value.trim().replace(",", "."), feedback: override.feedback.trim() || null } }, t("grades.override.saved"))}
        onClose={() => setOverriding(null)}
        actions={
          overriding?.grade.overridden ? (
            <Button variant="text" tone="danger" disabled={busy} onClick={() => void saveOverride({ method: "DELETE" }, t("grades.override.cleared"))}>
              {t("grades.override.clear")}
            </Button>
          ) : undefined
        }
      >
        {items.length ? (
          <SelectField label={t("grades.override.value")} width="medium" value={override.value} onChange={(value) => setOverride({ ...override, value })} options={items.map((item, index) => ({ value: String(index + 1), label: item }))} />
        ) : (
          <TextField label={t("grades.override.value")} width="number" value={override.value} onChange={(event) => setOverride({ ...override, value: event.target.value })} inputProps={{ inputMode: "decimal" }} />
        )}
        <TextField label={t("grades.override.feedback")} multiline minRows={2} value={override.feedback} onChange={(event) => setOverride({ ...override, feedback: event.target.value })} />
      </FormDialog>
      <Dialog open={history !== null} onClose={() => setHistory(null)} fullWidth maxWidth="sm">
        <DialogTitle>{history?.title}</DialogTitle>
        <DialogContent>
          {history?.entries.length ? (
            <RowList label={history.title}>
              {history.entries.map((entry) => (
                <Row key={entry.id} icon="history" title={gradeText(t, number, { final: entry.raw, text: entry.text ?? null }, history.record, showing) ?? "–"} meta={<span suppressHydrationWarning>{[t(`grades.source.${entry.source}`), relative(entry.at), entry.feedback].filter(Boolean).join(" · ")}</span>} />
              ))}
            </RowList>
          ) : (
            <Typography color="text.secondary">{t("grades.history.none")}</Typography>
          )}
        </DialogContent>
        <DialogActions>
          <Button variant="filled" onClick={() => setHistory(null)}>
            {t("action.close")}
          </Button>
        </DialogActions>
      </Dialog>
    </Stack>
  );
}
