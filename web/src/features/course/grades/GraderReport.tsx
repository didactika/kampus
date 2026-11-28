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

import Box from "@mui/material/Box";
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
import { useRouter } from "next/navigation";
import { useMemo, useState } from "react";

import { Button, RowList, Row, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { GradeCell } from "./GradeCell";
import type { GradeView, RecordView, ReportRow } from "./types";

/** A far date, for a grade hidden until it is shown again by hand. */
const HIDDEN_UNTIL = "2999-12-31T00:00:00Z";

/** `<GraderReport records={ordered} rows={rows} names={names} />` */
export function GraderReport({ records, rows, names }: { readonly records: readonly RecordView[]; readonly rows: readonly ReportRow[]; readonly names: Readonly<Record<string, string>> }) {
  const { t, relative } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [query, setQuery] = useState("");
  const [overriding, setOverriding] = useState<{ readonly record: RecordView; readonly grade: GradeView } | null>(null);
  const [override, setOverride] = useState({ value: "", feedback: "" });
  const [history, setHistory] = useState<{ readonly title: string; readonly entries: readonly { readonly id: string; readonly at: string; readonly raw: string | null; readonly source: string; readonly feedback: string | null }[] } | null>(null);
  const [busy, setBusy] = useState(false);
  const shown = useMemo(() => {
    const words = query.trim().toLowerCase();
    return rows.filter((r) => !words || (names[r.account] ?? "").toLowerCase().includes(words));
  }, [rows, query, names]);

  async function act(run: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await run();
      router.refresh();
      toast(done, "success");
      return true;
    } catch (error) {
      toast(error instanceof ApiError && error.status === 422 ? t("grades.invalid") : error instanceof ApiError && error.code.includes("lock") ? t("grades.locked") : t("error.generic"), "danger");
      return false;
    } finally {
      setBusy(false);
    }
  }

  const path = (record: string, account: string, what: string) => `/records/records/${record}/grades/${account}/${what}`;

  return (
    <Stack spacing={2}>
      <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" } }}>
        <TextField label={t("grades.search")} type="search" width="medium" value={query} onChange={(event) => setQuery(event.target.value)} />
        <Typography variant="body2" color="text.secondary">
          {t("grades.hint")}
        </Typography>
      </Stack>
      <Box sx={{ border: 1, borderColor: "divider", borderRadius: 3, overflow: "auto", maxBlockSize: "70vh", bgcolor: "background.paper" }}>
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
            {shown.map((row) => {
              const name = names[row.account] ?? row.account;
              return (
                <TableRow key={row.account} hover sx={{ opacity: row.active ? 1 : 0.6 }}>
                  <TableCell component="th" scope="row" sx={{ position: "sticky", insetInlineStart: 0, zIndex: 1, bgcolor: "background.paper", fontWeight: 600 }}>
                    {name}
                  </TableCell>
                  {records.map((record) => {
                    const grade = row.grades.find((g) => g.record === record.id);
                    return (
                      <TableCell key={record.id} align="right" sx={{ bgcolor: record.kind.endsWith("total") ? "action.hover" : undefined }}>
                        <GradeCell
                          record={record}
                          grade={grade}
                          name={name}
                          onSet={(raw) => act(() => browserApi(`/records/records/${record.id}/grades`, { method: "PUT", body: { grades: [{ account: row.account, raw }], source: "teacher" } }), t("grades.saved"))}
                          onOverride={() => {
                            if (!grade) return;
                            setOverride({ value: grade.final ?? "", feedback: "" });
                            setOverriding({ record, grade });
                          }}
                          onToggle={(what, on) => {
                            const url = path(record.id, row.account, what);
                            void act(() => browserApi(url, on ? { method: "PUT", body: what === "hidden" ? { until: HIDDEN_UNTIL } : undefined } : { method: "DELETE" }), t(`grades.done.${what}.${on ? "on" : "off"}`));
                          }}
                          onHistory={() => {
                            void browserApi<{ readonly entries: readonly { readonly id: string; readonly at: string; readonly raw: string | null; readonly source: string; readonly feedback: string | null }[] }>(`/records/records/${record.id}/grades/${row.account}`).then(
                              (found) => setHistory({ title: t("grades.history.of", { name, record: record.title }), entries: found.entries }),
                              () => toast(t("error.generic"), "danger"),
                            );
                          }}
                        />
                      </TableCell>
                    );
                  })}
                </TableRow>
              );
            })}
            {shown.length === 0 ? (
              <TableRow>
                <TableCell colSpan={records.length + 1}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {rows.length ? t("grades.none.found") : t("grades.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </Box>
      <Dialog open={overriding !== null} onClose={() => !busy && setOverriding(null)} fullWidth maxWidth="xs">
        <DialogTitle>{t("grades.override")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <Typography variant="body2" color="text.secondary">
              {t("grades.override.lead")}
            </Typography>
            <TextField label={t("grades.override.value")} width="number" value={override.value} onChange={(event) => setOverride({ ...override, value: event.target.value })} inputProps={{ inputMode: "decimal" }} />
            <TextField label={t("grades.override.feedback")} multiline minRows={2} value={override.feedback} onChange={(event) => setOverride({ ...override, feedback: event.target.value })} />
          </Stack>
        </DialogContent>
        <DialogActions>
          {overriding?.grade.overridden ? (
            <Button variant="text" tone="danger" disabled={busy} onClick={() => overriding && void act(() => browserApi(path(overriding.record.id, overriding.grade.account, "override"), { method: "DELETE" }), t("grades.override.cleared")).then(() => setOverriding(null))}>
              {t("grades.override.clear")}
            </Button>
          ) : null}
          <Box sx={{ flex: 1 }} />
          <Button variant="text" disabled={busy} onClick={() => setOverriding(null)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="check"
            busy={busy}
            disabled={!override.value.trim()}
            onClick={() =>
              overriding &&
              void act(() => browserApi(path(overriding.record.id, overriding.grade.account, "override"), { method: "PUT", body: { value: override.value.trim().replace(",", "."), feedback: override.feedback.trim() || null } }), t("grades.override.saved")).then((ok) => ok && setOverriding(null))
            }
          >
            {t("grades.override.save")}
          </Button>
        </DialogActions>
      </Dialog>
      <Dialog open={history !== null} onClose={() => setHistory(null)} fullWidth maxWidth="sm">
        <DialogTitle>{history?.title}</DialogTitle>
        <DialogContent>
          {history?.entries.length ? (
            <RowList label={history.title}>
              {history.entries.map((entry) => (
                <Row key={entry.id} icon="history" title={entry.raw ?? "–"} meta={<span suppressHydrationWarning>{[t(`grades.source.${entry.source}`), relative(entry.at), entry.feedback].filter(Boolean).join(" · ")}</span>} />
              ))}
            </RowList>
          ) : (
            <Typography color="text.secondary">{t("grades.history.none")}</Typography>
          )}
        </DialogContent>
        <DialogActions>
          <Button variant="filled" onClick={() => setHistory(null)}>
            {t("grades.close")}
          </Button>
        </DialogActions>
      </Dialog>
    </Stack>
  );
}
